use std::sync::Arc;

use serde_json::{json, Map, Value};

use crate::runtime::{Tool, ToolFuture};

#[derive(Clone)]
struct BackendClient {
    client: reqwest::Client,
    base_url: String,
    token: String,
}

impl BackendClient {
    fn from_env() -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: std::env::var("DATABASE_SERVICE_URL")
                .unwrap_or_else(|_| "http://backend-service:8080".into())
                .trim_end_matches('/')
                .into(),
            token: std::env::var("ZEROCLAW_INTERNAL_TOKEN").unwrap_or_default(),
        }
    }

    async fn attempt_context(&self, attempt_id: &str) -> Value {
        if self.token.is_empty() {
            return json!({"error":"internal authentication is not configured"});
        }
        let url = format!(
            "{}/api/v1/internal/deepfakes/attempts/{}/context",
            self.base_url, attempt_id
        );
        match self.client.get(url).bearer_auth(&self.token).send().await {
            Ok(response) if response.status().is_success() => response
                .json::<Value>()
                .await
                .unwrap_or_else(|_| json!({"error":"invalid backend response"})),
            Ok(response) => json!({"error":format!("backend returned {}", response.status())}),
            Err(_) => json!({"error":"backend unavailable"}),
        }
    }
}

pub struct MediaAnalysisTool {
    backend: Arc<BackendClient>,
}

impl MediaAnalysisTool {
    pub fn from_env() -> Self {
        Self { backend: Arc::new(BackendClient::from_env()) }
    }
}

impl Tool for MediaAnalysisTool {
    fn name(&self) -> &'static str {
        "analyze_media_metadata"
    }

    fn execute(&self, input: Value) -> ToolFuture {
        let backend = self.backend.clone();
        Box::pin(async move {
            if let Some(attempt_id) = input.get("attemptId").and_then(Value::as_str) {
                let context = backend.attempt_context(attempt_id).await;
                if context.get("error").is_some() {
                    return context;
                }
                return json!({
                    "attemptId": context.get("attemptId"),
                    "title": context.get("title"),
                    "mediaKind": context.get("mediaKind"),
                    "creationMethod": context.get("creationMethod"),
                    "analysisMetadata": context.get("analysisMetadata"),
                    "selectedVerdict": context.get("selectedVerdict"),
                    "correctVerdict": context.get("correctVerdict"),
                    "isCorrect": context.get("isCorrect"),
                    "timedOut": context.get("timedOut"),
                    "indicatorBreakdown": context.get("indicatorBreakdown")
                });
            }
            sanitize_personal_features(&input)
        })
    }
}

pub struct AdaptiveDifficultyTool {
    backend: Arc<BackendClient>,
}

impl AdaptiveDifficultyTool {
    pub fn from_env() -> Self {
        Self { backend: Arc::new(BackendClient::from_env()) }
    }
}

impl Tool for AdaptiveDifficultyTool {
    fn name(&self) -> &'static str {
        "adaptive_deepfake_difficulty"
    }

    fn execute(&self, input: Value) -> ToolFuture {
        let backend = self.backend.clone();
        Box::pin(async move {
            let Some(attempt_id) = input.get("attemptId").and_then(Value::as_str) else {
                return json!({"error":"attemptId is required"});
            };
            let context = backend.attempt_context(attempt_id).await;
            if context.get("error").is_some() {
                return context;
            }
            json!({
                "confidenceScore": context.get("confidenceScore"),
                "nextDifficulty": context.get("nextDifficulty")
            })
        })
    }
}

fn bounded_number(value: &Value, max: f64) -> Option<Value> {
    let number = value.as_f64()?;
    number.is_finite().then(|| Value::from(number.clamp(0.0, max)))
}

fn sanitize_personal_features(input: &Value) -> Value {
    let media_kind = input.get("mediaKind").and_then(Value::as_str).unwrap_or("");
    if !matches!(media_kind, "audio" | "image") {
        return json!({"error":"only audio and image feature summaries are supported"});
    }
    let Some(features) = input.get("features").and_then(Value::as_object) else {
        return json!({"error":"features are required"});
    };
    let allowed: &[(&str, f64)] = if media_kind == "audio" {
        &[
            ("durationMs", 60_000.0),
            ("sampleRate", 192_000.0),
            ("channels", 8.0),
            ("rms", 1.0),
            ("peak", 1.0),
            ("zeroCrossingRate", 1.0),
        ]
    } else {
        &[
            ("width", 12_000.0),
            ("height", 12_000.0),
            ("aspectRatio", 10.0),
            ("edgeDensity", 1.0),
            ("noiseEstimate", 1.0),
        ]
    };
    let sanitized = allowed.iter().filter_map(|(key, max)| {
        features.get(*key).and_then(|value| bounded_number(value, *max)).map(|value| ((*key).into(), value))
    }).collect::<Map<String, Value>>();
    json!({
        "personalAnalysis": true,
        "mediaKind": media_kind,
        "features": sanitized,
        "limitations": "Aggregate browser features cannot prove whether media is authentic."
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_features_drop_identifiers_and_clamp_values() {
        let result = sanitize_personal_features(&json!({
            "mediaKind":"audio",
            "fileName":"private.wav",
            "features":{"durationMs":90000,"sampleRate":48000,"rms":0.25,"unknown":12}
        }));
        assert_eq!(result["features"]["durationMs"], 60000.0);
        assert!(result.get("fileName").is_none());
        assert!(result["features"].get("unknown").is_none());
    }
}
