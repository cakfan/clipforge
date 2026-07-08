use crate::sidecar::bin_dir;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::AppHandle;

fn data_dir() -> PathBuf {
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
    base.join("clipforge")
}

fn clipforge_root() -> PathBuf {
    data_dir()
}

fn models_dir() -> PathBuf {
    clipforge_root().join("models")
}

fn projects_dir() -> PathBuf {
    clipforge_root().join("projects")
}

fn dir_size(path: &std::path::Path) -> u64 {
    let mut total = 0u64;
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                total += dir_size(&path);
            } else if let Ok(meta) = std::fs::metadata(&path) {
                total += meta.len();
            }
        }
    }
    total
}

fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageEntry {
    pub label: String,
    pub path: String,
    pub bytes: u64,
    pub formatted: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageUsage {
    pub entries: Vec<StorageEntry>,
    pub total_bytes: u64,
    pub total_formatted: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanupResult {
    pub bytes_freed: u64,
    pub formatted: String,
    pub details: Vec<String>,
}

#[tauri::command]
pub fn get_storage_usage() -> Result<StorageUsage, String> {
    let root = clipforge_root();
    let mut entries = Vec::new();

    let bin = bin_dir();
    let bin_size = dir_size(&bin);
    entries.push(StorageEntry {
        label: "Sidecar binaries".into(),
        path: bin.to_string_lossy().to_string(),
        bytes: bin_size,
        formatted: format_size(bin_size),
    });

    let models = models_dir();
    let model_size = dir_size(&models);
    entries.push(StorageEntry {
        label: "AI models".into(),
        path: models.to_string_lossy().to_string(),
        bytes: model_size,
        formatted: format_size(model_size),
    });

    let projects = projects_dir();
    let projects_size = dir_size(&projects);
    entries.push(StorageEntry {
        label: "Project data".into(),
        path: projects.to_string_lossy().to_string(),
        bytes: projects_size,
        formatted: format_size(projects_size),
    });

    let total = bin_size + model_size + projects_size;

    Ok(StorageUsage {
        entries,
        total_bytes: total,
        total_formatted: format_size(total),
    })
}

#[tauri::command]
pub fn cleanup_temp_files(app: AppHandle) -> Result<CleanupResult, String> {
    let mut bytes_freed = 0u64;
    let mut details = Vec::new();

    let temp = std::env::temp_dir();

    // Clean clipforge temp zip files
    if let Ok(entries) = std::fs::read_dir(&temp) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.starts_with("clipforge_") && name.ends_with(".zip") {
                if let Ok(meta) = std::fs::metadata(&path) {
                    let size = meta.len();
                    if std::fs::remove_file(&path).is_ok() {
                        bytes_freed += size;
                        details.push(format!("Removed temp archive: {}", name));
                    }
                }
            }
        }
    }

    // Clean face detection temp frames
    let frames_dir = temp.join("clipforge_faces");
    if frames_dir.exists() {
        let size = dir_size(&frames_dir);
        if std::fs::remove_dir_all(&frames_dir).is_ok() {
            bytes_freed += size;
            details.push(format!("Removed face detection frames ({})", format_size(size)));
        }
    }

    // Clean intermediate files from completed projects
    let projects = projects_dir();
    if projects.exists() {
        if let Ok(entries) = std::fs::read_dir(&projects) {
            for entry in entries.flatten() {
                let project_dir = entry.path();
                if !project_dir.is_dir() {
                    continue;
                }

                // Clean audio.mp3
                let audio = project_dir.join("audio.mp3");
                if let Ok(meta) = std::fs::metadata(&audio) {
                    if std::fs::remove_file(&audio).is_ok() {
                        bytes_freed += meta.len();
                        details.push(format!("Removed audio.mp3 from {}", project_dir.file_name().unwrap_or_default().to_string_lossy()));
                    }
                }

                // Clean transcript_whisper.json
                let transcript = project_dir.join("transcript_whisper.json");
                if let Ok(meta) = std::fs::metadata(&transcript) {
                    if std::fs::remove_file(&transcript).is_ok() {
                        bytes_freed += meta.len();
                        details.push(format!("Removed transcript_whisper.json from {}", project_dir.file_name().unwrap_or_default().to_string_lossy()));
                    }
                }

                // Clean rendered/ intermediate files (keep final .mp4)
                let rendered = project_dir.join("rendered");
                if rendered.exists() {
                    if let Ok(rendered_entries) = std::fs::read_dir(&rendered) {
                        for rendered_entry in rendered_entries.flatten() {
                            let rpath = rendered_entry.path();
                            let rname = rpath.file_name().and_then(|n| n.to_str()).unwrap_or("");
                            // Remove intermediate files but keep final clip_N.mp4
                            if rname.ends_with("_crop.mp4") || rname.ends_with(".wav") || rname.ends_with(".ass") || rname.contains("_transcript") {
                                if let Ok(meta) = std::fs::metadata(&rpath) {
                                    if std::fs::remove_file(&rpath).is_ok() {
                                        bytes_freed += meta.len();
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let _ = app;

    Ok(CleanupResult {
        bytes_freed,
        formatted: format_size(bytes_freed),
        details,
    })
}
