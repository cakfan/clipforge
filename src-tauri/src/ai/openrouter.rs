use super::provider::{AiProvider, Highlight, HighlightRequest, build_highlight_prompt, parse_highlight_json};
use rand::Rng;
use reqwest::Client;
use std::time::Duration;

pub struct OpenRouterProvider {
    client: Client,
    api_key: String,
    model: String,
}

impl OpenRouterProvider {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(120))
                .build()
                .unwrap(),
            api_key,
            model: "meta-llama/llama-3.2-3b-instruct:free".to_string(),
        }
    }

    pub fn with_model(mut self, model: String) -> Self {
        self.model = model;
        self
    }
}

#[async_trait::async_trait]
impl AiProvider for OpenRouterProvider {
    fn name(&self) -> &'static str {
        "openrouter"
    }

    async fn analyze_highlights(&self, request: HighlightRequest) -> Result<Vec<Highlight>, String> {
        let prompt = build_highlight_prompt(&request);

        let body = serde_json::json!({
            "model": self.model,
            "messages": [
                {
                    "role": "system",
                    "content": "You are an expert video editor. Your response must be ONLY a valid JSON array matching the requested format. Do NOT include any thinking, explanation, markdown formatting, or code blocks. ONLY the raw JSON array."
                },
                {
                    "role": "user",
                    "content": prompt
                }
            ],
            "temperature": 0.3,
            "max_tokens": 4000,
        });

        let max_retries = 5;
        let mut attempt = 0;

        loop {
            let response = self
                .client
                .post("https://openrouter.ai/api/v1/chat/completions")
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Content-Type", "application/json")
                .header("HTTP-Referer", "https://clipforge.app")
                .header("X-Title", "ClipForge")
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("OpenRouter API request failed: {}", e))?;

            let status = response.status();
            let retry_header = response
                .headers()
                .get("Retry-After")
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<u64>().ok());
            let body_bytes = response.bytes().await.unwrap_or_default();

            if status.is_success() {
                let data: serde_json::Value = serde_json::from_slice(&body_bytes)
                    .map_err(|e| format!("Failed to parse OpenRouter response: {}", e))?;

                if let Some(error) = data["error"].as_object() {
                    let msg = error.get("message").and_then(|m| m.as_str()).unwrap_or("unknown");
                    return Err(format!("OpenRouter API error: {msg}"));
                }

                let content = data["choices"][0]["message"]["content"]
                    .as_str()
                    .ok_or("No content in OpenRouter response")?
                    .to_string();

                let highlights = parse_highlight_json(&content)?;
                return Ok(highlights);
            }

            let retry_after = serde_json::from_slice::<serde_json::Value>(&body_bytes)
                .ok()
                .and_then(|v| v["error"]["metadata"]["retry_after_seconds"].as_u64())
                .or(retry_header)
                .unwrap_or(5);

            if status == 429 {
                if attempt < max_retries {
                    let wait = (retry_after * 2u64.pow(attempt)).min(60);
                    let jitter = rand::thread_rng().gen_range(0..5);
                    attempt += 1;
                    tokio::time::sleep(Duration::from_secs(wait + jitter)).await;
                    continue;
                }

                let text = String::from_utf8_lossy(&body_bytes).to_string();
                return Err(format!("OpenRouter free model rate-limited (429). Select a different model or wait and retry.\n{text}"));
            }

            let text = String::from_utf8_lossy(&body_bytes).to_string();
            return Err(format!("OpenRouter API error ({}): {}", status, text));
        }
    }
}
