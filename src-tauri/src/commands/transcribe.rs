use crate::ai::whisper::WhisperApiProvider;
use crate::commands::model;
use crate::sidecar::{whisper, ytdlp};
use crate::state::credentials;
use crate::state::error::AppError;
use crate::state::project::{Project, ProjectStatus, TranscriptSegment, Transcript};
use crate::emit_progress;
use std::path::Path;
use tauri::AppHandle;

#[tauri::command]
pub async fn transcribe_with_whisper(
    app: AppHandle,
    project_id: String,
    language: Option<String>,
    model: Option<String>,
    skip_vtt: Option<bool>,
) -> Result<(), AppError> {
    let skip = skip_vtt.unwrap_or(false);
    let mut project = Project::load(&project_id).map_err(AppError::not_found)?;

    let project_dir = project.project_dir();

    if !skip {
        // 1. Check for existing VTT (from YouTube captions)
        if let Some(vtt) = find_vtt(&project_dir) {
            emit_progress(&app, "transcribe", 0.5, "Loading YouTube captions...");
            tracing::info!("Found existing captions: {vtt}");
            let segments = parse_vtt(&vtt)?;
            project.transcript = Some(Transcript {
                segments,
                source: "youtube-captions".into(),
            });
            project.save_checkpoint(ProjectStatus::Transcribed)
                .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;
            emit_progress(&app, "transcribe", 1.0, "Captions loaded");
            return Ok(());
        }

        // 2. Try downloading VTT from YouTube (in case download step missed it)
        if let Some(url) = &project.source_url {
            emit_progress(&app, "transcribe", 0.0, "Downloading YouTube captions...");
            if let Ok(Some(vtt)) = ytdlp::get_subtitles(url, &project_dir.to_string_lossy()) {
                let segments = parse_vtt(&vtt)?;
                project.transcript = Some(Transcript {
                    segments,
                    source: "youtube-captions".into(),
                });
                project.save_checkpoint(ProjectStatus::Transcribed)
                    .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;
                emit_progress(&app, "transcribe", 1.0, "Captions loaded");
                return Ok(());
            }
        }
    } else {
        tracing::info!("Skipping VTT — re-transcribing with whisper/API");
    }

    // 3. Extract audio from video if not already present.
    let audio_path = project_dir.join("audio.wav");

    if !audio_path.exists() {
        let video_path = project.video_path();
        if !video_path.exists() {
            if project.source_url.is_some() {
                return Err(AppError::validation(
                    "No video file or audio available. Please re-download the project."
                ));
            } else {
                return Err(AppError::validation(
                    "Transcription requires a YouTube video. Local files are not supported."
                ));
            }
        }
        emit_progress(&app, "transcribe", 0.0, "Extracting audio from video...");
        let status = std::process::Command::new(crate::sidecar::ffmpeg::ffmpeg_path())
            .args([
                "-nostdin", "-threads", "0",
                "-i", &video_path.to_string_lossy(),
                "-vn", "-acodec", "pcm_s16le",
                "-ar", "16000", "-ac", "1",
                "-y", &audio_path.to_string_lossy(),
            ])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map_err(|e| AppError::sidecar(format!("Failed to run ffmpeg: {e}")))?;

        if !status.success() {
            return Err(AppError::sidecar(
                "Failed to extract audio from video. The video file may be corrupted."
            ));
        }
        emit_progress(&app, "transcribe", 0.05, "Audio extracted, starting transcription...");
    }

    // Compress audio if WAV is too large for API limits (Groq free tier: 25MB).
    // Use Opus 24kbps — excellent speech quality at ~1.8 MB/min → ~10 MB/hour.
    let api_audio_path = if audio_path.metadata().map(|m| m.len()).unwrap_or(0) > 20 * 1024 * 1024 {
        let compressed = project_dir.join("audio_api.ogg");
        if !compressed.exists() {
            emit_progress(&app, "transcribe", 0.0, "Compressing audio for API (Opus 24kbps)...");
            let status = std::process::Command::new(crate::sidecar::ffmpeg::ffmpeg_path())
                .args([
                    "-nostdin", "-threads", "0",
                    "-i", &audio_path.to_string_lossy(),
                    "-vn", "-c:a", "libopus",
                    "-b:a", "24k", "-ar", "16000", "-ac", "1",
                    "-y", &compressed.to_string_lossy(),
                ])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .map_err(|e| AppError::sidecar(format!("Failed to compress audio: {e}")))?;

            if !status.success() {
                tracing::warn!("Audio compression failed, using WAV as-is");
                audio_path.clone()
            } else {
                compressed
            }
        } else {
            compressed
        }
    } else {
        audio_path.clone()
    };

    // 3a. Try Groq Whisper API first (free tier)
    if let Ok(api_key) = credentials::get_api_key("groq") {
        emit_progress(&app, "transcribe", 0.0, "Transcribing with Groq Whisper API (free)...");
        tracing::info!("Groq API key found, using Groq Whisper API");
        let provider = WhisperApiProvider::new(api_key)
            .with_base_url("https://api.groq.com/openai/v1".into())
            .with_model("whisper-large-v3-turbo".into());
        match transcribe_with_api(&provider, &api_audio_path, &mut project, &app, "groq").await {
            Ok(()) => return Ok(()),
            Err(e) => {
                let msg = format!("Groq Whisper API failed: {e}");
                tracing::warn!("{msg}");
                emit_progress(&app, "transcribe", 0.0, &msg);
            }
        }
    }

    // 3b. Try OpenAI Whisper API if API key is configured
    if let Ok(api_key) = credentials::get_api_key("openai") {
        emit_progress(&app, "transcribe", 0.0, "Transcribing with OpenAI Whisper API...");
        tracing::info!("OpenAI API key found, using Whisper API");
        let provider = WhisperApiProvider::new(api_key);
        match transcribe_with_api(&provider, &api_audio_path, &mut project, &app, "whisper-api").await {
            Ok(()) => return Ok(()),
            Err(e) => {
                let msg = format!("OpenAI Whisper API failed: {e}");
                tracing::warn!("{msg}");
                emit_progress(&app, "transcribe", 0.0, &msg);
            }
        }
    }

    emit_progress(&app, "transcribe", 0.0, "API transcription failed — falling back to local whisper.cpp...");
    tracing::info!("No API key for Groq or OpenAI, using whisper.cpp");

    // 3c. Fall back to whisper.cpp local transcription
    let model_name = model.as_deref().unwrap_or("tiny");
    let model_file = model::model_path(model_name);
    if !model_file.exists() {
        return Err(AppError::validation(
            "No whisper model found. Go to Settings → Whisper Model to download one."
        ));
    }

    emit_progress(&app, "transcribe", 0.0, "Transcribing with whisper.cpp...");
    tracing::info!("Transcribing with model: {}", model_file.display());

    let (tx, rx) = std::sync::mpsc::channel::<f64>();
    let app_clone = app.clone();
    let progress_handle = std::thread::spawn(move || {
        while let Ok(pct) = rx.recv() {
            emit_progress(
                &app_clone, "transcribe", pct,
                &format!("Transcribing... {:.0}%", pct * 100.0),
            );
        }
    });

    let output_base = project_dir.join("transcript").to_string_lossy().to_string();

    let json_path = whisper::transcribe(
        &model_file.to_string_lossy(),
        &audio_path.to_string_lossy(),
        &output_base,
        Some(tx),
        language.as_deref(),
    ).map_err(|e| AppError::sidecar(format!("whisper transcription failed: {e}")))?;

    let _ = progress_handle.join();

    let json_content = std::fs::read_to_string(&json_path)
        .map_err(|e| AppError::internal(format!("Failed to read whisper output: {e}")))?;

    let segments = parse_whisper_segments(&json_content)?;

    project.transcript = Some(Transcript {
        segments,
        source: "whisper-local".into(),
    });
    project.save_checkpoint(ProjectStatus::Transcribed)
        .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;

    emit_progress(&app, "transcribe", 1.0, "Transcription complete");
    Ok(())
}

