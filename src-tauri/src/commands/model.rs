use crate::state::error::AppError;
use crate::emit_progress;
use std::path::PathBuf;
use tauri::AppHandle;

pub struct WhisperModel {
    pub name: &'static str,
    pub filename: &'static str,
    pub url: &'static str,
    pub size_mb: &'static str,
}

const MODELS: &[WhisperModel] = &[
    WhisperModel {
        name: "tiny",
        filename: "ggml-tiny-q5_1.bin",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny-q5_1.bin",
        size_mb: "31.0 MB",
    },
    WhisperModel {
        name: "base",
        filename: "ggml-base-q5_1.bin",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base-q5_1.bin",
        size_mb: "79.6 MB",
    },
    WhisperModel {
        name: "small",
        filename: "ggml-small-q5_1.bin",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
        size_mb: "251 MB",
    },
];

pub fn models_dir() -> PathBuf {
    let base = match std::env::var("CLIPFORGE_DATA_DIR") {
        Ok(dir) => PathBuf::from(dir),
        Err(_) => {
            #[cfg(target_os = "windows")]
            {
                let appdata = std::env::var("APPDATA").unwrap_or_else(|_| {
                    let home = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string());
                    PathBuf::from(home).join("AppData").join("Roaming").to_string_lossy().to_string()
                });
                PathBuf::from(appdata)
            }
            #[cfg(not(target_os = "windows"))]
            {
                PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".to_string())).join(".local").join("share")
            }
        }
    };
    base.join("clipforge").join("models")
}

pub fn model_path(model_name: &str) -> PathBuf {
    let m = MODELS.iter().find(|m| m.name == model_name).unwrap_or(&MODELS[1]);
    models_dir().join(m.filename)
}

fn model_info(model_name: &str) -> &'static WhisperModel {
    MODELS.iter().find(|m| m.name == model_name).unwrap_or(&MODELS[1])
}

#[derive(serde::Serialize)]
pub struct ModelInfo {
    pub exists: bool,
    pub filename: String,
    pub size: String,
}

#[tauri::command]
pub fn get_model_info(model: Option<String>) -> ModelInfo {
    let name = model.as_deref().unwrap_or("base");
    let m = model_info(name);
    ModelInfo {
        exists: model_path(name).exists(),
        filename: m.filename.to_string(),
        size: m.size_mb.to_string(),
    }
}

#[tauri::command]
pub async fn download_model(app: AppHandle, model: Option<String>) -> Result<(), AppError> {
    let name = model.as_deref().unwrap_or("base");
    let m = model_info(name);
    let dir = models_dir();
    std::fs::create_dir_all(&dir)
        .map_err(|e| AppError::internal(format!("Failed to create models directory: {e}")))?;

    let dest = model_path(name);

    if dest.exists() {
        emit_progress(&app, "model", 1.0, "Model already downloaded");
        return Ok(());
    }

    emit_progress(&app, "model", 0.0, &format!("Downloading {} ({})...", m.filename, m.size_mb));

    let client = reqwest::Client::builder()
        .user_agent("ClipForge/1.0")
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| AppError::internal(format!("Failed to create HTTP client: {e}")))?;

    let mut response = client
        .get(m.url)
        .send()
        .await
        .map_err(|e| AppError::network(format!("Failed to start download: {e}")))?;

    if !response.status().is_success() {
        let status = response.status();
        return Err(AppError::network(format!(
            "Server returned {status}. The model URL may have changed."
        )));
    }

    let total_size = response
        .content_length()
        .unwrap_or(0);

    let mut downloaded: u64 = 0;
    let mut last_emit: u64 = 0;

    use tokio::io::AsyncWriteExt;
    let mut file = tokio::fs::File::create(&dest)
        .await
        .map_err(|e| AppError::internal(format!("Failed to create file: {e}")))?;

    while let Some(chunk) = response.chunk().await.map_err(|e| AppError::network(format!("Download error: {e}")))? {
        file.write_all(&chunk)
            .await
            .map_err(|e| AppError::internal(format!("Failed to write file: {e}")))?;

        downloaded += chunk.len() as u64;

        // Throttle progress emits to avoid flooding
        if downloaded - last_emit < 65536 && downloaded != total_size {
            continue;
        }
        last_emit = downloaded;

        let mb = downloaded as f64 / 1_048_576.0;
        if total_size > 0 {
            let pct = (downloaded as f64 / total_size as f64).min(1.0);
            emit_progress(
                &app,
                "model",
                pct,
                &format!("Downloading... {:.0}% ({:.1} MB / {})", pct * 100.0, mb, m.size_mb),
            );
        } else {
            emit_progress(
                &app,
                "model",
                0.0,
                &format!("Downloading... {:.1} MB", mb),
            );
        }
    }

    file.flush()
        .await
        .map_err(|e| AppError::internal(format!("Failed to finalize file: {e}")))?;

    emit_progress(&app, "model", 1.0, "Download complete");

    tracing::info!("Downloaded whisper.cpp model to {:?}", dest);

    Ok(())
}
