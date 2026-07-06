use std::process::Command;

const FFMPEG_BIN: &str = "ffmpeg";

pub fn check_version() -> Result<String, String> {
    let output = Command::new(FFMPEG_BIN)
        .arg("-version")
        .output()
        .map_err(|e| format!("Failed to spawn ffmpeg: {}", e))?;

    if !output.status.success() {
        return Err("ffmpeg exited with non-zero status".to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let version_line = stdout.lines().next().unwrap_or("unknown").to_string();
    Ok(version_line)
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct MediaInfo {
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub codec: String,
}

pub fn get_media_info(path: &str) -> Result<MediaInfo, String> {
    let output = Command::new(FFMPEG_BIN)
        .args([
            "-i", path,
            "-f", "null",
            "-",
        ])
        .output()
        .map_err(|e| format!("Failed to spawn ffmpeg: {}", e))?;

    let stderr = String::from_utf8_lossy(&output.stderr);

    let duration = stderr
        .lines()
        .find(|l| l.contains("Duration:"))
        .and_then(|l| {
            let parts: Vec<&str> = l.split(|c| c == ' ' || c == ',').collect();
            for part in parts {
                if part.contains(':') && part.chars().filter(|c| *c == ':').count() == 2 {
                    let parts: Vec<&str> = part.split(':').collect();
                    if parts.len() == 3 {
                        let h: f64 = parts[0].parse().unwrap_or(0.0);
                        let m: f64 = parts[1].parse().unwrap_or(0.0);
                        let s: f64 = parts[2].parse().unwrap_or(0.0);
                        return Some(h * 3600.0 + m * 60.0 + s);
                    }
                }
            }
            None
        })
        .unwrap_or(0.0);

    let (width, height) = stderr
        .lines()
        .find(|l| l.contains("Stream") && l.contains("Video:"))
        .and_then(|l| {
            let re = regex::Regex::new(r"(\d+)x(\d+)").ok()?;
            re.captures(l).map(|caps| {
                (
                    caps.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0),
                    caps.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(0),
                )
            })
        })
        .unwrap_or((0, 0));

    let codec = stderr
        .lines()
        .find(|l| l.contains("Stream") && l.contains("Video:"))
        .and_then(|l| {
            let parts: Vec<&str> = l.split(|c| c == ',' || c == ' ').collect();
            for (i, p) in parts.iter().enumerate() {
                if *p == "Video:" && i + 1 < parts.len() {
                    return Some(parts[i + 1].to_string());
                }
            }
            None
        })
        .unwrap_or_default();

    Ok(MediaInfo {
        duration,
        width,
        height,
        codec,
    })
}

pub fn extract_audio(video_path: &str, audio_path: &str) -> Result<(), String> {
    let output = Command::new(FFMPEG_BIN)
        .args([
            "-i", video_path,
            "-vn",
            "-acodec", "libmp3lame",
            "-q:a", "2",
            "-y",
            audio_path,
        ])
        .output()
        .map_err(|e| format!("Failed to spawn ffmpeg for audio extraction: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Audio extraction failed: {}", stderr));
    }

    Ok(())
}

pub fn validate_local_file(path: &str) -> Result<(), String> {
    let p = std::path::Path::new(path);
    if !p.exists() {
        return Err(format!("File not found: {}", path));
    }
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "mp4" | "mov" | "mkv" | "avi" | "webm" | "m4v" => Ok(()),
        _ => Err(format!("Unsupported file format: .{}", ext)),
    }
}
