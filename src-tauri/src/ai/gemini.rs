use super::provider::{AiProvider, Highlight, HighlightRequest, build_highlight_prompt, parse_highlight_json};
use rand::Rng;
use reqwest::Client;
use std::time::Duration;

pub struct GeminiProvider {
    client: Client,
    api_key: String,
    model: String,
}

impl GeminiProvider {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(120))
                .build()
                .unwrap(),
            api_key,
            model: "gemini-2.0-flash".to_string(),
        }
    }

    pub fn with_model(mut self, model: String) -> Self {
        self.model = model;
        self
    }
}

#[async_trait::async_trait]
impl AiProvider for GeminiProvider {
    fn name(&self) -> &'static str {
        "gemini"
    }

    async fn analyze_highlights(&self, request: HighlightRequest) -> Result<Vec<Highlight>, String> {
        let prompt = build_highlight_prompt(&request);

        let body = serde_json::json!({
            "contents": [
                {
                    "parts": [
                        {
                            "text": format!("SYSTEM: You are an expert video editor. Your response must be ONLY a valid JSON array matching the requested format. Do NOT include any thinking, explanation, markdown formatting, or code blocks. ONLY the raw JSON array.\n\n{}", prompt)
                        }
                    ]
                }
            ],
            "generationConfig": {
                "temperature": 0.3,
                "maxOutputTokens": 4000
            }
        });

        let url = format!(
            "https://generativelanguage.googleapis.com/v1/models/{}:generateContent?key={}",
            self.model, self.api_key
        );

        let max_retries = 5;
        let mut attempt = 0;

        loop {
            let response = self
                .client
                .post(&url)
                .header("Content-Type", "application/json")
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("Gemini API request failed: {}", e))?;

            let status = response.status();
            let body_bytes = response.bytes().await.unwrap_or_default();

            if status.is_success() {
                let data: serde_json::Value = serde_json::from_slice(&body_bytes)
                    .map_err(|e| format!("Failed to parse Gemini response: {}", e))?;

                let content = data["candidates"][0]["content"]["parts"][0]["text"]
                    .as_str()
                    .ok_or("No content in Gemini response")?
                    .to_string();

                let highlights = parse_highlight_json(&content)?;
                return Ok(highlights);
            }

            // Parse retry delay from response body RetryInfo
            let retry_after: u64 = serde_json::from_slice::<serde_json::Value>(&body_bytes)
                .ok()
                .and_then(|v| {
                    v["error"]["details"]
                        .as_array()?
                        .iter()
                        .find(|d| d["@type"].as_str() == Some("type.googleapis.com/google.rpc.RetryInfo"))
                        .and_then(|r| {
                            let delay = r["retryDelay"].as_str()?;
                            if let Some(secs) = delay.strip_suffix('s') {
                                secs.parse::<f64>().ok().map(|f| f.ceil() as u64)
                            } else {
                                None
                            }
                        })
                })
                .or_else(|| {
                    // Fallback: check if body has "retry in" text
                    let text = String::from_utf8_lossy(&body_bytes);
                    let text = text.as_ref();
                    let re = regex::Regex::new(r"retry in (\d+(?:\.\d+)?)s").ok()?;
                    re.captures(text).and_then(|c| {
                        c.get(1)?.as_str().parse::<f64>().ok().map(|f| f.ceil() as u64)
                    })
                })
                .unwrap_or(10);

            let is_quota = status == 429
                || String::from_utf8_lossy(&body_bytes).contains("RESOURCE_EXHAUSTED")
                || String::from_utf8_lossy(&body_bytes).contains("quota");

            if is_quota && attempt < max_retries {
                let wait = (retry_after * 2u64.pow(attempt)).min(60);
                let jitter = rand::thread_rng().gen_range(0..5);
                attempt += 1;
                tokio::time::sleep(Duration::from_secs(wait + jitter)).await;
                continue;
            }

            let text = String::from_utf8_lossy(&body_bytes).to_string();
            return Err(format!("Gemini API error ({}): {}", status, text));
        }
    }
}
