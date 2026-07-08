use crate::emit_progress;
use crate::sidecar::bin_dir;
use crate::state::error::AppError;
use std::path::{Path, PathBuf};
use tauri::AppHandle;
use tauri::Emitter;

pub struct SidecarInfo {
    pub name: &'static str,
    pub filename: &'static str,
    pub url: &'static str,
    pub archive: bool,
    pub archive_extract: &'static [&'static str],
}

const SIDECARS: &[SidecarInfo] = &[
    SidecarInfo {
        name: "yt-dlp",
        filename: "yt-dlp.exe",
        url: "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe",
        archive: false,
        archive_extract: &[],
    },
    SidecarInfo {
        name: "ffmpeg",
        filename: "ffmpeg.exe",
        url: "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip",
        archive: true,
        archive_extract: &["ffmpeg.exe", "ffprobe.exe"],
    },
    SidecarInfo {
        name: "whisper",
        filename: "whisper.exe",
        url: "https://github.com/ggml-org/whisper.cpp/releases/latest/download/whisper-bin-x64.zip",
        archive: true,
        archive_extract: &["whisper-cli.exe"],
    },
];

fn binary_path(name: &str) -> PathBuf {
    let info = SIDECARS.iter().find(|s| s.name == name).unwrap();
    bin_dir().join(info.filename)
}

#[derive(serde::Serialize)]
pub struct SidecarStatus {
    pub installed: bool,
    pub name: String,
    pub path: String,
    pub version: String,
}

#[tauri::command]
pub fn check_sidecar(name: String) -> SidecarStatus {
    let path = binary_path(&name);
    let installed = path.exists();
    let version = if installed {
        get_binary_version(&path).unwrap_or_else(|_| "unknown".to_string())
    } else {
        String::new()
    };

    SidecarStatus {
        installed,
        name,
        path: path.to_string_lossy().to_string(),
        version,
    }
}

fn get_binary_version(path: &Path) -> Result<String, String> {
    let output = std::process::Command::new(path)
        .arg("--version")
        .output()
        .map_err(|e| format!("Failed to run: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout.lines().next().unwrap_or("unknown").trim().to_string())
}

#[tauri::command]
pub async fn install_sidecar(
    app: AppHandle,
    name: String,
) -> Result<(), AppError> {
    let info = SIDECARS.iter().find(|s| s.name == name)
        .ok_or_else(|| AppError::validation(format!("Unknown sidecar: {name}")))?;

    let dir = bin_dir();
    std::fs::create_dir_all(&dir)
        .map_err(|e| AppError::internal(format!("Failed to create bin directory: {e}")))?;

    let dest_path = binary_path(&name);

    if dest_path.exists() {
        emit_progress(&app, &format!("install_{}", name), 1.0, "Already installed");
        return Ok(());
    }

    emit_progress(
        &app,
        &format!("install_{}", name),
        0.0,
        &format!("Downloading {}...", info.name),
    );

    let client = reqwest::Client::builder()
        .user_agent("ClipForge/1.0")
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| AppError::internal(format!("Failed to create HTTP client: {e}")))?;

    let mut response = client
        .get(info.url)
        .send()
        .await
        .map_err(|e| AppError::network(format!("Failed to download {}: {e}", info.name)))?;

    if !response.status().is_success() {
        return Err(AppError::network(format!(
            "Server returned {} for {}. The download URL may have changed.",
            response.status(),
            info.name
        )));
    }

    let total_size = response.content_length().unwrap_or(0);

    if info.archive {
        download_and_extract_archive(
            &app, info, response, total_size, &dir, &dest_path
        ).await?;
    } else {
        download_single_file(
            &app, info, response, total_size, &dest_path
        ).await?;
    }

    rename_extracted_if_needed(info, &dest_path)?;

    let label = format!("install_{}", name);
    emit_progress(&app, &label, 1.0, &format!("{} installed", info.name));

    tracing::info!("Installed {} to {:?}", info.name, dest_path);

    Ok(())
}

/// Ensure a sidecar is installed. If missing, auto-install it.
pub async fn ensure_sidecar(app: &AppHandle, name: &str) -> Result<(), AppError> {
    let bin = binary_path(name);
    if bin.exists() {
        return Ok(());
    }

    // Also check if it's available via PATH
    let in_path = std::process::Command::new(name)
        .arg("--version")
        .output()
        .is_ok();
    if in_path {
        return Ok(());
    }

    install_sidecar(app.clone(), name.to_string()).await
}

/// Reinstall a sidecar (force download even if already installed).
#[tauri::command]
pub async fn reinstall_sidecar(
    app: AppHandle,
    name: String,
) -> Result<(), AppError> {
    let info = SIDECARS.iter().find(|s| s.name == name)
        .ok_or_else(|| AppError::validation(format!("Unknown sidecar: {name}")))?;

    let dir = bin_dir();
    std::fs::create_dir_all(&dir)
        .map_err(|e| AppError::internal(format!("Failed to create bin directory: {e}")))?;

    let dest_path = binary_path(&name);

    // Remove existing binary so install proceeds
    if dest_path.exists() {
        std::fs::remove_file(&dest_path).ok();
        // Also remove ffprobe.exe for ffmpeg
        if name == "ffmpeg" {
            let ffprobe = bin_dir().join("ffprobe.exe");
            std::fs::remove_file(&ffprobe).ok();
        }
        // Also remove old whisper-cli.exe for whisper
        if name == "whisper" {
            let old = bin_dir().join("whisper-cli.exe");
            std::fs::remove_file(&old).ok();
        }
    }

    emit_progress(
        &app,
        &format!("install_{}", name),
        0.0,
        &format!("Downloading {}...", info.name),
    );

    let client = reqwest::Client::builder()
        .user_agent("ClipForge/1.0")
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| AppError::internal(format!("Failed to create HTTP client: {e}")))?;

    let mut response = client
        .get(info.url)
        .send()
        .await
        .map_err(|e| AppError::network(format!("Failed to download {}: {e}", info.name)))?;

    if !response.status().is_success() {
        return Err(AppError::network(format!(
            "Server returned {} for {}. The download URL may have changed.",
            response.status(),
            info.name
        )));
    }

    let total_size = response.content_length().unwrap_or(0);

    if info.archive {
        download_and_extract_archive(
            &app, info, response, total_size, &dir, &dest_path
        ).await?;
    } else {
        download_single_file(
            &app, info, response, total_size, &dest_path
        ).await?;
    }

    let label = format!("install_{}", name);
    emit_progress(&app, &label, 1.0, &format!("{} updated", info.name));

    rename_extracted_if_needed(info, &dest_path)?;

    let label = format!("install_{}", name);
    emit_progress(&app, &label, 1.0, &format!("{} updated", info.name));

    tracing::info!("Updated {} to {:?}", info.name, dest_path);

    Ok(())
}

