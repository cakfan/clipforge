use crate::state::clip::ClipConfig;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub source_url: Option<String>,
    pub source_path: Option<String>,
    pub status: ProjectStatus,
    pub transcript: Option<Transcript>,
    pub highlights: Option<Vec<Highlight>>,
    pub clips: Vec<ClipConfig>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub project_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ProjectStatus {
    Pending,
    Downloading,
    Downloaded,
    Transcribing,
    Transcribed,
    Analyzing,
    Analyzed,
    Rendering,
    Rendered,
    Ready,
    Error(String),
}

impl std::fmt::Display for ProjectStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectStatus::Pending => write!(f, "pending"),
            ProjectStatus::Downloading => write!(f, "downloading"),
            ProjectStatus::Downloaded => write!(f, "downloaded"),
            ProjectStatus::Transcribing => write!(f, "transcribing"),
            ProjectStatus::Transcribed => write!(f, "transcribed"),
            ProjectStatus::Analyzing => write!(f, "analyzing"),
            ProjectStatus::Analyzed => write!(f, "analyzed"),
            ProjectStatus::Rendering => write!(f, "rendering"),
            ProjectStatus::Rendered => write!(f, "rendered"),
            ProjectStatus::Ready => write!(f, "ready"),
            ProjectStatus::Error(e) => write!(f, "error: {}", e),
        }
    }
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

fn data_dir() -> PathBuf {
    let base = dirs_data_dir();
    base.join("clipforge").join("projects")
}

fn dirs_data_dir() -> PathBuf {
    std::env::var("CLIPFORGE_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let base = dirs_next_data_dir();
            base
        })
}

#[cfg(target_os = "windows")]
fn dirs_next_data_dir() -> PathBuf {
    std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string());
            PathBuf::from(home).join("AppData").join("Roaming")
        })
}

#[cfg(not(target_os = "windows"))]
fn dirs_next_data_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".local").join("share")
}

impl Project {
    pub fn new(name: &str, source_url: Option<String>, source_path: Option<String>) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        let id = uuid::Uuid::new_v4().to_string();
        Self {
            id: id.clone(),
            name: name.to_string(),
            source_url,
            source_path,
            status: ProjectStatus::Pending,
            transcript: None,
            highlights: None,
            clips: Vec::new(),
            created_at: now.clone(),
            updated_at: now,
            project_dir: data_dir().join(&id).to_string_lossy().to_string(),
        }
    }

    pub fn project_dir(&self) -> PathBuf {
        data_dir().join(&self.id)
    }

    pub fn project_file(&self) -> PathBuf {
        self.project_dir().join("project.json")
    }

    pub fn video_path(&self) -> PathBuf {
        self.project_dir().join("source.mp4")
    }

    pub fn subtitle_path(&self) -> PathBuf {
        self.project_dir().join("subtitle.vtt")
    }

    pub fn rendered_dir(&self) -> PathBuf {
        self.project_dir().join("rendered")
    }

    pub fn save(&self) -> Result<(), String> {
        let dir = self.project_dir();
        std::fs::create_dir_all(&dir).map_err(|e| format!("Failed to create project dir: {}", e))?;
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize project: {}", e))?;
        std::fs::write(self.project_file(), json)
            .map_err(|e| format!("Failed to write project file: {}", e))?;
        Ok(())
    }

    pub fn load(project_id: &str) -> Result<Self, String> {
        let path = data_dir().join(project_id).join("project.json");
        let json = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read project {}: {}", project_id, e))?;
        let mut project: Self = serde_json::from_str(&json)
            .map_err(|e| format!("Failed to parse project {}: {}", project_id, e))?;
        project.project_dir = data_dir().join(project_id).to_string_lossy().to_string();
        Ok(project)
    }

    pub fn list_all() -> Result<Vec<Self>, String> {
        let dir = data_dir();
        if !dir.exists() {
            return Ok(vec![]);
        }
        let mut projects = Vec::new();
        for entry in std::fs::read_dir(&dir).map_err(|e| format!("Failed to read data dir: {}", e))? {
            let entry = entry.map_err(|e| format!("Failed to read entry: {}", e))?;
            let project_file = entry.path().join("project.json");
            if project_file.exists() {
                let json = std::fs::read_to_string(&project_file)
                    .map_err(|e| format!("Failed to read {}: {}", project_file.display(), e))?;
                if let Ok(mut project) = serde_json::from_str::<Self>(&json) {
                    project.project_dir = data_dir().join(&project.id).to_string_lossy().to_string();
                    projects.push(project);
                }
            }
        }
        Ok(projects)
    }

    pub fn update_status(&mut self, status: ProjectStatus) {
        self.status = status;
        self.updated_at = chrono::Utc::now().to_rfc3339();
    }
}
