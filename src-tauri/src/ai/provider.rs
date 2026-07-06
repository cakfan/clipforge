use serde::{Deserialize, Serialize};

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
            min_clip_duration: 15.0,
            max_clip_duration: 90.0,
            num_suggestions: 5,
        }
    }
}

#[async_trait::async_trait]
pub trait AiProvider: Send + Sync {
    async fn analyze_highlights(&self, request: HighlightRequest) -> Result<Vec<Highlight>, String>;
    fn name(&self) -> &'static str;
}

pub fn build_highlight_prompt(request: &HighlightRequest) -> String {
    let transcript_text: String = request
        .transcript
        .segments
        .iter()
        .map(|s| {
            let start_min = (s.start / 60.0) as u64;
            let start_sec = (s.start % 60.0) as u64;
            let end_min = (s.end / 60.0) as u64;
            let end_sec = (s.end % 60.0) as u64;
            format!(
                "[{:02}:{:02} - {:02}:{:02}] {}",
                start_min, start_sec, end_min, end_sec, s.text
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"You are an expert video editor analyzing a transcript to find the most engaging moments for short-form vertical video clips (TikTok/Reels/Shorts).

Transcript:
{}

Rules:
- Find the top {} most interesting, engaging, or important moments.
- Each clip must be between {:.0} and {:.0} seconds long.
- Prioritize moments with: strong opinions, storytelling, humor, surprising facts, emotional peaks, or actionable advice.
- Score each clip from 0.0 to 10.0 based on how viral/engaging it would be.
- Provide a brief reason why this moment would make a good clip.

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
    )
}
