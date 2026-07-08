use crate::state::error::AppError;
use crate::state::project::Project;

#[tauri::command]
pub fn create_project(
    name: String,
    source_url: Option<String>,
    source_path: Option<String>,
) -> Result<Project, AppError> {
    let project = Project::new(&name, source_url, source_path);
    project.save().map_err(|e| AppError::internal(e))?;
    tracing::info!("Created project {}: {}", project.id, project.name);
    Ok(project)
}

#[tauri::command]
pub fn get_project(project_id: String) -> Result<Project, AppError> {
    Project::load(&project_id).map_err(AppError::not_found)
}

#[tauri::command]
pub fn list_projects() -> Result<Vec<Project>, AppError> {
    Project::list_all().map_err(|e| AppError::internal(e))
}

#[tauri::command]
pub fn delete_project(project_id: String) -> Result<(), AppError> {
    let project = Project::load(&project_id).map_err(AppError::not_found)?;
    let dir = project.project_dir();
    std::fs::remove_dir_all(&dir)
        .map_err(|e| AppError::internal(format!("Failed to delete project directory: {e}")))?;
    tracing::info!("Deleted project {}", project_id);
    Ok(())
}

#[tauri::command]
pub fn list_incomplete_projects() -> Result<Vec<Project>, AppError> {
    let all = Project::list_all().map_err(|e| AppError::internal(e))?;
    Ok(all.into_iter().filter(|p| p.is_incomplete()).collect())
}

#[tauri::command]
pub fn resume_project(project_id: String) -> Result<Project, AppError> {
    let project = Project::load(&project_id).map_err(AppError::not_found)?;
    let checkpoint = project.checkpoint_step();
    tracing::info!("Resuming project {} from checkpoint: {:?}", project_id, checkpoint);
    Ok(project)
}
