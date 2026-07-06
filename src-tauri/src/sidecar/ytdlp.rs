use regex::Regex;
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::io::BufRead;

const YT_DLP_BIN: &str = "yt-dlp";

#[derive(Debug, Clone)]
pub struct DownloadProgress {
    pub percent: f64,
    pub speed: String,
    pub eta: String,
}

pub fn check_version() -> Result<String, String> {
    let output = Command::new(YT_DLP_BIN)
        .arg("--version")
        .output()
        .map_err(|e| format!("Failed to spawn yt-dlp: {}", e))?;

    if !output.status.success() {
        return Err("yt-dlp exited with non-zero status".to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(stdout)
}

pub fn validate_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return false;
    }
    trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("www.")
}

pub fn download_video(
    url: &str,
    output_path: &str,
    tx: Sender<DownloadProgress>,
) -> Result<(), String> {
    let mut child = Command::new(YT_DLP_BIN)
        .args([
            "--newline",
            "--progress",
            "-o", output_path,
            url,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn yt-dlp: {}", e))?;

    let stderr = child.stderr.take().ok_or("No stderr")?;
    let progress_re = Regex::new(r"\[download\]\s+(\d+\.?\d*)%")
        .map_err(|e| format!("Regex error: {}", e))?;

    let reader = std::io::BufReader::new(stderr);
    for line in reader.lines() {
        let line = line.map_err(|e| format!("Failed to read stderr: {}", e))?;
        if let Some(caps) = progress_re.captures(&line) {
            if let Some(percent_str) = caps.get(1) {
                if let Ok(percent) = percent_str.as_str().parse::<f64>() {
                    let _ = tx.send(DownloadProgress {
                        percent,
                        speed: String::new(),
                        eta: String::new(),
                    });
                }
            }
        }
    }

    let status = child.wait().map_err(|e| format!("Failed to wait on yt-dlp: {}", e))?;
    if !status.success() {
        return Err("yt-dlp download failed".to_string());
    }

    Ok(())
}

pub fn get_subtitles(url: &str, output_dir: &str) -> Result<Option<String>, String> {
    let output = Command::new(YT_DLP_BIN)
        .args([
            "--write-subs",
            "--sub-langs", "all",
            "--skip-download",
            "--sub-format", "vtt",
            "-o", &format!("{}/subtitle", output_dir),
            url,
        ])
        .output()
        .map_err(|e| format!("Failed to spawn yt-dlp for subtitles: {}", e))?;

    if !output.status.success() {
        return Ok(None);
    }

    let subtitle_path = std::path::Path::new(output_dir).join("subtitle.en.vtt");
    if subtitle_path.exists() {
        return Ok(Some(subtitle_path.to_string_lossy().to_string()));
    }

    let subtitle_path = std::path::Path::new(output_dir).join("subtitle.vtt");
    if subtitle_path.exists() {
        return Ok(Some(subtitle_path.to_string_lossy().to_string()));
    }

    Ok(None)
}

pub fn get_video_info(url: &str) -> Result<serde_json::Value, String> {
    let output = Command::new(YT_DLP_BIN)
        .args([
            "--dump-json",
            "--no-download",
            url,
        ])
        .output()
        .map_err(|e| format!("Failed to get video info: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("yt-dlp info failed: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(&stdout)
        .map_err(|e| format!("Failed to parse video info: {}", e))
}
