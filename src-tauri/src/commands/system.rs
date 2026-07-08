use crate::sidecar::gpu;

#[derive(serde::Serialize)]
pub struct AppInfo {
    pub app_version: String,
    pub tauri_version: String,
}

#[tauri::command]
pub fn get_app_info() -> Result<AppInfo, String> {
    Ok(AppInfo {
        app_version: "0.1.0".to_string(),
        tauri_version: "2".to_string(),
    })
}

#[tauri::command]
pub fn greet(name: &str) -> String {
    format!("Hello, {name}! You've been greeted from Rust!")
}

#[tauri::command]
pub fn get_gpu_info() -> gpu::GpuInfo {
    gpu::detect_gpu()
}
