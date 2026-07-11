use crate::state::error::AppError;
use crate::state::queue::{JobQueue, JobStatus, JobType, QueuedJob};
use chrono::Utc;
use tauri::Manager;
use uuid::Uuid;

#[tauri::command]
pub fn get_queue() -> Result<Vec<QueuedJob>, AppError> {
    let queue = JobQueue::load().map_err(|e| AppError::internal(e))?;
    Ok(queue.jobs)
}

#[tauri::command]
pub fn add_job(
    app_handle: tauri::AppHandle,
    project_id: String,
    job_type: String,
    clip_index: Option<usize>,
    ai_provider: Option<String>,
) -> Result<QueuedJob, AppError> {
    let mut queue = JobQueue::load().map_err(|e| AppError::internal(e))?;

    let jt = match job_type.as_str() {
        "download" => JobType::Download,
        "transcribe" => JobType::Transcribe,
        "analyze" => JobType::Analyze,
        "render" => JobType::RenderClip(clip_index.unwrap_or(0)),
        _ => return Err(AppError::validation(format!("Unknown job type: {job_type}"))),
    };

    let now = Utc::now().to_rfc3339();
    let job = QueuedJob {
        id: Uuid::new_v4().to_string(),
        project_id,
        job_type: jt,
        status: JobStatus::Pending,
        created_at: now.clone(),
        updated_at: now,
        ai_provider,
    };

    queue.add_job(job.clone());
    queue.save().map_err(|e| AppError::internal(e))?;

    tracing::info!("Added job {} ({:?}) to queue", job.id, job.job_type);

    // Notify worker to process next job
    let sender = app_handle.state::<crate::commands::queue_worker::WorkerSender>();
    let _ = sender.0.try_send(crate::commands::queue_worker::WorkerCommand::ProcessNext);

    Ok(job)
}

#[tauri::command]
pub fn remove_job(job_id: String) -> Result<(), AppError> {
    let mut queue = JobQueue::load().map_err(|e| AppError::internal(e))?;
    queue.remove_job(&job_id);
    queue.save().map_err(|e| AppError::internal(e))?;
    tracing::info!("Removed job {job_id} from queue");
    Ok(())
}

#[tauri::command]
pub fn clear_completed_jobs() -> Result<(), AppError> {
    let mut queue = JobQueue::load().map_err(|e| AppError::internal(e))?;
    queue.clear_completed();
    queue.save().map_err(|e| AppError::internal(e))?;
    Ok(())
}

#[tauri::command]
pub fn retry_failed_job(job_id: String) -> Result<(), AppError> {
    let mut queue = JobQueue::load().map_err(|e| AppError::internal(e))?;
    if let Some(job) = queue.jobs.iter_mut().find(|j| j.id == job_id) {
        job.status = JobStatus::Pending;
        job.updated_at = Utc::now().to_rfc3339();
    }
    queue.save().map_err(|e| AppError::internal(e))?;
    Ok(())
}
