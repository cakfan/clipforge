use serde::Serialize;

#[derive(Serialize)]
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
    format!("Hello, {}! You've been greeted from Rust!", name)
}
