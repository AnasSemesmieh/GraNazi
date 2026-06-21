use reqwest::Client;
use serde::{Deserialize, Serialize};
use super::{CheckResult, Correction};

/// Ollama API client for grammar checking
pub struct OllamaClient {
    client: Client,
    endpoint: String,
    model: String,
}

#[derive(Serialize)]
struct GenerateRequest {
    model: String,
    prompt: String,
    system: String,
    stream: bool,
}

#[derive(Deserialize)]
struct GenerateResponse {
    response: String,
}

const SYSTEM_PROMPT: &str = r#"You are a precise grammar, clarity, and tone checker. Analyze the provided text and return ONLY a JSON array of corrections.

Each correction must be a JSON object with these exact fields:
- "offset": integer, the 0-based character index where the error starts
- "length": integer, the number of characters to replace
- "original": string, the exact original text segment
- "suggestion": string, the corrected replacement text
- "explanation": string, a brief explanation (max 15 words)
- "category": string, one of "grammar", "clarity", or "tone"

Rules:
- Return ONLY the JSON array, no other text
- If no corrections are needed, return []
- Be precise with offsets - count characters exactly
- Do not change meaning, only fix errors and improve clarity
- For tone corrections, prefer professional/neutral tone unless specified otherwise"#;

impl OllamaClient {
    pub fn new(endpoint: &str, model: &str) -> Self {
        Self {
            client: Client::new(),
            endpoint: endpoint.to_string(),
            model: model.to_string(),
        }
    }

    /// Check text for grammar/clarity/tone issues
    pub async fn check_text(&self, text: &str) -> Result<CheckResult, OllamaError> {
        let prompt = format!("Check this text:\n\n{}", text);

        let request = GenerateRequest {
            model: self.model.clone(),
            prompt,
            system: SYSTEM_PROMPT.to_string(),
            stream: false,
        };

        let url = format!("{}/api/generate", self.endpoint);
        let response = self.client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| OllamaError::ConnectionFailed(e.to_string()))?;

        if !response.status().is_success() {
            return Err(OllamaError::RequestFailed(
                response.status().as_u16(),
                response.text().await.unwrap_or_default(),
            ));
        }

        let gen_response: GenerateResponse = response
            .json()
            .await
            .map_err(|e| OllamaError::ParseFailed(e.to_string()))?;

        // Try to parse structured JSON from the response
        match serde_json::from_str::<Vec<Correction>>(&gen_response.response) {
            Ok(corrections) => Ok(CheckResult {
                corrections,
                original_text: text.to_string(),
            }),
            Err(_) => {
                // JSON parsing failed — use diff fallback
                log::warn!("JSON parse failed, falling back to diff approach");
                self.check_text_diff_fallback(text).await
            }
        }
    }

    /// Fallback: ask LLM for corrected text, then diff to find changes
    async fn check_text_diff_fallback(&self, text: &str) -> Result<CheckResult, OllamaError> {
        let prompt = format!(
            "Rewrite the following text with all grammar, spelling, and clarity corrections applied. Return ONLY the corrected text, nothing else:\n\n{}",
            text
        );

        let request = GenerateRequest {
            model: self.model.clone(),
            prompt,
            system: "You are a text corrector. Return only the corrected text.".to_string(),
            stream: false,
        };

        let url = format!("{}/api/generate", self.endpoint);
        let response = self.client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| OllamaError::ConnectionFailed(e.to_string()))?;

        if !response.status().is_success() {
            return Err(OllamaError::RequestFailed(
                response.status().as_u16(),
                response.text().await.unwrap_or_default(),
            ));
        }

        let gen_response: GenerateResponse = response
            .json()
            .await
            .map_err(|e| OllamaError::ParseFailed(e.to_string()))?;

        let corrected = gen_response.response.trim().to_string();
        let corrections = super::diff::compute_corrections(text, &corrected);

        Ok(CheckResult {
            corrections,
            original_text: text.to_string(),
        })
    }

    /// Ping Ollama to check if it's running
    pub async fn health_check(&self) -> Result<bool, OllamaError> {
        let url = format!("{}/api/tags", self.endpoint);
        match self.client.get(&url).send().await {
            Ok(resp) => Ok(resp.status().is_success()),
            Err(_) => Ok(false),
        }
    }

    /// List available models
    pub async fn list_models(&self) -> Result<Vec<String>, OllamaError> {
        let url = format!("{}/api/tags", self.endpoint);
        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| OllamaError::ConnectionFailed(e.to_string()))?;

        #[derive(Deserialize)]
        struct TagsResponse {
            models: Vec<ModelInfo>,
        }
        #[derive(Deserialize)]
        struct ModelInfo {
            name: String,
        }

        let tags: TagsResponse = response
            .json()
            .await
            .map_err(|e| OllamaError::ParseFailed(e.to_string()))?;

        Ok(tags.models.into_iter().map(|m| m.name).collect())
    }
}

#[derive(Debug)]
pub enum OllamaError {
    ConnectionFailed(String),
    RequestFailed(u16, String),
    ParseFailed(String),
}

impl std::fmt::Display for OllamaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ConnectionFailed(msg) => write!(f, "Connection failed: {}", msg),
            Self::RequestFailed(code, msg) => write!(f, "Request failed ({}): {}", code, msg),
            Self::ParseFailed(msg) => write!(f, "Parse failed: {}", msg),
        }
    }
}

impl std::error::Error for OllamaError {}
