use crate::ai::openai::OpenAIProvider;
use crate::ai::gemini::GeminiProvider;
use crate::ai::openrouter::OpenRouterProvider;
use crate::ai::provider::{AiProvider, HighlightRequest, Transcript};
use crate::emit_progress;
use crate::state::clip::ClipConfig;
use crate::state::credentials;
use crate::state::error::AppError;
use crate::state::project::{Project, ProjectStatus, Highlight as ProjectHighlight, Transcript as ProjectTranscript, TranscriptSegment};
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

#[derive(Debug, Serialize, Deserialize)]
pub struct AiConfig {
    pub provider: String,
    pub model: Option<String>,
}

const MIN_CLIP_SECS: f64 = 30.0;
const INTRO_SKIP_SECS: f64 = 60.0;

fn expand_to_min_duration(
    start: &mut f64,
    end: &mut f64,
    segments: &[crate::ai::provider::TranscriptSegment],
) {
    // Shift clips that fall within intro period
    if *start < INTRO_SKIP_SECS {
        *start = INTRO_SKIP_SECS;
    }
    let dur = *end - *start;
    if dur >= MIN_CLIP_SECS {
        return;
    }
    // Find the segment containing `start`, then walk forward to accumulate MIN_CLIP_SECS
    let start_idx = segments.iter().position(|s| s.end > *start).unwrap_or(0);
    let mut accumulated = 0.0;
    for s in &segments[start_idx..] {
        if accumulated == 0.0 {
            *start = s.start.max(*start);
        }
        accumulated = s.end - *start;
        *end = s.end;
        if accumulated >= MIN_CLIP_SECS {
            break;
        }
    }
}

fn fix_clip_bounds(
    start: &mut f64,
    end: &mut f64,
    segments: &[crate::ai::provider::TranscriptSegment],
) {
    // If start >= end, AI likely returned a segment index instead of a timestamp.
    if *start >= *end {
        let orig = (*start, *end);
        let idx = *start as usize;
        if idx < segments.len() {
            let seg = &segments[idx];
            *start = seg.start;
            *end = seg.end;
        } else if let Some(seg) = segments.last() {
            *start = seg.start;
            *end = seg.end;
        }
        tracing::warn!(
            "Fixed zero-duration clip from ({:.1}, {:.1}) to ({:.1}, {:.1})",
            orig.0, orig.1, *start, *end,
        );
    }
    expand_to_min_duration(start, end, segments);
}