async fn transcribe_with_api(
    provider: &WhisperApiProvider,
    audio_path: &std::path::Path,
    project: &mut Project,
    app: &AppHandle,
    source: &str,
) -> Result<(), AppError> {
    let result = provider.transcribe(&audio_path.to_string_lossy())
        .await
        .map_err(|e| AppError::internal(format!("{source} transcription failed: {e}")))?;

    let segments: Vec<TranscriptSegment> = result.segments.into_iter()
        .filter(|s| s.end > s.start && !s.text.trim().is_empty())
        .map(|s| TranscriptSegment {
            start: s.start,
            end: s.end,
            text: s.text.trim().to_string(),
        })
        .collect();

    if segments.is_empty() {
        return Err(AppError::internal(format!("{source} returned no valid segments")));
    }

    project.transcript = Some(Transcript {
        segments,
        source: source.into(),
    });
    project.save_checkpoint(ProjectStatus::Transcribed)
        .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;

    emit_progress(app, "transcribe", 1.0, &format!("Transcription complete ({source})"));
    Ok(())
}

fn parse_whisper_segments(json_str: &str) -> Result<Vec<TranscriptSegment>, AppError> {
    let data: serde_json::Value = serde_json::from_str(json_str)
        .map_err(|e| AppError::internal(format!("Invalid whisper JSON: {e}")))?;

    let keys: Vec<String> = data.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    tracing::debug!("whisper JSON top-level keys: {:?}", keys);

    let segments = data["segments"].as_array()
        .or_else(|| data["transcription"]["segments"].as_array())
        .or_else(|| data["transcription"].as_array())
        .ok_or_else(|| {
            tracing::error!("whisper JSON has no segments. Keys: {:?}", keys);
            AppError::internal("whisper JSON has no segments")
        })?;

    let result: Vec<TranscriptSegment> = segments.iter()
        .filter_map(|s| {
            let text = s["text"].as_str()?.trim().to_string();
            if text.is_empty() {
                return None;
            }
            let start = s["start"].as_f64()
                .or_else(|| s["offsets"]["from"].as_f64().map(|ms| ms / 1000.0))?;
            let end = s["end"].as_f64()
                .or_else(|| s["offsets"]["to"].as_f64().map(|ms| ms / 1000.0))?;
            if start < 0.0 || end <= start {
                return None;
            }
            Some(TranscriptSegment { start, end, text })
        })
        .collect();

    if result.is_empty() {
        return Err(AppError::internal("whisper produced no valid transcript segments"));
    }

    Ok(result)
}

