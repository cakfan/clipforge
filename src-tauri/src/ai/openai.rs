use super::provider::{AiProvider, Highlight, HighlightRequest, build_highlight_prompt};
use reqwest::Client;

pub struct OpenAIProvider {
    client: Client,
    api_key: String,
    model: String,
}

impl OpenAIProvider {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            model: "gpt-4o-mini".to_string(),
        }
    }

    pub fn with_model(mut self, model: String) -> Self {
        self.model = model;
        self
    }
}

#[async_trait::async_trait]
impl AiProvider for OpenAIProvider {
    fn name(&self) -> &'static str {
        "openai"
    }

    async fn analyze_highlights(&self, request: HighlightRequest) -> Result<Vec<Highlight>, String> {
        let prompt = build_highlight_prompt(&request);

        let body = serde_json::json!({
            "model": self.model,
            "messages": [
                {
                    "role": "system",
                    "content": "You are an expert video editor. Respond only with valid JSON."
                },
                {
                    "role": "user",
                    "content": prompt
                }
            ],
            "temperature": 0.3,
            "max_tokens": 2000,
        });

        let response = self
            .client
            .post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("OpenAI API request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("OpenAI API error ({}): {}", status, text));
        }

        let data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse OpenAI response: {}", e))?;

        let content = data["choices"][0]["message"]["content"]
            .as_str()
            .ok_or("No content in OpenAI response")?
            .to_string();

        let cleaned = content
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim();

        let highlights: Vec<Highlight> = serde_json::from_str(cleaned)
            .map_err(|e| format!("Failed to parse highlights from AI response: {}. Raw: {}", e, cleaned))?;

        Ok(highlights)
    }
}
