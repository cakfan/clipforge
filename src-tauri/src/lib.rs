mod commands;
mod sidecar;
mod ai;
mod state;

use tauri::AppHandle;
use tauri::Emitter;

#[derive(Clone, serde::Serialize)]
pub struct ProgressPayload {
    pub stage: String,
    pub progress: f64,
    pub message: String,
}

pub fn emit_progress(app: &AppHandle, stage: &str, progress: f64, message: &str) {
    let _ = app.emit("progress", ProgressPayload {
        stage: stage.to_string(),
        progress,
        message: message.to_string(),
    });
}

#[tauri::command]
fn get_sidecar_versions() -> Result<serde_json::Value, String> {
    let ffmpeg_version = sidecar::ffmpeg::check_version()
        .unwrap_or_else(|e| format!("Error: {}", e));
    let ytdlp_version = sidecar::ytdlp::check_version()
        .unwrap_or_else(|e| format!("Error: {}", e));
    let whisper_version = sidecar::whisper::check_version()
        .unwrap_or_else(|e| format!("Error: {}", e));

    Ok(serde_json::json!({
        "ffmpeg": ffmpeg_version,
        "yt-dlp": ytdlp_version,
        "whisper": whisper_version,
    }))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            commands::system::get_app_info,
            commands::system::greet,
            get_sidecar_versions,
            commands::download::start_download,
            commands::download::add_local_file,
            commands::download::validate_download_url,
            commands::download::get_video_info,
            commands::transcribe::transcribe_with_whisper,
            commands::ai::analyze_highlights,
            commands::ai::set_transcript,
            commands::project::create_project,
            commands::project::get_project,
            commands::project::list_projects,
            commands::project::delete_project,
            commands::render::render_clip,
            commands::render::detect_faces,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                let _ = window.emit("app-closing", ());
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
