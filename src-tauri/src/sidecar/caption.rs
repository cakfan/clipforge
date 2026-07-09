use crate::sidecar::ffmpeg::ffmpeg_path;
use crate::sidecar::gpu;
use crate::sidecar::spawn;
use crate::state::clip::{CaptionStyle, WordTimestamp};
use std::path::Path;
use std::time::Duration;

const CAPTION_TIMEOUT: Duration = Duration::from_secs(300);

fn escape_ass_text(text: &str) -> String {
    text.replace('{', "\\{")
        .replace('}', "\\}")
        .replace('\n', "\\N")
}

fn rgb_to_ass_color(hex: &str) -> String {
    let hex = hex.trim_start_matches('#');
    if hex.len() == 6 {
        let r = &hex[0..2];
        let g = &hex[2..4];
        let b = &hex[4..6];
        format!("{b}{g}{r}")
    } else {
        hex.to_string()
    }
}

fn animation_tag(style: &CaptionStyle) -> String {
    match style.animation.as_str() {
        "fade" => "{\\fad(150,150)}".to_string(),
        "slide" => {
            let y = match style.position.as_str() {
                "top" => "100",
                "auto" => "1100",
                _ => "1750",
            };
            format!("{{\\move(540,1920,540,{y},0,300)}}")
        }
        _ => String::new(),
    }
}

pub fn generate_ass(
    words: &[WordTimestamp],
    style: &CaptionStyle,
    output_path: &str,
    _video_duration: f64,
) -> Result<(), String> {
    if words.is_empty() {
        return Err("No words to generate caption".to_string());
    }

    let (alignment, margin_v) = match style.position.as_str() {
        "top" => ("8", "50"),
        "auto" => ("2", "400"),
        _ => ("2", "50"),
    };

    let anim_tag = animation_tag(style);

    let header = format!(
        "\
[Script Info]
ScriptType: v4.00+
PlayResX: 1080
PlayResY: 1920
ScaledBorderAndShadow: yes

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Default,{font},{size},&H00{fc},&H00{kc},&H00{oc},&H00000000,1,0,0,0,100,100,0,0,1,{outline},0,{align},50,50,{margin_v},1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text",
        font = style.font_family,
        size = style.font_size,
        fc = rgb_to_ass_color(&style.font_color),
        kc = rgb_to_ass_color(&style.highlight_color),
        oc = rgb_to_ass_color(&style.outline_color),
        outline = style.outline_width,
        align = alignment,
        margin_v = margin_v,
    );

    let format_time = |secs: f64| -> String {
        let h = (secs / 3600.0) as u64;
        let m = ((secs % 3600.0) / 60.0) as u64;
        let s = (secs % 60.0) as u64;
        let cs = ((secs - secs.floor()) * 100.0) as u64;
        format!("{h:01}:{m:02}:{s:02}.{cs:02}")
    };

    let mut events = String::new();
    let mut line_start = words[0].start;
    let mut line_words: Vec<&WordTimestamp> = Vec::new();
    let mut line_duration = 0.0;

    for word in words {
        let word_duration = word.end - word.start;
        if line_duration + word_duration > 4.0 || word.start - line_start > 5.0 {
            if let Some(last) = line_words.last() {
                let line_end = last.end;
                let line_text = build_karaoke_line(&line_words);
                events.push_str(&format!(
                    "Dialogue: 0,{},{},Default,,0,0,0,,{}{}\n",
                    format_time(line_start),
                    format_time(line_end),
                    anim_tag,
                    line_text
                ));
            }
            line_start = word.start;
            line_words.clear();
            line_duration = 0.0;
        }
        line_words.push(word);
        line_duration += word_duration;
    }

    if let Some(last) = line_words.last() {
        let line_end = last.end;
        let line_text = build_karaoke_line(&line_words);
                events.push_str(&format!(
                    "Dialogue: 0,{},{},Default,,0,0,0,,{}{}\n",
            format_time(line_start),
            format_time(line_end),
            anim_tag,
            line_text
        ));
    }

    let content = format!("{header}\n{events}");
    std::fs::write(output_path, &content)
        .map_err(|e| format!("Failed to write ASS file: {e}"))?;

    Ok(())
}

fn build_karaoke_line(words: &[&WordTimestamp]) -> String {
    let mut karaoke = String::new();

    for w in words.iter() {
        let word_dur_cs = ((w.end - w.start).max(0.01) * 100.0) as u64;
        let word_text = escape_ass_text(&w.word);
        karaoke.push_str(&format!("{{\\k{word_dur_cs}}}{word_text} "));
    }

    karaoke.trim_end().to_string()
}

pub async fn burn_captions(
    input: &str,
    ass_path: &str,
    output: &str,
) -> Result<(), String> {
    let ass_dir = Path::new(ass_path)
        .parent()
        .unwrap_or(Path::new("."))
        .to_path_buf();

    let ass_filename = Path::new(ass_path)
        .file_name()
        .unwrap_or(std::ffi::OsStr::new("input.ass"))
        .to_string_lossy()
        .to_string();

    let input_filename = Path::new(input)
        .file_name()
        .unwrap_or(std::ffi::OsStr::new("input.mp4"))
        .to_string_lossy()
        .to_string();

    let output_filename = Path::new(output)
        .file_name()
        .unwrap_or(std::ffi::OsStr::new("output.mp4"))
        .to_string_lossy()
        .to_string();

    let gpu_info = gpu::detect_gpu();
    let encoder_args = gpu::video_encoder_args(&gpu_info);

    let mut args: Vec<String> = vec![
        "-i".into(),
        input_filename,
        "-vf".into(),
        format!("subtitles={ass_filename}:fontsdir=."),
        "-pix_fmt".into(),
        "yuv420p".into(),
        "-movflags".into(),
        "+faststart".into(),
    ];

    args.extend(encoder_args);
    args.extend(["-c:a".into(), "copy".into(), "-y".into(), output_filename]);

    let args_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();

    let result = spawn::run_with_timeout_in(&ffmpeg_path(), &args_refs, CAPTION_TIMEOUT, &ass_dir).await?;

    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!("FFmpeg caption burn failed: {stderr}"));
    }

    Ok(())
}

pub fn get_fonts_dir() -> String {
    let exe_dir = std::env::current_exe()
        .unwrap_or_default()
        .parent()
        .unwrap_or(std::path::Path::new("."))
        .to_path_buf();
    let candidates = [
        exe_dir.join("fonts"),
        exe_dir
            .parent()
            .unwrap_or(std::path::Path::new("."))
            .join("fonts"),
    ];
    for c in &candidates {
        if c.exists() {
            return c.to_string_lossy().to_string();
        }
    }
    candidates[0].to_string_lossy().to_string()
}
