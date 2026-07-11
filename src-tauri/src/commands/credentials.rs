use crate::state::credentials;

#[tauri::command]
pub fn save_api_key(provider: String, key: String) -> Result<(), String> {
    credentials::save_api_key(&provider, &key)
}

#[tauri::command]
pub fn get_api_key(provider: String) -> Result<Option<String>, String> {
    match credentials::get_api_key(&provider) {
        Ok(key) => Ok(Some(key)),
        Err(_) => Ok(None),
    }
}

#[tauri::command]
pub fn has_api_key(provider: String) -> Result<bool, String> {
    Ok(credentials::has_api_key(&provider))
}

#[tauri::command]
pub fn check_all_api_keys() -> Result<serde_json::Value, String> {
    let providers = ["openai", "anthropic", "gemini", "openrouter", "groq"];
    let mut map = serde_json::Map::new();
    for p in &providers {
        map.insert(p.to_string(), serde_json::json!(credentials::has_api_key(p)));
    }
    Ok(serde_json::Value::Object(map))
}

#[tauri::command]
pub fn delete_api_key(provider: String) -> Result<(), String> {
    credentials::delete_api_key(&provider)
}
