use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RenderMode {
    Fast,
    Accurate,
}

impl std::fmt::Display for RenderMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RenderMode::Fast => write!(f, "fast"),
            RenderMode::Accurate => write!(f, "accurate"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptionStyle {
    pub font_family: String,
    pub font_size: u32,
    pub font_color: String,
    pub highlight_color: String,
    pub outline_color: String,
    pub outline_width: u32,
    pub position: String,
}

impl Default for CaptionStyle {
    fn default() -> Self {
        Self {
            font_family: "Inter".to_string(),
            font_size: 48,
            font_color: "#FFFFFF".to_string(),
            highlight_color: "#00E5FF".to_string(),
            outline_color: "#000000".to_string(),
            outline_width: 3,
            position: "bottom".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipConfig {
    pub start: f64,
    pub end: f64,
    pub mode: RenderMode,
    pub caption_enabled: bool,
    pub caption_style: CaptionStyle,
    pub rendered_path: Option<String>,
}

impl ClipConfig {
    pub fn new(start: f64, end: f64) -> Self {
        Self {
            start,
            end,
            mode: RenderMode::Fast,
            caption_enabled: true,
            caption_style: CaptionStyle::default(),
            rendered_path: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordTimestamp {
    pub word: String,
    pub start: f64,
    pub end: f64,
    pub probability: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaceRegion {
    pub x_center: f64,
    pub y_center: f64,
    pub width: f64,
    pub height: f64,
    pub confidence: f64,
}