fn rename_extracted_if_needed(info: &SidecarInfo, dest_path: &Path) -> Result<(), AppError> {
    if dest_path.exists() {
        return Ok(());
    }
    for extracted in info.archive_extract {
        let extracted_path = bin_dir().join(extracted);
        if extracted_path.exists() {
            std::fs::rename(&extracted_path, &dest_path)
                .map_err(|e| AppError::internal(format!(
                    "Failed to rename extracted file '{}' to '{}': {e}",
                    extracted, info.filename,
                )))?;
            tracing::info!("Renamed extracted {} to {}", extracted, info.filename);
        }
    }
    Ok(())
}

async fn download_single_file(
    app: &AppHandle,
    info: &SidecarInfo,
    mut response: reqwest::Response,
    total_size: u64,
    dest_path: &Path,
) -> Result<(), AppError> {
    use tokio::io::AsyncWriteExt;

    let mut file = tokio::fs::File::create(dest_path)
        .await
        .map_err(|e| AppError::internal(format!("Failed to create file: {e}")))?;

    let mut downloaded: u64 = 0;
    let mut last_emit: u64 = 0;

    while let Some(chunk) = response.chunk().await
        .map_err(|e| AppError::network(format!("Download error: {e}")))?
    {
        file.write_all(&chunk)
            .await
            .map_err(|e| AppError::internal(format!("Failed to write file: {e}")))?;

        downloaded += chunk.len() as u64;

        if downloaded - last_emit < 65536 && downloaded != total_size {
            continue;
        }
        last_emit = downloaded;

        emit_progress_for_download(app, info.name, downloaded, total_size);
    }

    file.flush().await.map_err(|e| AppError::internal(format!("Failed to finalize: {e}")))?;

    // Make executable on Unix
    #[cfg(not(target_os = "windows"))]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dest_path, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| AppError::internal(format!("Failed to set permissions: {e}")))?;
    }

    Ok(())
}

