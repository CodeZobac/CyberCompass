use std::env;

pub struct OllamaConfig {
    pub host: String,
    pub model: String,
}

impl OllamaConfig {
    pub fn from_env() -> Self {
        Self {
            host: env::var("OLLAMA_HOST").unwrap_or_else(|_| "http://ai-service:11434".into()),
            model: env::var("OLLAMA_MODEL").unwrap_or_else(|_| "cyber-compass:latest".into()),
        }
    }
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
}

use serde::Deserialize;

pub async fn generate(
    cfg: &OllamaConfig,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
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
    let full_text = ollama.response;

    Ok(chunk_text(&full_text))
}

fn chunk_text(text: &str) -> Vec<String> {
    let chunk_size = 20;
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .chunks(chunk_size)
        .map(|chunk| chunk.join(" "))
        .collect()
}
