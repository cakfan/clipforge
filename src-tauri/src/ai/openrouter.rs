use super::provider::{AiProvider, Highlight, HighlightRequest, build_highlight_prompt, parse_highlight_json};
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
            client: Client::new(),
            api_key,
            model: "meta-llama/llama-3.2-3b-instruct:free".to_string(),
        }
    }

    pub fn with_model(mut self, model: String) -> Self {
        self.model = model;
        self
    }
}

fn parse_retry_after(response: &reqwest::Response) -> u64 {
    response
        .headers()
        .get("Retry-After")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or(5)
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

        let max_retries = 2;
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

            if response.status().is_success() {
                let data: serde_json::Value = response
                    .json()
                    .await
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

            if response.status() == 429 && attempt < max_retries {
                let retry_after = parse_retry_after(&response);
                attempt += 1;
                tokio::time::sleep(Duration::from_secs(retry_after)).await;
                continue;
            }

            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("OpenRouter API error ({}): {}", status, text));
        }
    }
}
