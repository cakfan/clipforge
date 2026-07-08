use crate::sidecar::bin_dir;
use std::io::BufRead;
use std::process::{Command, Stdio};

pub(crate) fn ffmpeg_path() -> String {
    let appdata_bin = bin_dir().join("ffmpeg.exe");
    if appdata_bin.exists() {
        return appdata_bin.to_string_lossy().to_string();
    }
    "ffmpeg".to_string()
}

pub fn check_version() -> Result<String, String> {
    let output = Command::new(ffmpeg_path())
        .arg("-version")
        .output()
        .map_err(|e| format!("Failed to spawn ffmpeg: {e}"))?;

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
    let output = Command::new(ffmpeg_path())
        .args([
            "-i", path,
            "-f", "null",
            "-",
        ])
        .output()
        .map_err(|e| format!("Failed to spawn ffmpeg: {e}"))?;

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

pub async fn extract_audio(
    video_path: &str,
    audio_path: &str,
    total_duration: f64,
    progress: Option<std::sync::mpsc::Sender<f64>>,
) -> Result<(), String> {
    let mut child = Command::new(ffmpeg_path())
        .args([
            "-nostdin",
            "-threads",
            "0",
            "-fflags",
            "+genpts+nobuffer",
            "-i",
            video_path,
            "-progress",
            "pipe:1",
            "-vn",
            "-acodec",
            "pcm_s16le",
            "-ar",
            "16000",
            "-ac",
            "1",
            "-y",
            audio_path,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn ffmpeg: {e}"))?;

    let stdout = child.stdout.take().ok_or("No stdout from ffmpeg")?;
    let stderr = child.stderr.take().ok_or("No stderr from ffmpeg")?;

    let stderr_handle = std::thread::spawn(move || {
        let reader = std::io::BufReader::new(stderr);
        for line in reader.lines() {
            let _ = line;
        }
    });

    let progress_handle = if let Some(tx) = progress {
        Some(std::thread::spawn(move || {
            let reader = std::io::BufReader::new(stdout);
            for line in reader.lines() {
                let line = match line {
                    Ok(l) => l,
                    Err(_) => break,
                };
                if let Some(secs) = parse_out_time(&line) {
                    if total_duration > 0.0 {
                        let pct = (secs / total_duration).min(1.0);
                        let _ = tx.send(pct);
                    }
                }
            }
        }))
    } else {
        Some(std::thread::spawn(move || {
            let reader = std::io::BufReader::new(stdout);
            for line in reader.lines() {
                let _ = line;
            }
        }))
    };

    let status = child.wait().map_err(|e| format!("Failed to wait on ffmpeg: {e}"))?;
    let _ = stderr_handle.join();
    if let Some(h) = progress_handle {
        let _ = h.join();
    }

    if !status.success() {
        return Err("Audio extraction failed".to_string());
    }

    Ok(())
}

fn parse_out_time(line: &str) -> Option<f64> {
    let value = line.strip_prefix("out_time=")?;
    let parts: Vec<&str> = value.split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let h: f64 = parts[0].parse().ok()?;
    let m: f64 = parts[1].parse().ok()?;
    let s: f64 = parts[2].parse().ok()?;
    Some(h * 3600.0 + m * 60.0 + s)
}

pub fn validate_local_file(path: &str) -> Result<(), String> {
    let p = std::path::Path::new(path);
    if !p.exists() {
        return Err(format!("File not found: {path}"));
    }
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "mp4" | "mov" | "mkv" | "avi" | "webm" | "m4v" => Ok(()),
        _ => Err(format!("Unsupported file format: .{ext}")),
    }
}
