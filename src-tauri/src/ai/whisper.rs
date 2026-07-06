use crate::state::clip::WordTimestamp;
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhisperSegment {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhisperResult {
    pub segments: Vec<WhisperSegment>,
    pub words: Vec<WordTimestamp>,
    pub full_text: String,
}

pub struct WhisperApiProvider {
    client: Client,
    api_key: String,
}

impl WhisperApiProvider {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
        }
    }

    pub async fn transcribe(&self, audio_path: &str) -> Result<WhisperResult, String> {
        let audio_bytes = tokio::fs::read(audio_path)
            .await
            .map_err(|e| format!("Failed to read audio file: {}", e))?;

        let filename = std::path::Path::new(audio_path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("audio.mp4");

        let file_part = reqwest::multipart::Part::bytes(audio_bytes)
            .file_name(filename.to_string())
            .mime_str("audio/mp4")
            .map_err(|e| format!("Mime error: {}", e))?;

        let form = reqwest::multipart::Form::new()
            .part("file", file_part)
            .text("model", "whisper-1")
            .text("response_format", "verbose_json")
            .text("timestamp_granularities[]", "word");

        let response = self
            .client
            .post("https://api.openai.com/v1/audio/transcriptions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .multipart(form)
            .send()
            .await
            .map_err(|e| format!("Whisper API request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("Whisper API error ({}): {}", status, text));
        }

        let data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Whisper response: {}", e))?;

        let full_text = data["text"]
            .as_str()
            .unwrap_or("")
            .to_string();

        let segments = data["segments"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|s| {
                        Some(WhisperSegment {
                            start: s["start"].as_f64()?,
                            end: s["end"].as_f64()?,
                            text: s["text"].as_str()?.to_string(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        let words = data["segments"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|s| s["words"].as_array())
                    .flatten()
                    .filter_map(|w| {
                        Some(WordTimestamp {
                            word: w["word"].as_str()?.trim().to_string(),
                            start: w["start"].as_f64()?,
                            end: w["end"].as_f64()?,
                            probability: w["probability"].as_f64().unwrap_or(1.0),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        Ok(WhisperResult {
            segments,
            words,
            full_text,
        })
    }
}
