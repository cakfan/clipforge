use std::process::Command;
use std::sync::Mutex;

static GPU_CACHE: Mutex<Option<GpuInfo>> = Mutex::new(None);

#[derive(Debug, Clone, serde::Serialize)]
pub struct GpuInfo {
    pub available: bool,
    pub encoder: String,
    pub label: String,
}

pub fn detect_gpu() -> GpuInfo {
    if let Some(cached) = GPU_CACHE.lock().unwrap().as_ref() {
        return cached.clone();
    }

    let result = probe_hw_encoder();
    *GPU_CACHE.lock().unwrap() = Some(result.clone());
    result
}

fn probe_hw_encoder() -> GpuInfo {
    let candidates: Vec<(&str, &str, &str)> = vec![
        #[cfg(target_os = "windows")]
        ("h264_nvenc", "h264_nvenc", "NVIDIA NVENC"),
        #[cfg(target_os = "windows")]
        ("h264_qsv", "h264_qsv", "Intel QSV"),
        #[cfg(target_os = "windows")]
        ("h264_amf", "h264_amf", "AMD AMF"),
        #[cfg(target_os = "macos")]
        ("h264_videotoolbox", "h264_videotoolbox", "Apple VideoToolbox"),
        #[cfg(target_os = "linux")]
        ("h264_vaapi", "h264_vaapi", "VAAPI"),
        #[cfg(target_os = "linux")]
        ("h264_nvenc", "h264_nvenc", "NVIDIA NVENC"),
    ];

    let output = match Command::new("ffmpeg")
        .args(["-hide_banner", "-encoders"])
        .output()
    {
        Ok(o) => o,
        Err(_) => {
            return GpuInfo {
                available: false,
                encoder: "libx264".to_string(),
                label: "CPU (libx264)".to_string(),
            };
        }
    };

    let stdout = String::from_utf8_lossy(&output.stdout);

    for (name, encoder, label) in &candidates {
        if stdout.contains(name) {
            return GpuInfo {
                available: true,
                encoder: encoder.to_string(),
                label: label.to_string(),
            };
        }
    }

    GpuInfo {
        available: false,
        encoder: "libx264".to_string(),
        label: "CPU (libx264)".to_string(),
    }
}

pub fn video_encoder_args(gpu: &GpuInfo) -> Vec<String> {
    if !gpu.available {
        return vec!["-c:v".into(), "libx264".into()];
    }

    match gpu.encoder.as_str() {
        "h264_nvenc" => vec![
            "-c:v".into(),
            "h264_nvenc".into(),
            "-preset".into(),
            "p7".into(),
            "-rc".into(),
            "vbr".into(),
            "-cq".into(),
            "23".into(),
        ],
        "h264_qsv" => vec![
            "-c:v".into(),
            "h264_qsv".into(),
            "-preset".into(),
            "medium".into(),
            "-global_quality".into(),
            "23".into(),
        ],
        "h264_amf" => vec![
            "-c:v".into(),
            "h264_amf".into(),
            "-quality".into(),
            "balanced".into(),
            "-rc".into(),
            "vbr_peak".into(),
            "-qp_i".into(),
            "23".into(),
        ],
        "h264_videotoolbox" => vec![
            "-c:v".into(),
            "h264_videotoolbox".into(),
            "-quality".into(),
            "90".into(),
        ],
        "h264_vaapi" => vec![
            "-c:v".into(),
            "h264_vaapi".into(),
            "-global_quality".into(),
            "23".into(),
        ],
        _ => vec!["-c:v".into(), "libx264".into()],
    }
}

pub fn video_encoder_name(gpu: &GpuInfo) -> &str {
    if gpu.available { &gpu.encoder } else { "libx264" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fallback_encoder_args() {
        let gpu = GpuInfo {
            available: false,
            encoder: "libx264".to_string(),
            label: "CPU".to_string(),
        };
        let args = video_encoder_args(&gpu);
        assert_eq!(args, vec!["-c:v", "libx264"]);
    }

    #[test]
    fn test_nvenc_encoder_name() {
        let gpu = GpuInfo {
            available: true,
            encoder: "h264_nvenc".to_string(),
            label: "NVIDIA NVENC".to_string(),
        };
        assert_eq!(video_encoder_name(&gpu), "h264_nvenc");
    }

    #[test]
    fn test_videotoolbox_args() {
        let gpu = GpuInfo {
            available: true,
            encoder: "h264_videotoolbox".to_string(),
            label: "Apple VideoToolbox".to_string(),
        };
        let args = video_encoder_args(&gpu);
        assert!(args.contains(&"h264_videotoolbox".to_string()));
    }

    #[test]
    fn test_detect_gpu_always_returns() {
        let gpu = detect_gpu();
        assert!(!gpu.encoder.is_empty());
        assert!(!gpu.label.is_empty());
    }
}
