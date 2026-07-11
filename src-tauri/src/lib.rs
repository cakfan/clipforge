mod commands;
mod sidecar;
mod ai;
mod state;

use std::sync::{Mutex, OnceLock};
use tauri::AppHandle;
use tauri::Emitter;
use tauri::Manager;

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::builder()
                .with_default_directive(tracing::Level::INFO.into())
                .from_env_lossy(),
        )
        .with_file(true)
        .with_line_number(true)
        .init();
}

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

static SIDECAR_CACHE: OnceLock<Mutex<Option<serde_json::Value>>> = OnceLock::new();

fn fetch_sidecar_versions_raw() -> Result<serde_json::Value, String> {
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

#[tauri::command]
fn get_sidecar_versions() -> Result<serde_json::Value, String> {
    let cache = SIDECAR_CACHE.get_or_init(|| Mutex::new(None));
    let mut guard = cache.lock().map_err(|_| "Cache lock poisoned".to_string())?;
    if let Some(ref cached) = *guard {
        return Ok(cached.clone());
    }
    let versions = fetch_sidecar_versions_raw()?;
    *guard = Some(versions.clone());
    Ok(versions)
}

#[tauri::command]
fn refresh_sidecar_versions() -> Result<serde_json::Value, String> {
    let cache = SIDECAR_CACHE.get_or_init(|| Mutex::new(None));
    let versions = fetch_sidecar_versions_raw()?;
    let mut guard = cache.lock().map_err(|_| "Cache lock poisoned".to_string())?;
    *guard = Some(versions.clone());
    Ok(versions)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    init_tracing();
    tracing::info!("Starting ClipForge");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .setup(move |app| {
            let worker_tx = commands::queue_worker::start_worker(app.handle().clone());
            app.manage(commands::queue_worker::WorkerSender(worker_tx));
            tracing::info!("Queue worker started");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::get_app_info,
            commands::system::greet,
            commands::system::get_gpu_info,
            get_sidecar_versions,
            refresh_sidecar_versions,
            commands::download::start_download,
            commands::download::add_local_file,
            commands::download::validate_download_url,
            commands::download::get_video_info,
            commands::transcribe::transcribe_with_whisper,
            commands::ai::analyze_highlights,
            commands::ai::list_models,
            commands::ai::set_transcript,
            commands::project::create_project,
            commands::project::get_project,
            commands::project::list_projects,
            commands::project::delete_project,
            commands::render::render_clip,
            commands::render::detect_faces,
            commands::credentials::save_api_key,
            commands::credentials::get_api_key,
            commands::credentials::has_api_key,
            commands::credentials::check_all_api_keys,
            commands::credentials::delete_api_key,
            commands::project::list_incomplete_projects,
            commands::project::resume_project,
            commands::project::set_project_caption_style,
            commands::project::delete_clip_render,
            commands::queue::get_queue,
            commands::queue::add_job,
            commands::queue::remove_job,
            commands::queue::clear_completed_jobs,
            commands::queue::retry_failed_job,
            commands::model::get_model_info,
            commands::model::download_model,
            commands::install::check_sidecar,
            commands::install::install_sidecar,
            commands::install::reinstall_sidecar,
            commands::storage::get_storage_usage,
            commands::storage::cleanup_temp_files,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                let _ = window.emit("app-closing", ());
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
