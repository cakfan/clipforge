pub mod ffmpeg;
pub mod ytdlp;
pub mod reframe;
pub mod caption;
pub mod whisper;
pub mod detect;
pub mod spawn;
pub mod gpu;

use std::path::PathBuf;

pub fn bin_dir() -> PathBuf {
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
    base.join("clipforge").join("bin")
}
