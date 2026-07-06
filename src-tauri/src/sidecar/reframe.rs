use std::process::Command;

const FFMPEG_BIN: &str = "ffmpeg";

pub fn crop_to_vertical(
    input: &str,
    output: &str,
    start: f64,
    end: f64,
    crop_x: u32,
    crop_y: u32,
    crop_w: u32,
    crop_h: u32,
) -> Result<(), String> {
    if crop_h == 0 || crop_w == 0 {
        return Err("Invalid crop dimensions".to_string());
    }

    let target_w = 1080u32;
    let target_h = 1920u32;

    let output = Command::new(FFMPEG_BIN)
        .args([
            "-ss",
            &start.to_string(),
            "-to",
            &end.to_string(),
            "-i",
            input,
            "-vf",
            &format!(
                "crop={}:{}:{}:{},scale={}:{}",
                crop_w, crop_h, crop_x, crop_y, target_w, target_h
            ),
            "-c:a",
            "aac",
            "-y",
            output,
        ])
        .output()
        .map_err(|e| format!("Failed to spawn ffmpeg for crop: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("FFmpeg crop failed: {}", stderr));
    }

    Ok(())
}

pub fn extract_audio_segment(
    input: &str,
    output: &str,
    start: f64,
    end: f64,
) -> Result<(), String> {
    let result = Command::new(FFMPEG_BIN)
        .args([
            "-ss",
            &start.to_string(),
            "-to",
            &end.to_string(),
            "-i",
            input,
            "-vn",
            "-acodec",
            "pcm_s16le",
            "-ar",
            "16000",
            "-ac",
            "1",
            "-y",
            output,
        ])
        .output()
        .map_err(|e| format!("Failed to spawn ffmpeg for audio extract: {}", e))?;

    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!("FFmpeg audio extract failed: {}", stderr));
    }

    Ok(())
}

pub fn extract_frames(
    input: &str,
    output_pattern: &str,
    fps: f64,
    start: f64,
    end: f64,
) -> Result<(), String> {
    let result = Command::new(FFMPEG_BIN)
        .args([
            "-ss",
            &start.to_string(),
            "-to",
            &end.to_string(),
            "-i",
            input,
            "-vf",
            &format!("fps={}", fps),
            "-qscale:v",
            "2",
            "-y",
            output_pattern,
        ])
        .output()
        .map_err(|e| format!("Failed to spawn ffmpeg for frame extraction: {}", e))?;

    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!("FFmpeg frame extraction failed: {}", stderr));
    }

    Ok(())
}