fn find_vtt(dir: &Path) -> Option<String> {
    let mut found: Option<String> = None;
    for entry in std::fs::read_dir(dir).ok()? {
        let path = entry.ok()?.path();
        let name = path.file_name()?.to_string_lossy().to_string();
        if !name.ends_with(".vtt") || !name.starts_with("subtitle.") {
            continue;
        }
        if name.contains(".en.") {
            return Some(path.to_string_lossy().to_string());
        }
        if found.is_none() {
            found = Some(path.to_string_lossy().to_string());
        }
    }
    found
}

fn parse_vtt_time(s: &str) -> f64 {
    let s = s.trim().replace(',', ".");
    let parts: Vec<&str> = s.split(':').collect();
    match parts.len() {
        3 => {
            let h: f64 = parts[0].parse().unwrap_or(0.0);
            let m: f64 = parts[1].parse().unwrap_or(0.0);
            let sec: f64 = parts[2].parse().unwrap_or(0.0);
            h * 3600.0 + m * 60.0 + sec
        }
        2 => {
            let m: f64 = parts[0].parse().unwrap_or(0.0);
            let sec: f64 = parts[1].parse().unwrap_or(0.0);
            m * 60.0 + sec
        }
        _ => 0.0,
    }
}

fn parse_vtt(path: &str) -> Result<Vec<TranscriptSegment>, AppError> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| AppError::internal(format!("Failed to read VTT: {e}")))?;

    let mut segments = Vec::new();
    let mut lines = content.lines();

    while let Some(line) = lines.next() {
        if !line.contains("-->") {
            continue;
        }

        let parts: Vec<&str> = line.split("-->").collect();
        if parts.len() < 2 {
            continue;
        }

        let start = parse_vtt_time(parts[0]);
        let end = parse_vtt_time(parts[1].split_whitespace().next().unwrap_or(""));

        let mut text = String::new();
        while let Some(t) = lines.next() {
            if t.trim().is_empty() {
                break;
            }
            if !text.is_empty() {
                text.push(' ');
            }
            text.push_str(t.trim());
        }

        if start >= 0.0 && end > start && !text.is_empty() {
            segments.push(TranscriptSegment { start, end, text });
        }
    }

    Ok(segments)
}
