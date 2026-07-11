use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum JobType {
    Download,
    Transcribe,
    Analyze,
    RenderClip(usize),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuedJob {
    pub id: String,
    pub project_id: String,
    pub job_type: JobType,
    pub status: JobStatus,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub ai_provider: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobQueue {
    pub jobs: Vec<QueuedJob>,
}

fn queue_path() -> PathBuf {
    let base: PathBuf = std::env::var("CLIPFORGE_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            #[cfg(target_os = "windows")]
            {
                let home = std::env::var("APPDATA")
                    .or_else(|_| std::env::var("USERPROFILE"))
                    .unwrap_or_else(|_| ".".into());
                PathBuf::from(home).join("AppData").join("Roaming")
            }
            #[cfg(not(target_os = "windows"))]
            {
                let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
                PathBuf::from(home).join(".local").join("share")
            }
        });
    base.join("clipforge").join("queue.json")
}

impl JobQueue {
    pub fn load() -> Result<Self, String> {
        let path = queue_path();
        if !path.exists() {
            return Ok(JobQueue { jobs: Vec::new() });
        }
        let content = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read queue: {e}"))?;
        serde_json::from_str(&content).map_err(|e| format!("Failed to parse queue: {e}"))
    }

    pub fn save(&self) -> Result<(), String> {
        let path = queue_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create queue dir: {e}"))?;
        }
        let content = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize queue: {e}"))?;
        std::fs::write(&path, &content)
            .map_err(|e| format!("Failed to write queue: {e}"))?;
        Ok(())
    }

    pub fn add_job(&mut self, job: QueuedJob) {
        self.jobs.push(job);
    }

    pub fn remove_job(&mut self, job_id: &str) {
        self.jobs.retain(|j| j.id != job_id);
    }

    pub fn next_pending(&mut self) -> Option<&mut QueuedJob> {
        self.jobs.iter_mut().find(|j| j.status == JobStatus::Pending)
    }

    pub fn clear_completed(&mut self) {
        self.jobs.retain(|j| matches!(j.status, JobStatus::Pending | JobStatus::Running));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn test_job(id: &str, status: JobStatus) -> QueuedJob {
        let now = Utc::now().to_rfc3339();
        QueuedJob {
            id: id.to_string(),
            project_id: "proj-1".to_string(),
            job_type: JobType::Download,
            status,
            created_at: now.clone(),
            updated_at: now,
            ai_provider: None,
        }
    }

    #[test]
    fn test_empty_queue() {
        let q = JobQueue { jobs: Vec::new() };
        assert!(q.jobs.is_empty());
    }

    #[test]
    fn test_add_job() {
        let mut q = JobQueue { jobs: Vec::new() };
        q.add_job(test_job("1", JobStatus::Pending));
        assert_eq!(q.jobs.len(), 1);
        assert_eq!(q.jobs[0].id, "1");
    }

    #[test]
    fn test_remove_job() {
        let mut q = JobQueue {
            jobs: vec![
                test_job("1", JobStatus::Pending),
                test_job("2", JobStatus::Running),
            ],
        };
        q.remove_job("1");
        assert_eq!(q.jobs.len(), 1);
        assert_eq!(q.jobs[0].id, "2");
    }

    #[test]
    fn test_next_pending() {
        let mut q = JobQueue {
            jobs: vec![
                test_job("1", JobStatus::Completed),
                test_job("2", JobStatus::Pending),
                test_job("3", JobStatus::Running),
            ],
        };
        let next = q.next_pending();
        assert!(next.is_some());
        assert_eq!(next.unwrap().id, "2");
    }

    #[test]
    fn test_clear_completed() {
        let mut q = JobQueue {
            jobs: vec![
                test_job("1", JobStatus::Completed),
                test_job("2", JobStatus::Pending),
                test_job("3", JobStatus::Running),
                test_job("4", JobStatus::Failed("err".into())),
            ],
        };
        q.clear_completed();
        assert_eq!(q.jobs.len(), 2);
        assert_eq!(q.jobs[0].id, "2");
        assert_eq!(q.jobs[1].id, "3");
    }
}
