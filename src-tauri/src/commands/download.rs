use crate::sidecar::ffmpeg;
use crate::sidecar::ytdlp;
use crate::state::project::{Project, ProjectStatus};
use crate::emit_progress;
use std::sync::mpsc;
use tauri::AppHandle;
#[tauri::command]
pub async fn start_download(
    app: AppHandle,
    project_id: String,
    url: String,
    cookies_path: Option<String>,
) -> Result<(), String> {
    let mut project = Project::load(&project_id)?;
    project.source_url = Some(url.clone());
    project.update_status(ProjectStatus::Downloading);
    project.save()?;

    let output_path = project.video_path().to_string_lossy().to_string();
    let url_clone = url.clone();
    let cookies = cookies_path.clone();

    let (tx, rx) = mpsc::channel::<ytdlp::DownloadProgress>();

    let download_handle = std::thread::spawn(move || {
        ytdlp::download_video(&url_clone, &output_path, tx, cookies.as_deref())
    });

    while let Ok(progress) = rx.recv() {
        emit_progress(
            &app,
            "download",
            progress.percent / 100.0,
            &format!("Downloading... {:.1}%", progress.percent),
        );
    }

    download_handle
        .join()
        .map_err(|_| "Download thread panicked".to_string())?
        .map_err(|e| {
            let _ = Project::load(&project_id).map(|mut p| {
                p.update_status(ProjectStatus::Error(e.clone()));
                let _ = p.save();
            });
            e
        })?;

    project.update_status(ProjectStatus::Downloaded);
    project.save()?;

    emit_progress(&app, "download", 1.0, "Download complete");

    let _ = ytdlp::get_subtitles(&url, &project.project_dir().to_string_lossy());

    Ok(())
}

#[tauri::command]
pub async fn add_local_file(
    app: AppHandle,
    project_id: String,
    file_path: String,
) -> Result<serde_json::Value, String> {
    ffmpeg::validate_local_file(&file_path)?;
    let media_info = ffmpeg::get_media_info(&file_path)?;

    let mut project = Project::load(&project_id)?;
    project.source_path = Some(file_path.clone());
    project.update_status(ProjectStatus::Downloaded);
    project.save()?;

    emit_progress(&app, "download", 1.0, "Local file added");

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
