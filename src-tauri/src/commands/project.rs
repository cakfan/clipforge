use crate::state::project::Project;

#[tauri::command]
pub fn create_project(
    name: String,
    source_url: Option<String>,
    source_path: Option<String>,
) -> Result<Project, String> {
    let project = Project::new(&name, source_url, source_path);
    project.save()?;
    Ok(project)
}

#[tauri::command]
pub fn get_project(project_id: String) -> Result<Project, String> {
    Project::load(&project_id)
}

#[tauri::command]
pub fn list_projects() -> Result<Vec<Project>, String> {
    Project::list_all()
}

#[tauri::command]
pub fn delete_project(project_id: String) -> Result<(), String> {
    let project = Project::load(&project_id)?;
    let dir = project.project_dir();
    std::fs::remove_dir_all(&dir)
        .map_err(|e| format!("Failed to delete project directory: {}", e))
}
