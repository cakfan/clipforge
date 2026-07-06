use crate::state::clip::{CaptionStyle, WordTimestamp};
use std::path::Path;
use std::process::Command;

const FFMPEG_BIN: &str = "ffmpeg";

fn escape_ass_text(text: &str) -> String {
    text.replace('{', "\\{")
        .replace('}', "\\}")
        .replace('\n', "\\N")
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

    let pos_y = match style.position.as_str() {
        "top" => "10",
        "auto" => "400",
        _ => "700",
    };

    let header = format!(
        "\
[Script Info]
ScriptType: v4.00+
PlayResX: 1080
PlayResY: 1920
ScaledBorderAndShadow: yes

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Default,{font},{size},&H00{fc},&H00{kc},&H00{oc},&H00000000,0,0,0,0,100,100,0,0,1,{outline},0,2,50,50,{pos_y},1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text",
        font = style.font_family,
        size = style.font_size,
        fc = style.font_color.trim_start_matches('#'),
        kc = style.highlight_color.trim_start_matches('#'),
        oc = style.outline_color.trim_start_matches('#'),
        outline = style.outline_width,
        pos_y = pos_y,
    );

    let format_time = |secs: f64| -> String {
        let h = (secs / 3600.0) as u64;
        let m = ((secs % 3600.0) / 60.0) as u64;
        let s = (secs % 60.0) as u64;
        let cs = ((secs - secs.floor()) * 100.0) as u64;
        format!("{:01}:{:02}:{:02}.{:02}", h, m, s, cs)
    };

    let mut events = String::new();
    let mut line_start = words[0].start;
    let mut line_words: Vec<&WordTimestamp> = Vec::new();
    let mut line_duration = 0.0;

    for word in words {
        let word_duration = word.end - word.start;
        if line_duration + word_duration > 4.0 || word.start - line_start > 5.0 {
            if !line_words.is_empty() {
                let line_end = line_words.last().unwrap().end;
                let line_text = build_karaoke_line(&line_words);
                events.push_str(&format!(
                    "Comment: 0,{},{},Default,,0,0,0,,{}\n",
                    format_time(line_start),
                    format_time(line_end),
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

    if !line_words.is_empty() {
        let line_end = line_words.last().unwrap().end;
        let line_text = build_karaoke_line(&line_words);
        events.push_str(&format!(
            "Comment: 0,{},{},Default,,0,0,0,,{}\n",
            format_time(line_start),
            format_time(line_end),
            line_text
        ));
    }

    let content = format!("{}\n{}", header, events);
    std::fs::write(output_path, &content)
        .map_err(|e| format!("Failed to write ASS file: {}", e))?;

    Ok(())
}

fn build_karaoke_line(words: &[&WordTimestamp]) -> String {
    let mut karaoke = String::new();

    for w in words.iter() {
        let word_dur_cs = ((w.end - w.start).max(0.01) * 100.0) as u64;
        let word_text = escape_ass_text(&w.word);
        karaoke.push_str(&format!("{{\\k{}}}{} ", word_dur_cs, word_text));
    }

    karaoke.trim_end().to_string()
}

pub fn burn_captions(
    input: &str,
    ass_path: &str,
    output: &str,
) -> Result<(), String> {
    let ass_dir = Path::new(ass_path)
        .parent()
        .unwrap_or(Path::new("."))
        .to_string_lossy()
        .to_string();

    let result = Command::new(FFMPEG_BIN)
        .args([
            "-i",
            input,
            "-vf",
            &format!("subtitles='{}':fontsdir='{}'", ass_path, ass_dir),
            "-c:a",
            "copy",
            "-y",
            output,
        ])
        .output()
        .map_err(|e| format!("Failed to spawn ffmpeg for caption burn: {}", e))?;

    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!("FFmpeg caption burn failed: {}", stderr));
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
