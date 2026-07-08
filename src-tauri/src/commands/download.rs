use crate::commands::install;
use crate::sidecar::ffmpeg;
use crate::sidecar::ytdlp;
use crate::state::error::AppError;
use crate::state::project::{Project, ProjectStatus};
use crate::emit_progress;
use std::sync::mpsc;
use std::time::Duration;
use tauri::AppHandle;

#[tauri::command]
pub async fn start_download(
    app: AppHandle,
    project_id: String,
    url: String,
    cookies_path: Option<String>,
) -> Result<(), AppError> {
    install::ensure_sidecar(&app, "yt-dlp").await?;

    let mut project = Project::load(&project_id).map_err(AppError::not_found)?;
    project.source_url = Some(url.clone());
    project.save_checkpoint(ProjectStatus::InProgress("downloading".into()))
        .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;

    let project_dir = project.project_dir();
    let output_path = project.video_path().to_string_lossy().to_string();
    let url_clone = url.clone();
    let cookies = cookies_path.clone();

    // 1. Pre-check YouTube captions before downloading video
    emit_progress(&app, "download", 0.0, "Checking YouTube captions...");
    let has_captions = ytdlp::get_subtitles(&url, &project_dir.to_string_lossy())
        .unwrap_or(None)
        .is_some();

    if has_captions {
        tracing::info!("YouTube captions available for this video");
    } else {
        tracing::info!("No YouTube captions — will download audio for transcription");
    }

    // 2. Download video
    emit_progress(&app, "download", 0.0, "Resolving video URL...");

    let (tx, rx) = mpsc::channel::<ytdlp::DownloadProgress>();

    let download_handle = std::thread::spawn(move || {
        ytdlp::download_video(&url_clone, &output_path, tx, cookies.as_deref())
    });

    loop {
        match rx.recv_timeout(Duration::from_secs(300)) {
            Ok(progress) => {
                let pct = progress.percent / 100.0;
                emit_progress(
                    &app,
                    "download",
                    pct,
                    &format!("Downloading... {:.1}%", progress.percent),
                );
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let msg = "Download timed out. yt-dlp might be stuck resolving the video URL. \
                           Check your network connection and that yt-dlp is up to date."
                    .to_string();
                project.update_status(ProjectStatus::Error(msg.clone()));
                let _ = project.save();
                return Err(AppError::network(msg));
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                break;
            }
        }
    }

    download_handle
        .join()
        .map_err(|_| AppError::internal("Download thread panicked".to_string()))?
        .map_err(|e| {
            let _ = Project::load(&project_id).map(|mut p| {
                p.update_status(ProjectStatus::Error(e.clone()));
                let _ = p.save();
            });
            AppError::network(format!("Download failed: {e}"))
        })?;

    let video_path = project.video_path();
    project.source_path = Some(resolve_video_path(&video_path).map_err(|e| {
        AppError::internal(format!("{e}"))
    })?);

    // 3. If no captions, download audio for whisper transcription
    if !has_captions {
        emit_progress(&app, "download", 0.7, "No captions found, downloading audio...");
        let audio_path = project_dir.join("audio.wav").to_string_lossy().to_string();

        let (tx_audio, rx_audio) = mpsc::channel::<ytdlp::DownloadProgress>();
        let audio_url = url.clone();
        let audio_cookies = cookies_path.clone();

        let audio_handle = std::thread::spawn(move || {
            ytdlp::download_audio(&audio_url, &audio_path, tx_audio, audio_cookies.as_deref())
        });

        loop {
            match rx_audio.recv_timeout(Duration::from_secs(300)) {
                Ok(progress) => {
                    let pct = 0.7 + (progress.percent / 100.0) * 0.3;
                    emit_progress(
                        &app,
                        "download",
                        pct,
                        &format!("Downloading audio... {:.1}%", progress.percent),
                    );
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    return Err(AppError::network("Audio download timed out"));
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }

        audio_handle
            .join()
            .map_err(|_| AppError::internal("Audio download thread panicked".to_string()))?
            .map_err(|e| AppError::network(format!("Audio download failed: {e}")))?;
    }

    project.save_checkpoint(ProjectStatus::Downloaded)
        .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;

    emit_progress(&app, "download", 1.0, "Download complete");

    tracing::info!("Downloaded video for project {}: {}", project_id, url);

    Ok(())
}

fn resolve_video_path(expected: &std::path::Path) -> Result<String, String> {
    if expected.exists() {
        return Ok(expected.to_string_lossy().to_string());
    }
    let dir = expected.parent().unwrap_or(std::path::Path::new("."));
    let stem = expected.file_stem().and_then(|s| s.to_str()).unwrap_or("source");
    let alt_extensions = ["mp4.webm", "webm", "mkv", "mov", "mp4.mkv"];
    for ext in &alt_extensions {
        let candidate = dir.join(format!("{}.{}", stem, ext));
        if candidate.exists() {
            std::fs::rename(&candidate, expected)
                .map_err(|e| format!("Download completed but failed to rename video file: {e}"))?;
            return Ok(expected.to_string_lossy().to_string());
        }
    }
    Err(format!(
        "Download completed but no video file found in {}. Check your yt-dlp configuration.",
        dir.display()
    ))
}

#[tauri::command]
pub async fn add_local_file(
    app: AppHandle,
    project_id: String,
    file_path: String,
) -> Result<serde_json::Value, AppError> {
    install::ensure_sidecar(&app, "ffmpeg").await?;

    ffmpeg::validate_local_file(&file_path)
        .map_err(|e| AppError::validation(format!("Invalid local file: {e}")))?;
    let media_info = ffmpeg::get_media_info(&file_path)
        .map_err(|e| AppError::sidecar(format!("Failed to read media info: {e}")))?;

    let mut project = Project::load(&project_id).map_err(AppError::not_found)?;
    project.source_path = Some(file_path.clone());
    project.save_checkpoint(ProjectStatus::Downloaded)
        .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;

    emit_progress(&app, "download", 1.0, "Local file added");

    tracing::info!("Added local file to project {}: {}", project_id, file_path);

    Ok(serde_json::json!({
        "duration": media_info.duration,
        "width": media_info.width,
        "height": media_info.height,
        "codec": media_info.codec,
    }))
}

#[tauri::command]
pub async fn validate_download_url(url: String) -> Result<bool, String> {
    Ok(ytdlp::validate_url(&url))
}

#[tauri::command]
pub async fn get_video_info(url: String) -> Result<serde_json::Value, String> {
    ytdlp::get_video_info(&url)
}
