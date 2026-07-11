use crate::sidecar::bin_dir;
use crate::sidecar::ffmpeg::ffmpeg_path;
use regex::Regex;
use std::io::BufRead;
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;

fn ytdlp_path() -> String {
    let appdata_bin = bin_dir().join("yt-dlp.exe");
    if appdata_bin.exists() {
        return appdata_bin.to_string_lossy().to_string();
    }
    "yt-dlp".to_string()
}

#[derive(Debug, Clone)]
pub struct DownloadProgress {
    pub percent: f64,
    pub speed: String,
    pub eta: String,
}

pub fn check_version() -> Result<String, String> {
    let output = Command::new(ytdlp_path())
        .arg("--version")
        .output()
        .map_err(|e| format!("Failed to spawn yt-dlp: {}", e))?;

    if !output.status.success() {
        return Err("yt-dlp exited with non-zero status".to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let re = Regex::new(r"\d+\.\d+\.\d+").unwrap();
    let version = re
        .find(&stdout)
        .map(|m| m.as_str().to_string())
        .unwrap_or_else(|| stdout.clone());
    Ok(version)
}

pub fn validate_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return false;
    }
    trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("www.")
        || trimmed.starts_with("youtube.com")
        || trimmed.starts_with("youtu.be")
}

/// Read yt-dlp output from a reader, parse progress lines, and send via channel.
fn parse_progress<R: BufRead>(reader: R, tx: &Sender<DownloadProgress>) {
    let progress_re = Regex::new(r"\[download\]\s+(\d+\.?\d*)%").expect("valid regex");
    let done_re = Regex::new(r"\[download\]\s+(.+)").expect("valid regex");

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };

        // [download]   5.2% of 45.50MiB at 2.34MiB/s ETA 00:19
        if let Some(caps) = progress_re.captures(&line) {
            if let Some(m) = caps.get(1) {
                if let Ok(pct) = m.as_str().parse::<f64>() {
                    let _ = tx.send(DownloadProgress {
                        percent: pct,
                        speed: String::new(),
                        eta: String::new(),
                    });
                }
            }
            continue;
        }

        // Check for completion / merge markers (NO percent value sent — just status)
        if let Some(caps) = done_re.captures(&line) {
            let rest = caps.get(1).map_or("", |m| m.as_str());
            if rest.starts_with("Destination:") {
                tracing::debug!("yt-dlp starting download: {line}");
                continue;
            }
            if rest.contains("has already been downloaded") {
                let _ = tx.send(DownloadProgress {
                    percent: 100.0,
                    speed: String::new(),
                    eta: String::new(),
                });
                continue;
            }
        }

        // Merger / ffmpeg post-processing
        if line.starts_with("[Merger]") || line.starts_with("[ffmpeg]") {
            let _ = tx.send(DownloadProgress {
                percent: 99.0,
                speed: String::new(),
                eta: String::new(),
            });
            continue;
        }

        // Silently skip resolver/info lines — frontend already shows "Resolving..."
        tracing::debug!("yt-dlp: {line}");
    }
}

