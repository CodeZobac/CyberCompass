use super::{LlmOutput, TokenUsage};
use std::env;

pub struct OllamaConfig {
    pub host: String,
    pub model: String,
}

impl OllamaConfig {
    pub fn from_env() -> Self {
        Self {
            host: env::var("OLLAMA_HOST").unwrap_or_else(|_| "http://localhost:11434".into()),
            model: env::var("OLLAMA_MODEL").unwrap_or_else(|_| "cyber-compass:latest".into()),
        }
    }
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
    #[serde(default)]
    prompt_eval_count: Option<u64>,
    #[serde(default)]
    eval_count: Option<u64>,
}

use serde::Deserialize;

pub async fn generate(
    cfg: &OllamaConfig,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<LlmOutput, Box<dyn std::error::Error + Send + Sync>> {
    let url = format!("{}/api/generate", cfg.host);

    let body = serde_json::json!({
        "model": cfg.model,
        "prompt": user_prompt,
        "system": system_prompt,
        "stream": false
    });

    let client = reqwest::Client::new();
    let resp = client.post(&url).json(&body).send().await?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("Ollama API error {status}: {text}").into());
    }

    let ollama: OllamaResponse = resp.json().await?;
    let total = ollama
        .prompt_eval_count
        .zip(ollama.eval_count)
        .map(|(input, output)| input + output);
    Ok(LlmOutput {
        chunks: chunk_text(&ollama.response),
        usage: TokenUsage {
            input: ollama.prompt_eval_count,
            output: ollama.eval_count,
            total,
            cached: None,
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
        let response: OllamaResponse =
            serde_json::from_str(r#"{"response":"ok","prompt_eval_count":8,"eval_count":3}"#)
                .unwrap();
        assert_eq!(response.prompt_eval_count, Some(8));
        assert_eq!(response.eval_count, Some(3));
    }
}
