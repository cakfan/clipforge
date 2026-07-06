use crate::ai::openai::OpenAIProvider;
use crate::ai::provider::{AiProvider, HighlightRequest, Transcript};
use crate::state::project::{Project, ProjectStatus, Transcript as ProjectTranscript, TranscriptSegment};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct AiConfig {
    pub provider: String,
    pub api_key: String,
    pub model: Option<String>,
}

#[tauri::command]
pub async fn analyze_highlights(
    project_id: String,
    config: AiConfig,
) -> Result<Vec<serde_json::Value>, String> {
    let mut project = Project::load(&project_id)?;
    project.update_status(ProjectStatus::Analyzing);
    project.save()?;

    let transcript = project
        .transcript
        .as_ref()
        .ok_or("No transcript available. Run transcription first.")?;

    let ai_transcript = Transcript {
        segments: transcript
            .segments
            .iter()
            .map(|s| crate::ai::provider::TranscriptSegment {
                start: s.start,
                end: s.end,
                text: s.text.clone(),
            })
            .collect(),
        source: transcript.source.clone(),
    };

    match config.provider.as_str() {
        "openai" => {
            let provider = if let Some(model) = config.model {
                OpenAIProvider::new(config.api_key).with_model(model)
            } else {
                OpenAIProvider::new(config.api_key)
            };

            let highlights = provider
                .analyze_highlights(HighlightRequest {
                    transcript: ai_transcript,
                    ..Default::default()
                })
                .await?;

            let result: Vec<serde_json::Value> = highlights
                .iter()
                .map(|h| {
                    serde_json::json!({
                        "start": h.start,
                        "end": h.end,
                        "score": h.score,
                        "reason": h.reason,
                    })
                })
                .collect();

            project.highlights = Some(
                highlights
                    .iter()
                    .map(|h| crate::state::project::Highlight {
                        start: h.start,
                        end: h.end,
                        score: h.score,
                        reason: h.reason.clone(),
                    })
                    .collect(),
            );
            project.update_status(ProjectStatus::Analyzed);
            project.save()?;

            Ok(result)
        }
        _ => Err(format!("Unsupported AI provider: {}", config.provider)),
    }
}

#[tauri::command]
pub async fn set_transcript(
    project_id: String,
    segments: Vec<TranscriptSegment>,
    source: String,
) -> Result<(), String> {
    let mut project = Project::load(&project_id)?;
    project.transcript = Some(ProjectTranscript { segments, source });
    project.update_status(ProjectStatus::Transcribed);
    project.save()?;
    Ok(())
}
