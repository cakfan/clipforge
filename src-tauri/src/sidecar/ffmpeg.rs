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