fn save_highlights(
    project: &mut Project,
    highlights: Vec<crate::ai::provider::Highlight>,
    project_id: &str,
) -> Result<Vec<serde_json::Value>, AppError> {
    let segments = project
        .transcript
        .as_ref()
        .map(|t| {
            t.segments
                .iter()
                .map(|s| crate::ai::provider::TranscriptSegment {
                    start: s.start,
                    end: s.end,
                    text: s.text.clone(),
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let fixed: Vec<crate::ai::provider::Highlight> = highlights
        .into_iter()
        .map(|mut h| {
            fix_clip_bounds(&mut h.start, &mut h.end, &segments);
            h
        })
        .collect();

    let result: Vec<serde_json::Value> = fixed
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
        fixed
            .iter()
            .map(|h| ProjectHighlight {
                start: h.start,
                end: h.end,
                score: h.score,
                reason: h.reason.clone(),
            })
            .collect(),
    );
    project.clips = fixed
        .iter()
        .map(|h| ClipConfig::new(h.start, h.end))
        .collect();
    project
        .save_checkpoint(ProjectStatus::Analyzed)
        .map_err(|e| AppError::internal(format!("Failed to save project: {e}")))?;

    tracing::info!("Analyzed highlights for project {project_id}");

    Ok(result)
}

fn merge_dedup(
    highlights: Vec<crate::ai::provider::Highlight>,
    segments: &[crate::ai::provider::TranscriptSegment],
) -> Vec<crate::ai::provider::Highlight> {
    if highlights.is_empty() {
        return highlights;
    }

    let mut all = highlights;

    for h in &mut all {
        fix_clip_bounds(&mut h.start, &mut h.end, segments);
    }

    all.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let n = all.len();
    let mut removed = vec![false; n];

    for i in 0..n {
        if removed[i] {
            continue;
        }
        for j in (i + 1)..n {
            if removed[j] {
                continue;
            }
            let overlap_start = all[i].start.max(all[j].start);
            let overlap_end = all[i].end.min(all[j].end);
            if overlap_end > overlap_start {
                let overlap_dur = overlap_end - overlap_start;
                let dur_i = all[i].end - all[i].start;
                let dur_j = all[j].end - all[j].start;
                if overlap_dur > dur_i * 0.5 || overlap_dur > dur_j * 0.5 {
                    removed[j] = true;
                }
            }
        }
    }

    all.into_iter()
        .enumerate()
        .filter(|(i, _)| !removed[*i])
        .map(|(_, h)| h)
        .collect()
}

#[tauri::command]
pub async fn analyze_highlights(
    app: AppHandle,
    project_id: String,
    config: AiConfig,
) -> Result<Vec<serde_json::Value>, AppError> {
    emit_progress(&app, "analyze", 0.0, "Loading project...");

    let mut project = Project::load(&project_id).map_err(AppError::not_found)?;
    project
        .save_checkpoint(ProjectStatus::InProgress("analyzing".into()))
        .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;

    emit_progress(&app, "analyze", 0.05, "Preparing transcript...");

    let transcript = project
        .transcript
        .as_ref()
        .ok_or_else(|| AppError::validation("No transcript available. Run transcription first."))?;

    let segments: Vec<crate::ai::provider::TranscriptSegment> = transcript
        .segments
        .iter()
        .map(|s| crate::ai::provider::TranscriptSegment {
            start: s.start,
            end: s.end,
            text: s.text.clone(),
        })
        .collect();
    let source = transcript.source.clone();

    if segments.is_empty() {
        return Err(AppError::validation("Transcript is empty"));
    }

    emit_progress(&app, "analyze", 0.15, "Sending to AI...");

    let segments_for_bounds = segments.clone();
    let request = HighlightRequest {
        transcript: Transcript {
            segments,
            source,
        },
        num_suggestions: 12,
        min_clip_duration: MIN_CLIP_SECS,
        max_clip_duration: 90.0,
    };

    let highlights = match config.provider.as_str() {
        "openai" => {
            let api_key = credentials::get_api_key("openai")
                .map_err(|e| AppError::auth(e))?;

            let provider = if let Some(ref model) = config.model {
                OpenAIProvider::new(api_key).with_model(model.clone())
            } else {
                OpenAIProvider::new(api_key)
            };

            provider
                .analyze_highlights(request)
                .await
                .map_err(|e| {
                    if e.contains("401") || e.contains("Incorrect API key") || e.contains("unauthorized") {
                        AppError::auth(format!("OpenAI API authentication failed: {e}"))
                    } else if e.contains("timeout") || e.contains("timed out") || e.contains("connect") {
                        AppError::network(format!("OpenAI API request failed: {e}"))
                    } else if e.contains("insufficient_quota") || e.contains("quota exceeded") {
                        AppError::internal(
                            "OpenAI API quota exhausted. Add billing at https://platform.openai.com/settings/billing or switch to Gemini/OpenRouter.".to_string()
                        )
                    } else {
                        AppError::internal(format!("AI analysis failed: {e}"))
                    }
                })
        }
        "gemini" => {
            let api_key = credentials::get_api_key("gemini")
                .map_err(|e| AppError::auth(e))?;

            let provider = if let Some(ref model) = config.model {
                GeminiProvider::new(api_key).with_model(model.clone())
            } else {
                GeminiProvider::new(api_key)
            };

            provider
                .analyze_highlights(request)
                .await
                .map_err(|e| {
                    if e.contains("API_KEY_INVALID") || e.contains("API key not valid") {
                        AppError::auth(format!("Gemini API authentication failed: {e}"))
                    } else if e.contains("429") || e.contains("quota") || e.contains("RESOURCE_EXHAUSTED") {
                        AppError::internal(format!(
                            "Gemini free tier rate-limited. Wait a moment then retry, or add billing at https://aistudio.google.com/apikey\n{e}"
                        ))
                    } else if e.contains("timeout") || e.contains("timed out") || e.contains("connect") {
                        AppError::network(format!("Gemini API request failed: {e}"))
                    } else {
                        AppError::internal(format!("AI analysis failed: {e}"))
                    }
                })
        }
        "openrouter" => {
            let api_key = credentials::get_api_key("openrouter")
                .map_err(|e| AppError::auth(e))?;

            let provider = if let Some(ref model) = config.model {
                OpenRouterProvider::new(api_key).with_model(model.clone())
            } else {
                OpenRouterProvider::new(api_key)
            };

            provider
                .analyze_highlights(request)
                .await
                .map_err(|e| {
                    if e.contains("401") || e.contains("Incorrect API key") || e.contains("unauthorized") {
                        AppError::auth(format!("OpenRouter API authentication failed: {e}"))
                    } else if e.contains("402") || e.contains("Insufficient credits") || e.contains("credits") {
                        AppError::internal(format!("This model requires credits. Pick a free model (🆓) from the dropdown, or add credits at https://openrouter.ai/settings/credits.\n{e}"))
                    } else if e.contains("429") {
                        AppError::internal(format!("OpenRouter free model rate-limited (429). Select a non-free model or wait and retry. If the model ID ends with ':free', pick another model without that suffix.\n{e}"))
                    } else if e.contains("timeout") || e.contains("timed out") || e.contains("connect") {
                        AppError::network(format!("OpenRouter API request failed: {e}"))
                    } else {
                        AppError::internal(format!("AI analysis failed: {e}"))
                    }
                })
        }
        "groq" => {
            let api_key = credentials::get_api_key("groq")
                .map_err(|e| AppError::auth(e))?;

            let provider = if let Some(ref model) = config.model {
                OpenAIProvider::new(api_key)
                    .with_base_url("https://api.groq.com/openai/v1".into())
                    .with_model(model.clone())
            } else {
                OpenAIProvider::new(api_key)
                    .with_base_url("https://api.groq.com/openai/v1".into())
                    .with_model("llama-3.3-70b-versatile".into())
            };

            provider
                .analyze_highlights(request)
                .await
                .map_err(|e| {
                    if e.contains("401") || e.contains("Incorrect API key") || e.contains("unauthorized") {
                        AppError::auth(format!("Groq API authentication failed: {e}"))
                    } else if e.contains("429") || e.contains("quota") || e.contains("rate_limit") {
                        AppError::internal(format!("Groq free tier rate-limited. Wait a moment then retry.\n{e}"))
                    } else if e.contains("timeout") || e.contains("timed out") || e.contains("connect") {
                        AppError::network(format!("Groq API request failed: {e}"))
                    } else {
                        AppError::internal(format!("AI analysis failed: {e}"))
                    }
                })
        }
        _ => return Err(AppError::validation(format!("Unsupported AI provider: {}", config.provider))),
    }?;

    if highlights.is_empty() {
        return Err(AppError::internal(
            "AI returned no highlights. Try a different model or provider.",
        ));
    }

    emit_progress(&app, "analyze", 0.85, "Deduplicating highlights...");

    let final_highlights = merge_dedup(highlights, &segments_for_bounds);

    emit_progress(
        &app,
        "analyze",
        1.0,
        &format!(
            "Analysis complete — {} highlights",
            final_highlights.len()
        ),
    );
    save_highlights(&mut project, final_highlights, &project_id)
}

#[tauri::command]
pub async fn list_models(provider: String) -> Result<Vec<serde_json::Value>, String> {
    let client = reqwest::Client::new();
    let api_key = credentials::get_api_key(&provider)?;

    match provider.as_str() {
        "openai" => {
            let resp = client
                .get("https://api.openai.com/v1/models")
                .header("Authorization", format!("Bearer {}", api_key))
                .send()
                .await
                .map_err(|e| format!("OpenAI API request failed: {}", e))?;

            if !resp.status().is_success() {
                return Err(format!("OpenAI API error ({}): {}", resp.status(), resp.text().await.unwrap_or_default()));
            }

            let data: serde_json::Value = resp.json().await.map_err(|e| format!("Failed to parse response: {}", e))?;
            let models = data["data"]
                .as_array()
                .ok_or("Invalid response format")?;

            let mut names: Vec<serde_json::Value> = models
                .iter()
                .filter_map(|m| {
                    let id = m["id"].as_str()?;
                    let owned = m["owned_by"].as_str().unwrap_or("");
                    if id.starts_with("gpt-") || id.starts_with("o1-") || id.starts_with("o3-") || id.starts_with("o4-") || id.starts_with("ft:gpt-") || id.starts_with("chatgpt-") {
                        Some(serde_json::json!({"id": id, "is_free": false}))
                    } else if owned == "system" && id.starts_with("text-embedding") {
                        None
                    } else if id.contains("instruct") || id.contains("realtime") {
                        None
                    } else {
                        None
                    }
                })
                .collect();
            names.sort_by(|a, b| {
                let a_id = a["id"].as_str().unwrap_or("");
                let b_id = b["id"].as_str().unwrap_or("");
                a_id.cmp(b_id)
            });
            Ok(names)
        }
        "gemini" => {
            let resp = client
                .get(format!("https://generativelanguage.googleapis.com/v1beta/models?key={}", api_key))
                .send()
                .await
                .map_err(|e| format!("Gemini API request failed: {}", e))?;

            if !resp.status().is_success() {
                return Err(format!("Gemini API error ({}): {}", resp.status(), resp.text().await.unwrap_or_default()));
            }

            let data: serde_json::Value = resp.json().await.map_err(|e| format!("Failed to parse response: {}", e))?;
            let models = data["models"]
                .as_array()
                .ok_or("Invalid response format")?;

            let mut names: Vec<serde_json::Value> = models
                .iter()
                .filter_map(|m| {
                    let name = m["name"].as_str()?;
                    let methods = m["supportedGenerationMethods"].as_array()?;
                    let has_generate = methods.iter().any(|m| m.as_str() == Some("generateContent"));
                    if has_generate {
                        let short = name.strip_prefix("models/").unwrap_or(name);
                        Some(serde_json::json!({"id": short, "is_free": false}))
                    } else {
                        None
                    }
                })
                .collect();
            names.sort_by(|a, b| {
                let a_id = a["id"].as_str().unwrap_or("");
                let b_id = b["id"].as_str().unwrap_or("");
                a_id.cmp(b_id)
            });
            Ok(names)
        }
        "openrouter" => {
            let resp = client
                .get("https://openrouter.ai/api/v1/models")
                .header("Authorization", format!("Bearer {}", api_key))
                .send()
                .await
                .map_err(|e| format!("OpenRouter API request failed: {}", e))?;

            if !resp.status().is_success() {
                return Err(format!("OpenRouter API error ({}): {}", resp.status(), resp.text().await.unwrap_or_default()));
            }

            let data: serde_json::Value = resp.json().await.map_err(|e| format!("Failed to parse response: {}", e))?;
            let models = data["data"]
                .as_array()
                .ok_or("Invalid response format")?;

            let mut names: Vec<serde_json::Value> = models
                .iter()
                .filter_map(|m| {
                    let id = m["id"].as_str()?;
                    let is_text = m["architecture"]
                        .as_object()
                        .and_then(|a| a.get("modality"))
                        .and_then(|m| m.as_str())
                        .map(|m| m == "text->text")
                        .unwrap_or(true);
                    if is_text {
                        let is_free = m["pricing"]
                            .as_object()
                            .map(|p| {
                                p.get("prompt").and_then(|v| v.as_str()) == Some("0")
                                    && p.get("completion").and_then(|v| v.as_str()) == Some("0")
                            })
                            .unwrap_or(false);
                        Some(serde_json::json!({"id": id, "is_free": is_free}))
                    } else {
                        None
                    }
                })
                .collect();
            names.sort_by(|a, b| {
                let a_free = a["is_free"].as_bool().unwrap_or(false);
                let b_free = b["is_free"].as_bool().unwrap_or(false);
                if a_free != b_free {
                    a_free.cmp(&b_free)
                } else {
                    let a_id = a["id"].as_str().unwrap_or("");
                    let b_id = b["id"].as_str().unwrap_or("");
                    a_id.cmp(b_id)
                }
            });
            Ok(names)
        }
        "groq" => {
            let resp = client
                .get("https://api.groq.com/openai/v1/models")
                .header("Authorization", format!("Bearer {}", api_key))
                .send()
                .await
                .map_err(|e| format!("Groq API request failed: {}", e))?;

            if !resp.status().is_success() {
                return Err(format!("Groq API error ({}): {}", resp.status(), resp.text().await.unwrap_or_default()));
            }

            let data: serde_json::Value = resp.json().await.map_err(|e| format!("Failed to parse response: {}", e))?;
            let models = data["data"]
                .as_array()
                .ok_or("Invalid response format")?;

            let mut names: Vec<serde_json::Value> = models
                .iter()
                .filter_map(|m| {
                    let id = m["id"].as_str()?;
                    if id.ends_with("-whisper") || id.ends_with("-tts") || id.contains("embedding") {
                        return None;
                    }
                    Some(serde_json::json!({"id": id, "is_free": true}))
                })
                .collect();
            names.sort_by(|a, b| {
                let a_id = a["id"].as_str().unwrap_or("");
                let b_id = b["id"].as_str().unwrap_or("");
                a_id.cmp(b_id)
            });
            Ok(names)
        }
        _ => Err(format!("Unsupported provider: {}", provider)),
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
