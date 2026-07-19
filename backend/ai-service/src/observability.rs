use std::{collections::HashMap, env, sync::OnceLock, time::Duration};

use base64::{engine::general_purpose::STANDARD, Engine};
use opentelemetry::{trace::TracerProvider as _, KeyValue};
use opentelemetry_otlp::{Protocol, WithExportConfig, WithHttpConfig};
use opentelemetry_sdk::{trace::SdkTracerProvider, Resource};
use regex::Regex;
use sha2::{Digest, Sha256};
use tracing::Span;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

static CONFIG: OnceLock<LangfuseConfig> = OnceLock::new();

#[derive(Clone, Debug)]
pub struct LangfuseConfig {
    pub enabled: bool,
    pub endpoint: String,
    pub public_key: String,
    pub secret_key: String,
    pub environment: String,
    pub release: String,
    pub content_max_chars: usize,
}

impl LangfuseConfig {
    pub fn from_env() -> Self {
        let public_key = env::var("LANGFUSE_PUBLIC_KEY").unwrap_or_default();
        let secret_key = env::var("LANGFUSE_SECRET_KEY").unwrap_or_default();
        let requested =
            env::var("LANGFUSE_ENABLED").is_ok_and(|value| value.eq_ignore_ascii_case("true"));
        Self {
            enabled: requested && !public_key.trim().is_empty() && !secret_key.trim().is_empty(),
            endpoint: env::var("LANGFUSE_OTLP_ENDPOINT")
                .unwrap_or_else(|_| "https://cloud.langfuse.com/api/public/otel/v1/traces".into()),
            public_key,
            secret_key,
            environment: env::var("LANGFUSE_ENVIRONMENT").unwrap_or_else(|_| "development".into()),
            release: env::var("LANGFUSE_RELEASE")
                .unwrap_or_else(|_| env!("CARGO_PKG_VERSION").into()),
            content_max_chars: env::var("LANGFUSE_CONTENT_MAX_CHARS")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(4_000)
                .clamp(256, 32_000),
        }
    }
}

pub struct ObservabilityGuard(Option<SdkTracerProvider>);

impl ObservabilityGuard {
    pub fn shutdown(&self) {
        if let Some(provider) = &self.0 {
            if let Err(error) = provider.shutdown_with_timeout(Duration::from_secs(5)) {
                tracing::warn!(error = %error, "Failed to flush Langfuse telemetry");
            }
        }
    }
}

pub fn init() -> ObservabilityGuard {
    let config = CONFIG.get_or_init(LangfuseConfig::from_env).clone();
    let filter =
        EnvFilter::from_default_env().add_directive("info".parse().expect("valid log directive"));
    let fmt = tracing_subscriber::fmt::layer();

    if !config.enabled {
        tracing_subscriber::registry().with(filter).with(fmt).init();
        if env::var("LANGFUSE_ENABLED").is_ok_and(|value| value.eq_ignore_ascii_case("true")) {
            tracing::warn!("Langfuse requested but credentials are missing; using local logs only");
        }
        return ObservabilityGuard(None);
    }

    let auth = STANDARD.encode(format!("{}:{}", config.public_key, config.secret_key));
    let headers = HashMap::from([
        ("authorization".into(), format!("Basic {auth}")),
        ("x-langfuse-ingestion-version".into(), "4".into()),
    ]);
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_endpoint(config.endpoint.clone())
        .with_protocol(Protocol::HttpBinary)
        .with_timeout(Duration::from_secs(5))
        .with_headers(headers)
        .build();

    let Ok(exporter) = exporter else {
        tracing_subscriber::registry().with(filter).with(fmt).init();
        eprintln!("Langfuse exporter initialization failed; using local logs only");
        return ObservabilityGuard(None);
    };
    let resource = Resource::builder()
        .with_service_name("cybercompass-ai-service")
        .with_attributes([KeyValue::new(
            "deployment.environment.name",
            config.environment.clone(),
        )])
        .build();
    let provider = SdkTracerProvider::builder()
        .with_resource(resource)
        .with_batch_exporter(exporter)
        .build();
    let tracer = provider.tracer("cybercompass-ai-service");
    tracing_subscriber::registry()
        .with(filter)
        .with(fmt)
        .with(tracing_opentelemetry::layer().with_tracer(tracer))
        .init();
    tracing::info!(
        endpoint = %config.endpoint,
        environment = %config.environment,
        transport = "http/protobuf+rustls",
        "Langfuse OTLP tracing enabled"
    );
    ObservabilityGuard(Some(provider))
}

