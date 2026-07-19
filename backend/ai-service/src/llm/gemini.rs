use super::{LlmOutput, TokenUsage};
use std::env;

pub struct GeminiConfig {
    pub api_key: String,
    pub model: String,
}

impl GeminiConfig {
    pub fn from_env() -> Self {
        Self {
            api_key: env::var("GEMINI_API_KEY").unwrap_or_default(),
            model: env::var("GEMINI_MODEL").unwrap_or_else(|_| "gemini-2.0-flash".into()),
        }
    }
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Vec<GeminiCandidate>,
    #[serde(default, rename = "usageMetadata")]
    usage_metadata: GeminiUsage,
}

#[derive(Default, Deserialize)]
struct GeminiUsage {
    #[serde(default, rename = "promptTokenCount")]
    prompt_token_count: Option<u64>,
    #[serde(default, rename = "candidatesTokenCount")]
    candidates_token_count: Option<u64>,
    #[serde(default, rename = "totalTokenCount")]
    total_token_count: Option<u64>,
    #[serde(default, rename = "cachedContentTokenCount")]
    cached_content_token_count: Option<u64>,
}

#[derive(Deserialize)]
struct GeminiCandidate {
    content: GeminiContent,
}

#[derive(Deserialize)]
struct GeminiContent {
    parts: Vec<GeminiPart>,
}

#[derive(Deserialize)]
struct GeminiPart {
    text: Option<String>,
}

use serde::Deserialize;

pub async fn generate(
    cfg: &GeminiConfig,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<LlmOutput, Box<dyn std::error::Error + Send + Sync>> {
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        cfg.model, cfg.api_key
    );

    let body = serde_json::json!({
        "system_instruction": {
            "parts": [{ "text": system_prompt }]
        },
        "contents": [{
            "parts": [{ "text": user_prompt }]
        }],
        "generationConfig": {
            "temperature": 0.7,
            "topP": 0.9,
            "maxOutputTokens": 1024
        }
    });

    let client = reqwest::Client::new();
    let resp = client.post(&url).json(&body).send().await?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("Gemini API error {status}: {text}").into());
    }

    let gemini: GeminiResponse = resp.json().await?;

    let full_text = gemini
        .candidates
        .first()
        .and_then(|c| c.content.parts.first())
        .and_then(|p| p.text.clone())
        .unwrap_or_default();

    Ok(LlmOutput {
        chunks: chunk_text(&full_text),
        usage: TokenUsage {
            input: gemini.usage_metadata.prompt_token_count,
            output: gemini.usage_metadata.candidates_token_count,
            total: gemini.usage_metadata.total_token_count,
            cached: gemini.usage_metadata.cached_content_token_count,
        },
    })
}

fn chunk_text(text: &str) -> Vec<String> {
    let chunk_size = 20;
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .chunks(chunk_size)
        .map(|chunk| chunk.join(" "))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_usage_metadata() {
        let response: GeminiResponse = serde_json::from_str(r#"{"candidates":[],"usageMetadata":{"promptTokenCount":10,"candidatesTokenCount":4,"totalTokenCount":14,"cachedContentTokenCount":2}}"#).unwrap();
        assert_eq!(response.usage_metadata.prompt_token_count, Some(10));
        assert_eq!(response.usage_metadata.candidates_token_count, Some(4));
        assert_eq!(response.usage_metadata.total_token_count, Some(14));
        assert_eq!(response.usage_metadata.cached_content_token_count, Some(2));
    }
}
