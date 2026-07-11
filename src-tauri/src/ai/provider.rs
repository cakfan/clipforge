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

const MAX_TRANSCRIPT_CHARS: usize = 15_000;

fn format_segment(s: &TranscriptSegment) -> String {
    let start_min = (s.start / 60.0) as u64;
    let start_sec = (s.start % 60.0) as u64;
    let end_min = (s.end / 60.0) as u64;
    let end_sec = (s.end % 60.0) as u64;
    format!(
        "[{:02}:{:02}-{:02}:{:02}] {}",
        start_min, start_sec, end_min, end_sec, s.text
    )
}

fn truncate_transcript(segments: &[TranscriptSegment]) -> String {
    let mut result = String::with_capacity(MAX_TRANSCRIPT_CHARS + 200);
    let mut char_count = 0;
    for s in segments {
        let line = format_segment(s);
        if char_count + line.len() > MAX_TRANSCRIPT_CHARS && char_count > 0 {
            result.push_str("\n...[truncated]");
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
        r#"Find top {1} viral moments ({2:.0}-{3:.0}s each) from transcript below. Skip first 60s. Score 0-10 by engagement. One-sentence reason. Respond in {4}.

{0}

Return ONLY this JSON array:
[{{"start":<s>,"end":<e>,"score":<0-10>,"reason":"..."}}]"#,
        transcript_text,
        request.num_suggestions,
        request.min_clip_duration,
        request.max_clip_duration,
        lang,
    )
}
