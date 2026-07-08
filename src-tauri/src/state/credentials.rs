const SERVICE_NAME: &str = "com.clipforge.api-key";

pub fn save_api_key(provider: &str, key: &str) -> Result<(), String> {
    let entry = keyring::Entry::new(SERVICE_NAME, provider)
        .map_err(|e| format!("Failed to create credential entry: {}", e))?;
    entry
        .set_password(key)
        .map_err(|e| format!("Failed to save API key: {}", e))?;
    Ok(())
}

pub fn get_api_key(provider: &str) -> Result<String, String> {
    let entry = keyring::Entry::new(SERVICE_NAME, provider)
        .map_err(|e| format!("Failed to create credential entry: {}", e))?;
    entry
        .get_password()
        .map_err(|_| format!("No API key found for provider '{provider}'. Please save it first."))
}

pub fn has_api_key(provider: &str) -> bool {
    keyring::Entry::new(SERVICE_NAME, provider)
        .and_then(|e| e.get_password())
        .is_ok()
}

pub fn delete_api_key(provider: &str) -> Result<(), String> {
    let entry = keyring::Entry::new(SERVICE_NAME, provider)
        .map_err(|e| format!("Failed to create credential entry: {}", e))?;
    entry
        .delete_password()
        .map_err(|e| format!("Failed to delete API key: {}", e))?;
    Ok(())
}
