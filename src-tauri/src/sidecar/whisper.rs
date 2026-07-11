use crate::sidecar::bin_dir;
use crate::state::clip::WordTimestamp;
use regex::Regex;
use std::io::BufRead;
use std::process::{Command, Stdio};

pub(crate) fn whisper_path() -> String {
    let names = ["whisper.exe", "whisper-cli.exe"];
    for name in &names {
        let appdata_bin = bin_dir().join(name);
        if appdata_bin.exists() {
            return appdata_bin.to_string_lossy().to_string();
        }
    }
    "whisper".to_string()
}

pub fn check_version() -> Result<String, String> {
    let output = Command::new(whisper_path())
        .arg("--version")
        .output()
        .map_err(|e| format!("Failed to spawn whisper: {}", e))?;

    if !output.status.success() {
        return Err("whisper exited with non-zero status".to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let first_line = stdout.lines().next().unwrap_or("unknown");
    let re = Regex::new(r"\d+\.\d+\.\d+").unwrap();
    let version = re
        .find(first_line)
        .map(|m| m.as_str().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    Ok(version)
}

pub fn transcribe(
    model_path: &str,
    audio_path: &str,
    output_base: &str,
    progress: Option<std::sync::mpsc::Sender<f64>>,
    language: Option<&str>,
) -> Result<String, String> {
    let audio = std::path::Path::new(audio_path);
    if !audio.exists() {
        return Err(format!("Audio file not found: {audio_path}"));
    }
    if audio.metadata().map(|m| m.len()).unwrap_or(0) == 0 {
        return Err(format!("Audio file is empty: {audio_path}"));
    }

    let mut args = vec![
        "-m", model_path,
        "-f", audio_path,
        "-oj", "-pp",
        "-t", "4",
        "-bo", "1",
        "-bs", "5",
    ];
    if let Some(lang) = language {
        args.extend_from_slice(&["-l", lang]);
    }
    args.extend_from_slice(&["-of", output_base]);

    let mut child = Command::new(whisper_path())
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn whisper: {}", e))?;

    let stdout = child.stdout.take().ok_or("No stdout from whisper")?;
    let stderr = child.stderr.take().ok_or("No stderr from whisper")?;

    let stderr_log = std::sync::Arc::new(std::sync::Mutex::new(String::new()));

    let drain_stdout = {
        std::thread::spawn(move || {
            let reader = std::io::BufReader::new(stdout);
            for line in reader.lines() {
                let _ = line;
            }
        })
    };

    let has_progress = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let last_progress_at = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let progress_done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));

    let drain_stderr = if let Some(tx) = progress {
        let log = stderr_log.clone();
        let hp = has_progress.clone();
        let lpt = last_progress_at.clone();
        let pd = progress_done.clone();
        std::thread::spawn(move || {
            let reader = std::io::BufReader::new(stderr);
            for line in reader.lines() {
                let line = match line {
                    Ok(l) => l,
                    Err(_) => break,
                };
                {
                    let mut captured = log.lock().unwrap();
                    captured.push_str(&line);
                    captured.push('\n');
                }
                // whisper.cpp outputs "main: progress =  50%" (varies by version)
                let pct = line.find("progress = ").and_then(|pos| {
                    let after = &line[pos + 11..];
                    after.trim_end_matches('%').trim().split_whitespace().next()?.parse::<f64>().ok()
                });
                if let Some(pct) = pct {
                    if (pct / 100.0) >= 1.0 {
                        pd.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                    hp.store(true, std::sync::atomic::Ordering::Relaxed);
                    lpt.store(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs(), std::sync::atomic::Ordering::Relaxed);
                    let _ = tx.send(pct / 100.0);
                }
            }
        })
    } else {
        let log = stderr_log.clone();
        std::thread::spawn(move || {
            let reader = std::io::BufReader::new(stderr);
            for line in reader.lines() {
                let line = match line {
                    Ok(l) => l,
                    Err(_) => break,
                };
                let mut captured = log.lock().unwrap();
                captured.push_str(&line);
                captured.push('\n');
            }
        })
    };

    let start = std::time::Instant::now();
    const MAX_TOTAL: std::time::Duration = std::time::Duration::from_secs(7200);
    const IDLE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(600);

    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => {
                let _ = drain_stdout.join();
                let _ = drain_stderr.join();
                break s;
            }
            Ok(None) => {
                let elapsed = start.elapsed();
                if elapsed >= MAX_TOTAL {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = drain_stdout.join();
                    let _ = drain_stderr.join();
                    let stderr_text = stderr_log.lock().unwrap().clone();
                    return Err(format!(
                        "whisper timed out after {}s (max total). stderr: {stderr_text}",
                        elapsed.as_secs(),
                    ));
                }
                if !progress_done.load(std::sync::atomic::Ordering::Relaxed) && has_progress.load(std::sync::atomic::Ordering::Relaxed) {
                    let last = last_progress_at.load(std::sync::atomic::Ordering::Relaxed);
                    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
                    if now > last && now - last >= IDLE_TIMEOUT.as_secs() {
                        let _ = child.kill();
                        let _ = child.wait();
                        let _ = drain_stdout.join();
                        let _ = drain_stderr.join();
                        let stderr_text = stderr_log.lock().unwrap().clone();
                        return Err(format!(
                            "whisper timed out (no progress for {}s). stderr: {stderr_text}",
                            now - last,
                        ));
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
            Err(e) => {
                let _ = drain_stdout.join();
                let _ = drain_stderr.join();
                return Err(format!("Failed to wait for whisper: {e}"));
            }
        }
    };

    let stderr_text = stderr_log.lock().unwrap().clone();

    if !status.success() {
        return Err(format!("whisper transcription failed: {stderr_text}"));
    }

    let json_path = format!("{output_base}.json");
    if !std::path::Path::new(&json_path).exists() {
        return Err(format!(
            "whisper exited ok but no output JSON at {json_path}. stderr: {stderr_text}",
        ));
    }

    Ok(json_path)
}

pub fn parse_whisper_json(json_str: &str) -> Result<Vec<WordTimestamp>, String> {
    let data: serde_json::Value =
        serde_json::from_str(json_str).map_err(|e| format!("Invalid JSON: {}", e))?;

    let mut words = Vec::new();

    let empty = vec![];
    let segments = data["segments"].as_array()
        .or_else(|| data["transcription"]["segments"].as_array())
        .or_else(|| data["transcription"].as_array())
        .unwrap_or(&empty);
    for segment in segments {
        if let Some(seg_words) = segment["words"].as_array() {
            for w in seg_words {
                let word = w["word"]
                    .as_str()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let start = w["start"].as_f64()
                    .or_else(|| w["offsets"]["from"].as_f64().map(|ms| ms / 1000.0))
                    .unwrap_or(0.0);
                let end = w["end"].as_f64()
                    .or_else(|| w["offsets"]["to"].as_f64().map(|ms| ms / 1000.0))
                    .unwrap_or(0.0);
                let prob = w["probability"].as_f64().unwrap_or(1.0);

                if !word.is_empty() && start >= 0.0 && end > start {
                    words.push(WordTimestamp {
                        word,
                        start,
                        end,
                        probability: prob,
                    });
                }
            }
        }
    }

    if words.is_empty() {
        for segment in segments {
            if let Some(text) = segment["text"].as_str() {
                let seg_start = segment["offsets"]["from"].as_f64().map(|ms| ms / 1000.0)
                    .or_else(|| segment["start"].as_f64())
                    .unwrap_or(0.0);
                let seg_end = segment["offsets"]["to"].as_f64().map(|ms| ms / 1000.0)
                    .or_else(|| segment["end"].as_f64())
                    .unwrap_or(0.0);
                let dur = (seg_end - seg_start).max(0.1);
                let parts: Vec<&str> = text.split_whitespace().collect();
                if parts.len() > 1 {
                    let word_dur = dur / parts.len() as f64;
                    for (i, w) in parts.iter().enumerate() {
                        let ws = seg_start + i as f64 * word_dur;
                        let we = ws + word_dur;
                        words.push(WordTimestamp {
                            word: w.to_string(),
                            start: ws,
                            end: we,
                            probability: 0.5,
                        });
                    }
                }
            }
        }
    }

    Ok(words)
}
