use crate::sidecar::ffmpeg::ffmpeg_path;
use crate::sidecar::gpu;
use crate::sidecar::spawn;
use std::time::Duration;

const FFMPEG_TIMEOUT: Duration = Duration::from_secs(600);

pub async fn crop_to_vertical(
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
    let gpu_info = gpu::detect_gpu();
    let encoder_args = gpu::video_encoder_args(&gpu_info);

    let mut args: Vec<String> = vec![
        "-ss".into(),
        start.to_string(),
        "-to".into(),
        end.to_string(),
        "-i".into(),
        input.into(),
        "-vf".into(),
        format!(
            "crop={}:{}:{}:{},scale={}:{}",
            crop_w, crop_h, crop_x, crop_y, target_w, target_h
        ),
        "-pix_fmt".into(),
        "yuv420p".into(),
        "-movflags".into(),
        "+faststart".into(),
    ];

    args.extend(encoder_args);
    args.extend(["-c:a".into(), "aac".into(), "-y".into(), output.into()]);

    let args_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();

    let result = spawn::run_with_timeout(&ffmpeg_path(), &args_refs, FFMPEG_TIMEOUT).await?;

    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!("FFmpeg crop failed: {stderr}"));
    }

    Ok(())
}

pub async fn extract_audio_segment(
    input: &str,
    output: &str,
    start: f64,
    end: f64,
) -> Result<(), String> {
    let args = [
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
    ];

    let result = spawn::run_with_timeout(&ffmpeg_path(), &args, Duration::from_secs(300)).await?;

    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!("FFmpeg audio extraction failed: {stderr}"));
    }

    Ok(())
}

pub async fn extract_frames(
    input: &str,
    output_pattern: &str,
    start: f64,
    end: f64,
) -> Result<(), String> {
    let args = [
        "-ss",
        &start.to_string(),
        "-to",
        &end.to_string(),
        "-i",
        input,
        "-vf",
        "fps=0.5",
        "-qscale:v",
        "2",
        "-y",
        output_pattern,
    ];

    let result = spawn::run_with_timeout(&ffmpeg_path(), &args, Duration::from_secs(120)).await?;

    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!("FFmpeg frame extraction failed: {stderr}"));
    }

    Ok(())
}
