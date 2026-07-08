use crate::commands::ai::AiConfig;
use crate::state::queue::{JobQueue, JobStatus, JobType};
use chrono::Utc;
use tauri::AppHandle;
use tauri::Emitter;
use tokio::sync::mpsc;

pub enum WorkerCommand {
    ProcessNext,
    Shutdown,
}

pub fn start_worker(app: AppHandle) -> mpsc::Sender<WorkerCommand> {
    let (tx, mut rx) = mpsc::channel::<WorkerCommand>(32);

    tauri::async_runtime::spawn(async move {
        loop {
            tokio::select! {
                Some(cmd) = rx.recv() => {
                    match cmd {
                        WorkerCommand::ProcessNext => {
                            if let Err(e) = process_next_job(&app).await {
                                tracing::error!("Queue worker error: {e}");
                            }
                        }
                        WorkerCommand::Shutdown => break,
                    }
                }
                else => break,
            }
        }
        tracing::info!("Queue worker stopped");
    });

    tx
}

async fn process_next_job(app: &AppHandle) -> Result<(), String> {
    let mut queue = JobQueue::load()?;

    let job_idx = queue.jobs.iter().position(|j| j.status == JobStatus::Pending);
    let job_idx = match job_idx {
        Some(i) => i,
        None => return Ok(()),
    };

    queue.jobs[job_idx].status = JobStatus::Running;
    queue.jobs[job_idx].updated_at = Utc::now().to_rfc3339();
    queue.save()?;

    let project_id = queue.jobs[job_idx].project_id.clone();
    let job_type = queue.jobs[job_idx].job_type.clone();
    let job_id = queue.jobs[job_idx].id.clone();

    let result = run_job(app, &project_id, &job_type).await;

    let mut queue = JobQueue::load()?;
    if let Some(job) = queue.jobs.iter_mut().find(|j| j.id == job_id) {
        job.status = match &result {
            Ok(()) => JobStatus::Completed,
            Err(e) => JobStatus::Failed(e.clone()),
        };
        job.updated_at = Utc::now().to_rfc3339();
    }
    queue.save()?;

    let _ = app.emit("queue-updated", serde_json::json!({ "job_id": job_id }));

    Ok(())
}

async fn run_job(app: &AppHandle, project_id: &str, job_type: &JobType) -> Result<(), String> {
    match job_type {
        JobType::Download => {
            let project = crate::state::project::Project::load(project_id)
                .map_err(|e| format!("Project load failed: {e}"))?;
            let url = project.source_url.clone()
                .ok_or("No source URL set for download job")?;
            let cookies_path = None;

            crate::commands::download::start_download(
                app.clone(),
                project_id.to_string(),
                url,
                cookies_path,
            )
            .await
            .map_err(|e| format!("Download failed: {e}"))
        }
        JobType::Transcribe => {
            crate::commands::transcribe::transcribe_with_whisper(
                app.clone(),
                project_id.to_string(),
                None,
                None,
                None,
            )
            .await
            .map_err(|e| format!("Transcribe failed: {e}"))
        }
        JobType::Analyze => {
            let config = AiConfig {
                provider: "openai".to_string(),
                model: None,
            };
            crate::commands::ai::analyze_highlights(
                app.clone(),
                project_id.to_string(),
                config,
            )
            .await
            .map(|_| ())
            .map_err(|e| format!("Analyze failed: {e}"))
        }
        JobType::RenderClip(index) => {
            let config = crate::commands::render::RenderConfig {
                project_id: project_id.to_string(),
                clip_index: *index,
                mode: "accurate".to_string(),
                caption_enabled: true,
            };
            crate::commands::render::render_clip(app.clone(), config)
                .await
                .map(|_| ())
                .map_err(|e| format!("Render failed: {e}"))
        }
    }
}
