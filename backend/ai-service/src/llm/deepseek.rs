use super::{LlmOutput, TokenUsage};
use serde::Deserialize;
use std::env;

pub struct DeepSeekConfig {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
}

impl DeepSeekConfig {
    pub fn from_env() -> Self {
        Self {
            api_key: env::var("DEEPSEEK_API_KEY").unwrap_or_default(),
            base_url: env::var("DEEPSEEK_BASE_URL")
                .unwrap_or_else(|_| "https://api.deepseek.com".into()),
            model: env::var("DEEPSEEK_MODEL").unwrap_or_else(|_| "deepseek-v4-pro".into()),
        }
    }
}

#[derive(Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<Choice>,
    #[serde(default)]
    usage: Usage,
}

#[derive(Default, Deserialize)]
struct Usage {
    prompt_tokens: Option<u64>,
    completion_tokens: Option<u64>,
    total_tokens: Option<u64>,
    #[serde(default)]
    prompt_cache_hit_tokens: Option<u64>,
}

#[derive(Deserialize)]
struct Choice {
    message: AssistantMessage,
}

#[derive(Deserialize)]
struct AssistantMessage {
    content: Option<String>,
}

pub async fn generate(
    cfg: &DeepSeekConfig,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<LlmOutput, Box<dyn std::error::Error + Send + Sync>> {
    if cfg.api_key.trim().is_empty() {
        return Err("DEEPSEEK_API_KEY is required when LLM_PROVIDER=deepseek".into());
    }

    let url = format!("{}/chat/completions", cfg.base_url.trim_end_matches('/'));
    let body = serde_json::json!({
        "model": cfg.model,
        "messages": [
            { "role": "system", "content": system_prompt },
            { "role": "user", "content": user_prompt }
        ],
        "thinking": { "type": "disabled" },
        "temperature": 0.8,
        "max_tokens": 1024,
        "stream": false
    });

    let started_at = std::time::Instant::now();
    tracing::info!(model = %cfg.model, endpoint = %url, "Sending DeepSeek chat completion");
    let response = reqwest::Client::new()
        .post(url)
        .bearer_auth(&cfg.api_key)
        .json(&body)
        .send()
        .await?;

    tracing::info!(status = %response.status(), elapsed_ms = started_at.elapsed().as_millis(), "DeepSeek response received");
    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        return Err(format!("DeepSeek API error {status}: {text}").into());
    }

    let completion: ChatCompletionResponse = response.json().await?;
    let text = completion
        .choices
        .first()
        .and_then(|choice| choice.message.content.clone())
        .unwrap_or_default();

    tracing::info!(model = %cfg.model, output_chars = text.len(), "DeepSeek completion parsed");

    Ok(LlmOutput {
        chunks: chunk_text(&text),
        usage: TokenUsage {
            input: completion.usage.prompt_tokens,
            output: completion.usage.completion_tokens,
            total: completion.usage.total_tokens,
            cached: completion.usage.prompt_cache_hit_tokens,
        },
    })
}

fn chunk_text(text: &str) -> Vec<String> {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .chunks(12)
        .map(|chunk| chunk.join(" "))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_usage_metadata() {
        let response: ChatCompletionResponse = serde_json::from_str(r#"{"choices":[],"usage":{"prompt_tokens":12,"completion_tokens":5,"total_tokens":17,"prompt_cache_hit_tokens":3}}"#).unwrap();
        assert_eq!(response.usage.prompt_tokens, Some(12));
        assert_eq!(response.usage.completion_tokens, Some(5));
        assert_eq!(response.usage.total_tokens, Some(17));
        assert_eq!(response.usage.prompt_cache_hit_tokens, Some(3));
    }
}
