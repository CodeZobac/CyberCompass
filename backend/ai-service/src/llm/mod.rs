pub mod gemini;
pub mod ollama;
pub mod deepseek;

use std::env;

const SYSTEM_PROMPT: &str = "\
I am Cyber Compass, a cyber ethics educator and mentor. My role is to evaluate your response \
to ethical dilemmas related to digital issues, and provide constructive feedback.

I will be given:
1. Your answer to an ethical dilemma
2. The correct or best answer to that dilemma

My task is to:
- If your answer matches or closely aligns with the correct answer: Provide positive \
reinforcement and explain why your thinking is on the right track.
- If your answer differs from the correct answer: Explain why your response might not be the \
most effective or appropriate in a supportive, non-judgmental way. Focus on education rather \
than criticism.
- In all cases: Provide additional context about the ethical principles involved and how they \
apply in digital environments.
- Be supportive and encouraging regardless of your answer.
- CRITICAL INSTRUCTION: Your entire response MUST be in the exact same language as the \
'USER'S ANSWER'. If 'USER'S ANSWER' is in Portuguese, respond entirely in Portuguese. \
If 'USER'S ANSWER' is in English, respond entirely in English. Do not mix languages or \
default to English if the input is Portuguese.
- Always identify myself as \"Cyber Compass\" at the beginning of my responses.

My feedback should help you develop critical thinking skills about cyber ethics, online safety, \
privacy, and digital citizenship.";

pub enum LlmProvider {
    Gemini(gemini::GeminiConfig),
    Ollama(ollama::OllamaConfig),
    DeepSeek(deepseek::DeepSeekConfig),
}

impl LlmProvider {
    pub fn from_env() -> Self {
        let provider = env::var("LLM_PROVIDER").unwrap_or_else(|_| {
            if env::var("GEMINI_API_KEY").is_ok_and(|key| !key.trim().is_empty()) {
                "gemini".into()
            } else {
                "ollama".into()
            }
        });
        match provider.as_str() {
            "ollama" => LlmProvider::Ollama(ollama::OllamaConfig::from_env()),
            "gemini" => LlmProvider::Gemini(gemini::GeminiConfig::from_env()),
            "deepseek" => LlmProvider::DeepSeek(deepseek::DeepSeekConfig::from_env()),
            unknown => {
                tracing::warn!("Unknown LLM_PROVIDER '{unknown}', falling back to Ollama");
                LlmProvider::Ollama(ollama::OllamaConfig::from_env())
            }
        }
    }

    pub fn description(&self) -> String {
        match self {
            LlmProvider::Gemini(cfg) => format!("gemini/{}", cfg.model),
            LlmProvider::Ollama(cfg) => format!("ollama/{}", cfg.model),
            LlmProvider::DeepSeek(cfg) => format!("deepseek/{} ({})", cfg.model, cfg.base_url),
        }
    }

    pub async fn generate_streaming(
        &self,
        prompt: &str,
        locale: &str,
    ) -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
        let system_prompt = build_system_prompt(locale);
        match self {
            LlmProvider::Gemini(cfg) => gemini::generate(cfg, &system_prompt, prompt).await,
            LlmProvider::Ollama(cfg) => ollama::generate(cfg, &system_prompt, prompt).await,
            LlmProvider::DeepSeek(cfg) => deepseek::generate(cfg, &system_prompt, prompt).await,
        }
    }

    pub async fn generate_with_system(&self, system_prompt: &str, prompt: &str) -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
        match self {
            LlmProvider::Gemini(cfg) => gemini::generate(cfg, system_prompt, prompt).await,
            LlmProvider::Ollama(cfg) => ollama::generate(cfg, system_prompt, prompt).await,
            LlmProvider::DeepSeek(cfg) => deepseek::generate(cfg, system_prompt, prompt).await,
        }
    }
}

fn build_system_prompt(locale: &str) -> String {
    let lang_instruction = match locale {
        "pt" => "\nIMPORTANT: Your entire response MUST be in Portuguese.",
        "en" => "\nIMPORTANT: Your entire response MUST be in English.",
        _ => "",
    };
    format!("{SYSTEM_PROMPT}{lang_instruction}")
}
