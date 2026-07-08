use super::provider::{AiProvider, Highlight, HighlightRequest, build_highlight_prompt, parse_highlight_json};
use reqwest::Client;

pub struct GeminiProvider {
    client: Client,
    api_key: String,
    model: String,
}

impl GeminiProvider {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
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

        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Gemini API request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("Gemini API error ({}): {}", status, text));
        }

        let data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Gemini response: {}", e))?;

        let content = data["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .ok_or("No content in Gemini response")?
            .to_string();

        let highlights = parse_highlight_json(&content)?;

        Ok(highlights)
    }
}
