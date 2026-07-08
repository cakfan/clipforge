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
pub fn delete_api_key(provider: String) -> Result<(), String> {
    credentials::delete_api_key(&provider)
}
