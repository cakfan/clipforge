use serde::{Deserialize, Serialize};

fn detect_language(text: &str) -> &'static str {
    let lower = text.to_lowercase();
    let id_words = ["yang", "dan", "dengan", "untuk", "dari", "ini", "itu", "ada", "tidak", "akan", "dapat", "sudah", "juga", "saya", "kita", "kami", "mereka", "ke", "bisa", "karena", "atau", "dia", "oleh", "pada", "telah", "lebih", "saat", "akan", "banyak", "seperti", "setelah", "antara", "bahwa"];
    let id_count = id_words.iter().filter(|w| lower.contains(*w)).count();
    if id_count >= 3 {
        return "Indonesian"
    }
    "English"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptSegment {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transcript {
    pub segments: Vec<TranscriptSegment>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Highlight {
    pub start: f64,
    pub end: f64,
    pub score: f64,
    pub reason: String,
}

pub fn parse_highlight_json(raw: &str) -> Result<Vec<Highlight>, String> {
    let trimmed = raw.trim();

    if let Ok(h) = serde_json::from_str::<Vec<Highlight>>(trimmed) {
        return Ok(h);
    }

    for prefix in &["```json", "```JSON", "```"] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            let rest = rest.trim();
            if let Some(end) = rest.strip_suffix("```") {
                let stripped = end.trim();
                if let Ok(h) = serde_json::from_str::<Vec<Highlight>>(stripped) {
                    return Ok(h);
                }
            } else if let Ok(h) = serde_json::from_str::<Vec<Highlight>>(rest) {
                return Ok(h);
            }
        }
    }

    if let Some(start) = trimmed.find('[') {
        if let Some(end) = trimmed.rfind(']') {
            if end > start {
                let candidate = &trimmed[start..=end];
                if let Ok(h) = serde_json::from_str::<Vec<Highlight>>(candidate) {
                    return Ok(h);
                }
            }
        }
    }

    Err(format!(
        "Failed to parse highlights from AI response. Raw: {}",
        raw.chars().take(200).collect::<String>()
    ))
}

#[derive(Debug, Clone)]
pub struct HighlightRequest {
    pub transcript: Transcript,
    pub min_clip_duration: f64,
    pub max_clip_duration: f64,
    pub num_suggestions: u32,
}

impl Default for HighlightRequest {
    fn default() -> Self {
        Self {
            transcript: Transcript {
                segments: vec![],
                source: String::new(),
            },
            min_clip_duration: 30.0,
            max_clip_duration: 90.0,
            num_suggestions: 8,
        }
    }
}

#[async_trait::async_trait]
pub trait AiProvider: Send + Sync {
    async fn analyze_highlights(&self, request: HighlightRequest) -> Result<Vec<Highlight>, String>;
    fn name(&self) -> &'static str;
}

const MAX_TRANSCRIPT_CHARS: usize = 50_000;

fn format_segment(s: &TranscriptSegment) -> String {
    let start_min = (s.start / 60.0) as u64;
    let start_sec = (s.start % 60.0) as u64;
    let end_min = (s.end / 60.0) as u64;
    let end_sec = (s.end % 60.0) as u64;
    format!(
        "[{:02}:{:02} - {:02}:{:02}] {}",
        start_min, start_sec, end_min, end_sec, s.text
    )
}

fn truncate_transcript(segments: &[TranscriptSegment]) -> String {
    let mut result = String::with_capacity(MAX_TRANSCRIPT_CHARS + 200);
    let mut char_count = 0;
    for s in segments {
        let line = format_segment(s);
        if char_count + line.len() > MAX_TRANSCRIPT_CHARS && char_count > 0 {
            result.push_str("\n(Transcript truncated — showing first portion)");
            break;
        }
        if char_count > 0 {
            result.push('\n');
        }
        result.push_str(&line);
        char_count += line.len();
    }
    result
}

pub fn build_highlight_prompt(request: &HighlightRequest) -> String {
    let transcript_text = truncate_transcript(&request.transcript.segments);

    let all_text: String = request.transcript.segments.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ");
    let lang = detect_language(&all_text);

    format!(
        r#"You are an expert video editor analyzing a transcript to find the most engaging moments for short-form vertical video clips (TikTok/Reels/Shorts).

Transcript:
{0}

The transcript language is {4}.

Rules:
- Find the top {1} most interesting, engaging, or important moments.
- Each clip must be between {2:.0} and {3:.0} seconds long.
- Avoid the intro/opening of the video — skip the first 60 seconds.
- Prioritize moments with: strong opinions, storytelling, humor, surprising facts, emotional peaks, or actionable advice.
- Score each clip from 0.0 to 10.0 based on how viral/engaging it would be.
- Provide a brief reason why this moment would make a good clip.
- CRITICAL: Your entire response including reasons MUST be in {4}. Do NOT output in English if the transcript is in another language.

Respond with ONLY a JSON array (no markdown, no explanation):
[
  {{
    "start": <start_time_in_seconds>,
    "end": <end_time_in_seconds>,
    "score": <0.0-10.0>,
    "reason": "<brief reason>"
  }}
]"#,
        transcript_text,
        request.num_suggestions,
        request.min_clip_duration,
        request.max_clip_duration,
        lang,
    )
}
