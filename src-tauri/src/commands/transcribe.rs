use crate::ai::whisper::WhisperApiProvider;
use crate::state::project::{Project, ProjectStatus, TranscriptSegment, Transcript};
use crate::sidecar::ffmpeg;
use crate::emit_progress;
use tauri::AppHandle;

#[tauri::command]
pub async fn transcribe_with_whisper(
    app: AppHandle,
    project_id: String,
    api_key: String,
    _language: Option<String>,
) -> Result<(), String> {
    let project = Project::load(&project_id)?;
    let mut project = project;

    let video_path = project
        .source_path
        .clone()
        .or_else(|| {
            let vp = project.video_path();
            if vp.exists() { Some(vp.to_string_lossy().to_string()) } else { None }
        })
        .ok_or("No video file found. Download or add a local file first.")?;

    project.update_status(ProjectStatus::Transcribing);
    project.save()?;

    emit_progress(&app, "transcribe", 0.0, "Extracting audio...");

    let audio_path = project.project_dir().join("audio.mp3");
    let audio_path_str = audio_path.to_string_lossy().to_string();

    ffmpeg::extract_audio(&video_path, &audio_path_str)?;

    emit_progress(&app, "transcribe", 0.2, "Transcribing with Whisper API...");

    let provider = WhisperApiProvider::new(api_key);
    let result = provider.transcribe(&audio_path_str).await?;

    let segments: Vec<TranscriptSegment> = result
        .segments
        .iter()
        .map(|s| TranscriptSegment {
            start: s.start,
            end: s.end,
            text: s.text.trim().to_string(),
        })
        .collect();

    project.transcript = Some(Transcript {
        segments,
        source: "whisper-api".to_string(),
    });
    project.update_status(ProjectStatus::Transcribed);
    project.save()?;

    emit_progress(&app, "transcribe", 1.0, "Transcription complete");

    let _ = std::fs::remove_file(&audio_path);

    Ok(())
}