pub fn configure_span(span: &Span, attributes: impl IntoIterator<Item = (&'static str, String)>) {
    let config = CONFIG.get_or_init(LangfuseConfig::from_env);
    span.set_attribute("langfuse.environment", config.environment.clone());
    span.set_attribute("langfuse.release", config.release.clone());
    span.set_attribute("langfuse.trace.metadata.channel", "websocket");
    span.set_attribute(
        "langfuse.trace.metadata.product",
        "cyberbullying_simulation",
    );
    for (key, value) in attributes {
        span.set_attribute(key, value);
    }
}

pub fn record_content(span: &Span, input: Option<&str>, output: Option<&str>) {
    if let Some(value) = input {
        record_one(span, "input", value);
    }
    if let Some(value) = output {
        record_one(span, "output", value);
    }
}

fn record_one(span: &Span, direction: &str, raw: &str) {
    let sanitized = sanitize(raw);
    span.set_attribute(format!("langfuse.observation.{direction}"), sanitized);
    span.set_attribute(
        format!("langfuse.observation.metadata.{direction}_sha256"),
        sha256(raw),
    );
    span.set_attribute(
        format!("langfuse.observation.metadata.{direction}_chars"),
        raw.chars().count() as i64,
    );
}

pub fn sanitize(raw: &str) -> String {
    let max = CONFIG
        .get_or_init(LangfuseConfig::from_env)
        .content_max_chars;
    sanitize_with_limit(raw, max)
}

fn sanitize_with_limit(raw: &str, max: usize) -> String {
    static PATTERNS: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    let patterns = PATTERNS.get_or_init(|| {
        vec![
            (
                Regex::new(r"(?i)\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b").unwrap(),
                "[REDACTED_EMAIL]",
            ),
            (
                Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").unwrap(),
                "[REDACTED_IP]",
            ),
            (
                Regex::new(r"(?i)\b(?:https?://)[^\s]+").unwrap(),
                "[REDACTED_URL]",
            ),
            (
                Regex::new(r"(?i)\b(?:bearer\s+|api[_-]?key\s*[:=]\s*|token\s*[:=]\s*)[^\s,;]+")
                    .unwrap(),
                "[REDACTED_SECRET]",
            ),
            (
                Regex::new(r"\+?\d[\d\s().-]{7,}\d").unwrap(),
                "[REDACTED_PHONE]",
            ),
        ]
    });
    let mut value = raw.to_owned();
    for (regex, replacement) in patterns {
        value = regex.replace_all(&value, *replacement).into_owned();
    }
    if value.chars().count() > max {
        value = value.chars().take(max).collect();
        value.push_str("…[TRUNCATED]");
    }
    value
}

pub fn sha256(raw: &str) -> String {
    format!("{:x}", Sha256::digest(raw.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_sensitive_values() {
        let value = sanitize("mail a@b.com ip 192.168.1.4 phone +351 912 345 678 https://site.test/?secret=yes bearer abc123");
        assert!(!value.contains("a@b.com"));
        assert!(!value.contains("192.168.1.4"));
        assert!(!value.contains("912 345 678"));
        assert!(!value.contains("secret=yes"));
        assert!(!value.contains("abc123"));
    }

    #[test]
    fn hash_is_stable_and_does_not_expose_content() {
        assert_eq!(sha256("same"), sha256("same"));
        assert_ne!(sha256("same"), sha256("different"));
        assert!(!sha256("sensitive").contains("sensitive"));
    }

    #[test]
    fn truncates_content_at_the_configured_limit() {
        let value = sanitize_with_limit(&"x".repeat(300), 256);
        assert!(value.ends_with("…[TRUNCATED]"));
        assert_eq!(value.chars().count(), 268);
    }
}
