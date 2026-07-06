use crate::state::clip::WordTimestamp;
use std::process::Command;

const WHISPER_BIN: &str = "whisper";

pub fn check_version() -> Result<String, String> {
    let output = Command::new(WHISPER_BIN)
        .arg("--version")
        .output()
        .map_err(|e| format!("Failed to spawn whisper: {}", e))?;

    if !output.status.success() {
        return Err("whisper exited with non-zero status".to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let version_line = stdout.lines().next().unwrap_or("unknown").to_string();
    Ok(version_line)
}

pub fn transcribe(
    model_path: &str,
    audio_path: &str,
    output_base: &str,
) -> Result<Vec<WordTimestamp>, String> {
    let result = Command::new(WHISPER_BIN)
        .args([
            "-m",
            model_path,
            "-f",
            audio_path,
            "-ojson",
            "--dtw",
            "-sow",
            "-ml",
            "1",
            "-t",
            "4",
            "-l",
            "en",
            "-of",
            output_base,
        ])
        .output()
        .map_err(|e| format!("Failed to spawn whisper: {}", e))?;

    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!("whisper transcription failed: {}", stderr));
    }

    let json_path = format!("{}.json", output_base);
    let json_content = std::fs::read_to_string(&json_path)
        .map_err(|e| format!("Failed to read whisper output: {}", e))?;

    let words = parse_whisper_json(&json_content)?;
    Ok(words)
}

fn parse_whisper_json(json_str: &str) -> Result<Vec<WordTimestamp>, String> {
    let data: serde_json::Value =
        serde_json::from_str(json_str).map_err(|e| format!("Invalid JSON: {}", e))?;

    let mut words = Vec::new();

    if let Some(segments) = data["segments"].as_array() {
        for segment in segments {
            if let Some(seg_words) = segment["words"].as_array() {
                for w in seg_words {
                    let word = w["word"]
                        .as_str()
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    let start = w["start"].as_f64().unwrap_or(0.0);
                    let end = w["end"].as_f64().unwrap_or(0.0);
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
    }

    if words.is_empty() {
        if let Some(segments) = data["segments"].as_array() {
            for segment in segments {
                if let Some(text) = segment["text"].as_str() {
                    let seg_start = segment["start"].as_f64().unwrap_or(0.0);
                    let seg_end = segment["end"].as_f64().unwrap_or(0.0);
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
    }

    Ok(words)
}