async fn download_and_extract_archive(
    app: &AppHandle,
    info: &SidecarInfo,
    mut response: reqwest::Response,
    total_size: u64,
    bin_dir: &Path,
    dest_path: &Path,
) -> Result<(), AppError> {
    use tokio::io::AsyncWriteExt;

    // Download entire archive to temp file
    let temp_dir = std::env::temp_dir();
    let temp_file = temp_dir.join(format!("clipforge_{}.zip", info.name));

    let mut file = tokio::fs::File::create(&temp_file)
        .await
        .map_err(|e| AppError::internal(format!("Failed to create temp file: {e}")))?;

    let mut downloaded: u64 = 0;
    let mut last_emit: u64 = 0;

    while let Some(chunk) = response.chunk().await
        .map_err(|e| AppError::network(format!("Download error: {e}")))?
    {
        file.write_all(&chunk)
            .await
            .map_err(|e| AppError::internal(format!("Failed to write temp file: {e}")))?;

        downloaded += chunk.len() as u64;

        if downloaded - last_emit < 131072 && downloaded != total_size {
            continue;
        }
        last_emit = downloaded;

        emit_progress_for_download(app, info.name, downloaded, total_size);
    }

    file.flush().await.map_err(|e| AppError::internal(format!("Failed to finalize: {e}")))?;
    drop(file);

    emit_progress(app, &format!("install_{}", info.name), 0.95, &format!("Extracting {}...", info.name));

    // Extract archive
    let file = std::fs::File::open(&temp_file)
        .map_err(|e| AppError::internal(format!("Failed to open archive: {e}")))?;

    if info.name == "ffmpeg" {
        extract_ffmpeg_zip(file, bin_dir, info.archive_extract)?;
    } else {
        extract_zip(file, bin_dir, info.archive_extract)?;
    }

    std::fs::remove_file(&temp_file).ok();

    Ok(())
}

fn extract_zip<R: std::io::Read + std::io::Seek>(
    reader: R,
    bin_dir: &Path,
    _extract_files: &[&str],
) -> Result<(), AppError> {
    let mut archive = zip::ZipArchive::new(reader)
        .map_err(|e| AppError::internal(format!("Failed to read zip: {e}")))?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)
            .map_err(|e| AppError::internal(format!("Failed to read zip entry: {e}")))?;

        let entry_path = entry.name().replace('\\', "/");

        // Skip directories
        if entry_path.ends_with('/') {
            continue;
        }

        // Use the last component as filename (strip any directory path)
        let filename = entry_path.rsplit('/').next().unwrap_or(&entry_path).to_string();
        let dest = bin_dir.join(&filename);

        let mut out = std::fs::File::create(&dest)
            .map_err(|e| AppError::internal(format!("Failed to create {filename}: {e}")))?;
        std::io::copy(&mut entry, &mut out)
            .map_err(|e| AppError::internal(format!("Failed to extract {filename}: {e}")))?;

        #[cfg(not(target_os = "windows"))]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(0o755)).ok();
        }

        tracing::info!("Extracted {} to {:?}", filename, dest);
    }

    Ok(())
}

fn extract_ffmpeg_zip<R: std::io::Read + std::io::Seek>(
    reader: R,
    bin_dir: &Path,
    extract_files: &[&str],
) -> Result<(), AppError> {
    let mut archive = zip::ZipArchive::new(reader)
        .map_err(|e| AppError::internal(format!("Failed to read zip: {e}")))?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)
            .map_err(|e| AppError::internal(format!("Failed to read zip entry: {e}")))?;

        let entry_path = entry.name().replace('\\', "/");

        // FFmpeg essential build has: ffmpeg-7.x-essentials_build/bin/ffmpeg.exe
        let wanted = extract_files.iter().find(|f| entry_path.ends_with(**f));
        if let Some(filename) = wanted {
            let dest = bin_dir.join(filename);
            let mut out = std::fs::File::create(&dest)
                .map_err(|e| AppError::internal(format!("Failed to create {filename}: {e}")))?;
            std::io::copy(&mut entry, &mut out)
                .map_err(|e| AppError::internal(format!("Failed to extract {filename}: {e}")))?;

            #[cfg(not(target_os = "windows"))]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(0o755)).ok();
            }

            tracing::info!("Extracted {} to {:?}", filename, dest);
        }
    }

    Ok(())
}

fn emit_progress_for_download(app: &AppHandle, name: &str, downloaded: u64, total_size: u64) {
    let mb = downloaded as f64 / 1_048_576.0;

    let (pct, msg) = if total_size > 0 {
        let pct = (downloaded as f64 / total_size as f64).min(1.0);
        let total_mb = total_size as f64 / 1_048_576.0;
        (
            pct,
            format!("Downloading {}... {:.0}% ({:.1} MB / {:.0} MB)", name, pct * 100.0, mb, total_mb),
        )
    } else {
        (0.0, format!("Downloading {}... {:.1} MB", name, mb))
    };

    let _ = app.emit("progress", crate::ProgressPayload {
        stage: format!("install_{}", name),
        progress: pct,
        message: msg,
    });
}