pub fn download_video(
    url: &str,
    output_path: &str,
    tx: Sender<DownloadProgress>,
    cookies_path: Option<&str>,
) -> Result<(), String> {
    let mut args: Vec<String> = vec![
        "--newline".into(),
        "--progress".into(),
        // Limit to 720p — we crop to 720x1280 anyway
        // Prefer H.264/AAC for fast remux & HW decode in downstream pipeline
        "-f".into(),
        "bestvideo[height<=720][vcodec*=avc1]+bestaudio/best[height<=720]".into(),
        "--merge-output-format".into(),
        "mp4".into(),
        "--concurrent-fragments".into(),
        "5".into(),
        // Timeout if network hangs (yt-dlp will exit with error instead of hanging forever)
        "--socket-timeout".into(),
        "30".into(),
        "--retries".into(),
        "3".into(),
        "--fragment-retries".into(),
        "3".into(),
    ];

    if let Some(cookies) = cookies_path {
        args.push("--cookies".into());
        args.push(cookies.into());
    }

    args.push("-o".into());
    args.push(output_path.into());
    args.push(url.into());

    let mut child = Command::new(ytdlp_path())
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn yt-dlp: {}", e))?;

    // Read both stdout and stderr for progress lines (yt-dlp may use either)
    let stderr = child.stderr.take().ok_or("No stderr")?;
    let stdout = child.stdout.take().ok_or("No stdout")?;

    let stderr_reader = std::io::BufReader::new(stderr);
    let stdout_reader = std::io::BufReader::new(stdout);

    // Spawn two reader threads (one per pipe) to prevent deadlock
    let tx_stderr = tx.clone();
    let tx_stdout = tx;
    let stderr_handle = std::thread::spawn(move || {
        parse_progress(stderr_reader, &tx_stderr);
    });
    let stdout_handle = std::thread::spawn(move || {
        parse_progress(stdout_reader, &tx_stdout);
    });

    let status = child.wait().map_err(|e| format!("Failed to wait on yt-dlp: {}", e))?;
    let _ = stderr_handle.join();
    let _ = stdout_handle.join();

    if !status.success() {
        return Err("yt-dlp download failed".to_string());
    }

    // Remux with faststart so downstream ffmpeg calls (get_media_info, extract_audio)
    // don't need to scan the entire file to find the MOOV atom.
    let tmp_path = format!("{output_path}.faststart.tmp");
    let ffmpeg = ffmpeg_path();
    let faststart_status = Command::new(&ffmpeg)
        .args([
            "-i", output_path,
            "-movflags", "+faststart",
            "-c", "copy",
            "-y", &tmp_path,
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    match faststart_status {
        Ok(s) if s.success() => {
            let _ = std::fs::rename(&tmp_path, output_path);
            tracing::info!("Fast-start remux complete for {output_path}");
        }
        _ => {
            let _ = std::fs::remove_file(&tmp_path);
            tracing::warn!("Fast-start remux failed (non-fatal): {output_path}");
        }
    }

    Ok(())
}

pub fn download_audio(
    url: &str,
    output_path: &str,
    tx: Sender<DownloadProgress>,
    cookies_path: Option<&str>,
) -> Result<(), String> {
    let mut args: Vec<String> = vec![
        "--newline".into(),
        "--progress".into(),
        "-f".into(),
        "bestaudio".into(),
        "-x".into(),
        "--audio-format".into(),
        "wav".into(),
        "--postprocessor-args".into(),
        "ffmpeg:-ar 16000 -ac 1".into(),
        "--socket-timeout".into(),
        "30".into(),
        "--retries".into(),
        "3".into(),
    ];

    if let Some(cookies) = cookies_path {
        args.push("--cookies".into());
        args.push(cookies.into());
    }

    args.push("-o".into());
    args.push(output_path.into());
    args.push(url.into());

    let mut child = Command::new(ytdlp_path())
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn yt-dlp for audio: {}", e))?;

    let stderr = child.stderr.take().ok_or("No stderr")?;
    let stdout = child.stdout.take().ok_or("No stdout")?;

    let stderr_reader = std::io::BufReader::new(stderr);
    let stdout_reader = std::io::BufReader::new(stdout);

    let tx_stderr = tx.clone();
    let tx_stdout = tx;
    let stderr_handle = std::thread::spawn(move || {
        parse_progress(stderr_reader, &tx_stderr);
    });
    let stdout_handle = std::thread::spawn(move || {
        parse_progress(stdout_reader, &tx_stdout);
    });

    let status = child.wait().map_err(|e| format!("Failed to wait on yt-dlp audio: {}", e))?;
    let _ = stderr_handle.join();
    let _ = stdout_handle.join();

    if !status.success() {
        return Err("yt-dlp audio download failed".to_string());
    }

    tracing::info!("Audio download complete: {output_path}");

    Ok(())
}

pub fn get_subtitles(url: &str, output_dir: &str) -> Result<Option<String>, String> {
    let output = Command::new(ytdlp_path())
        .args([
            "--write-subs",
            "--write-auto-subs",
            "--sub-langs", "en",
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

    let dir = std::path::Path::new(output_dir);
    if let Ok(entries) = std::fs::read_dir(dir) {
        let mut found: Option<String> = None;
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.starts_with("subtitle.") && name.ends_with(".vtt") {
                    tracing::info!("Found captions: {name}");
                    if name.contains(".en.") || found.is_none() {
                        found = Some(path.to_string_lossy().to_string());
                        if name.contains(".en.") {
                            break;
                        }
                    }
                }
            }
        }
        if let Some(path) = found {
            return Ok(Some(path));
        }
    }

    Ok(None)
}

pub fn get_video_info(url: &str) -> Result<serde_json::Value, String> {
    let output = Command::new(ytdlp_path())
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
