use crate::commands::install;
use crate::emit_progress;
use crate::sidecar;
use crate::state::clip::{FaceRegion, RenderMode, WordTimestamp};
use crate::state::error::AppError;
use crate::state::project::{Project, ProjectStatus};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::AppHandle;

#[derive(Debug, Serialize, Deserialize)]
pub struct RenderConfig {
    pub project_id: String,
    pub clip_index: usize,
    pub mode: String,
    pub caption_enabled: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DetectConfig {
    pub project_id: String,
    pub clip_index: usize,
}

#[tauri::command]
pub async fn render_clip(
    app: AppHandle,
    config: RenderConfig,
) -> Result<String, AppError> {
    install::ensure_sidecar(&app, "ffmpeg").await?;

    let mut project = Project::load(&config.project_id).map_err(AppError::not_found)?;

    if project.status == ProjectStatus::Rendered {
        if let Some(path) = project.clips.get(config.clip_index).and_then(|c| c.rendered_path.clone()) {
            if std::path::Path::new(&path).exists() {
                return Ok(path);
            }
        }
    }

    let clip = project
        .clips
        .get(config.clip_index)
        .ok_or_else(|| AppError::validation("Clip index out of bounds"))?
        .clone();

    let checkpoint = format!("rendering/clip_{}", config.clip_index);
    let last_step = project.checkpoint_step();
    let past = |step: &str| -> bool {
        let target = format!("{}/{}", checkpoint, step);
        last_step.as_deref().map_or(false, |s| {
            s.starts_with(&checkpoint) && s >= target.as_str()
        })
    };

    let project_dir = project.project_dir();
    let rendered_dir = project_dir.join("rendered");
    std::fs::create_dir_all(&rendered_dir)
        .map_err(|e| AppError::sidecar(format!("Failed to create rendered dir: {e}")))?;

    let video_path = project
        .source_path
        .clone()
        .unwrap_or_else(|| project.video_path().to_string_lossy().to_string());

    let temp_crop = rendered_dir.join(format!("clip_{}_crop.mp4", config.clip_index));
    let final_output = rendered_dir.join(format!("clip_{}.mp4", config.clip_index));

    if !past("start") {
        project.save_checkpoint(ProjectStatus::InProgress(format!("{}/start", checkpoint)))
            .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;
    }

    emit_progress(&app, "render", 0.0, "Analyzing video...");

    let face_regions = if !past("detect") && clip.mode == RenderMode::Accurate {
        emit_progress(&app, "render", 0.1, "Detecting faces...");
        match detect_faces_in_clip(&video_path, clip.start, clip.end).await {
            Ok(regions) => {
                project.save_checkpoint(ProjectStatus::InProgress(format!("{}/detect", checkpoint)))
                    .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;
                regions
            }
            Err(e) => {
                emit_progress(&app, "render", 0.1, &format!("Face detection unavailable ({}), using center crop", e));
                tracing::warn!("Face detection failed for clip {}: {}", config.clip_index, e);
                Vec::new()
            }
        }
    } else {
        Vec::new()
    };

    let (crop_x, crop_y, crop_w, crop_h) = if face_regions.is_empty() {
        center_crop_region(&video_path)?
    } else {
        compute_face_crop(&face_regions, &video_path)
    };

    if !past("crop") {
        project.save_checkpoint(ProjectStatus::InProgress(format!("{}/crop", checkpoint)))
            .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;

        sidecar::reframe::crop_to_vertical(
            &video_path,
            &temp_crop.to_string_lossy(),
            clip.start,
            clip.end,
            crop_x,
            crop_y,
            crop_w,
            crop_h,
        )
        .await
        .map_err(|e| AppError::sidecar(format!("Cropping failed: {e}")))?;
    }

    if clip.caption_enabled && (!past("caption") || !final_output.exists()) {
        let audio_path = rendered_dir.join(format!("clip_{}.wav", config.clip_index));

        if !past("transcribe") || !audio_path.exists() {
            project.save_checkpoint(ProjectStatus::InProgress(format!("{}/transcribe", checkpoint)))
                .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;

            emit_progress(&app, "render", 0.5, "Transcribing clip audio...");

            sidecar::reframe::extract_audio_segment(
                &temp_crop.to_string_lossy(),
                &audio_path.to_string_lossy(),
                0.0,
                clip.end - clip.start,
            )
            .await
            .map_err(|e| AppError::sidecar(format!("Audio extraction failed: {e}")))?;

            let words = transcribe_for_caption(&app, &audio_path, &rendered_dir, config.clip_index)?;

            if words.is_empty() {
                std::fs::rename(&temp_crop, &final_output)
                    .map_err(|e| AppError::internal(format!("Failed to move crop output: {e}")))?;
            } else {
                project.save_checkpoint(ProjectStatus::InProgress(format!("{}/caption", checkpoint)))
                    .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;

                emit_progress(&app, "render", 0.7, "Generating captions...");

                let ass_path = rendered_dir.join(format!("clip_{}.ass", config.clip_index));
                let clip_duration = clip.end - clip.start;

                sidecar::caption::generate_ass(
                    &words,
                    &clip.caption_style,
                    &ass_path.to_string_lossy(),
                    clip_duration,
                )
                .map_err(|e| AppError::sidecar(format!("Caption generation failed: {e}")))?;

                emit_progress(&app, "render", 0.8, "Burning captions...");

                sidecar::caption::burn_captions(
                    &temp_crop.to_string_lossy(),
                    &ass_path.to_string_lossy(),
                    &final_output.to_string_lossy(),
                )
                .await
                .map_err(|e| AppError::sidecar(format!("Caption burn failed: {e}")))?;

                let _ = std::fs::remove_file(&audio_path);
                let _ = std::fs::remove_file(&ass_path);
            }
        } else {
            let words = transcribe_for_caption(&app, &audio_path, &rendered_dir, config.clip_index)
                .unwrap_or_default();

            if !words.is_empty() && !past("caption") {
                project.save_checkpoint(ProjectStatus::InProgress(format!("{}/caption", checkpoint)))
                    .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;

                emit_progress(&app, "render", 0.7, "Generating captions...");

                let ass_path = rendered_dir.join(format!("clip_{}.ass", config.clip_index));
                let clip_duration = clip.end - clip.start;

                sidecar::caption::generate_ass(
                    &words,
                    &clip.caption_style,
                    &ass_path.to_string_lossy(),
                    clip_duration,
                )
                .map_err(|e| AppError::sidecar(format!("Caption generation failed: {e}")))?;

                emit_progress(&app, "render", 0.8, "Burning captions...");

                sidecar::caption::burn_captions(
                    &temp_crop.to_string_lossy(),
                    &ass_path.to_string_lossy(),
                    &final_output.to_string_lossy(),
                )
                .await
                .map_err(|e| AppError::sidecar(format!("Caption burn failed: {e}")))?;

                let _ = std::fs::remove_file(&ass_path);
            }
        }
    } else if !clip.caption_enabled && !final_output.exists() {
        std::fs::rename(&temp_crop, &final_output)
            .map_err(|e| AppError::internal(format!("Failed to move crop output: {e}")))?;
    }

    project.clips[config.clip_index].rendered_path =
        Some(final_output.to_string_lossy().to_string());
    project.save_checkpoint(ProjectStatus::Rendered)
        .map_err(|e| AppError::internal(format!("Failed to save final checkpoint: {e}")))?;

    emit_progress(&app, "render", 1.0, "Render complete");

    tracing::info!("Rendered clip {} for project {}", config.clip_index, config.project_id);

    Ok(final_output.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn detect_faces(
    app: AppHandle,
    config: DetectConfig,
) -> Result<Vec<FaceRegion>, AppError> {
    install::ensure_sidecar(&app, "ffmpeg").await?;

    let project = Project::load(&config.project_id).map_err(AppError::not_found)?;
    let clip = project
        .clips
        .get(config.clip_index)
        .ok_or_else(|| AppError::validation("Clip index out of bounds"))?;

    let video_path = project
        .source_path
        .clone()
        .unwrap_or_else(|| project.video_path().to_string_lossy().to_string());

    emit_progress(&app, "detect", 0.0, "Detecting faces...");
    let regions = detect_faces_in_clip(&video_path, clip.start, clip.end).await?;
    emit_progress(&app, "detect", 1.0, "Detection complete");

    Ok(regions)
}

async fn detect_faces_in_clip(
    video_path: &str,
    start: f64,
    end: f64,
) -> Result<Vec<FaceRegion>, AppError> {
    let temp_dir = std::env::temp_dir().join("clipforge_faces");
    std::fs::create_dir_all(&temp_dir)
        .map_err(|e| AppError::sidecar(format!("Failed to create temp dir: {e}")))?;

    let frame_pattern = temp_dir.join("frame_%03d.jpg").to_string_lossy().to_string();

    sidecar::reframe::extract_frames(video_path, &frame_pattern, 1.0, start, end)
        .await
        .map_err(|e| AppError::sidecar(format!("Frame extraction failed: {e}")))?;

    let mut all_regions = Vec::new();
    let mut frame_idx = 1;

    loop {
        let frame_path = temp_dir.join(format!("frame_{:03}.jpg", frame_idx));
        if !frame_path.exists() {
            break;
        }

        match sidecar::detect::detect_faces_in_frame(&frame_path.to_string_lossy()) {
            Ok(regions) => all_regions.extend(regions),
            Err(_) => {}
        }

        let _ = std::fs::remove_file(&frame_path);
        frame_idx += 1;
    }

    if all_regions.is_empty() {
        return Ok(Vec::new());
    }

    all_regions.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap_or(std::cmp::Ordering::Equal));

    let top: Vec<FaceRegion> = all_regions.into_iter().take(3).collect();
    Ok(top)
}

fn center_crop_region(video_path: &str) -> Result<(u32, u32, u32, u32), AppError> {
    let info = sidecar::ffmpeg::get_media_info(video_path)
        .map_err(|e| AppError::sidecar(format!("Failed to get media info: {e}")))?;
    let target_ratio = 9.0 / 16.0;

    if info.width == 0 || info.height == 0 {
        return Err(AppError::validation("Could not determine video dimensions"));
    }

    if info.height as f64 * target_ratio <= info.width as f64 {
        let crop_w = (info.height as f64 * target_ratio) as u32;
        let crop_h = info.height;
        let x = (info.width - crop_w) / 2;
        Ok((x, 0, crop_w, crop_h))
    } else {
        let crop_h = (info.width as f64 / target_ratio) as u32;
        let crop_w = info.width;
        let y = (info.height - crop_h) / 2;
        Ok((0, y, crop_w, crop_h))
    }
}

fn compute_face_crop(
    regions: &[FaceRegion],
    video_path: &str,
) -> (u32, u32, u32, u32) {
    let info = match sidecar::ffmpeg::get_media_info(video_path) {
        Ok(i) => i,
        Err(_) => return (0, 0, 0, 0),
    };

    let target_ratio = 9.0 / 16.0;

    if regions.is_empty() {
        let crop_w = (info.height as f64 * target_ratio) as u32;
        let x = (info.width - crop_w) / 2;
        return (x, 0, crop_w, info.height);
    }

    let avg_x: f64 = regions.iter().map(|r| r.x_center).sum::<f64>() / regions.len() as f64;
    let crop_h = info.height;
    let crop_w = (crop_h as f64 * target_ratio) as u32;

    let desired_center_x = avg_x * info.width as f64;
    let mut x = (desired_center_x - crop_w as f64 / 2.0) as i32;
    x = x.max(0).min((info.width - crop_w) as i32);

    (x as u32, 0, crop_w, crop_h)
}

fn transcribe_for_caption(
    app: &AppHandle,
    audio_path: &PathBuf,
    rendered_dir: &PathBuf,
    clip_index: usize,
) -> Result<Vec<WordTimestamp>, AppError> {
    let models_dir = PathBuf::from(
        std::env::var("CLIPFORGE_DATA_DIR")
            .unwrap_or_else(|_| {
                dirs_data_dir().to_string_lossy().to_string()
            }),
    ).join("models");
    let model_path = models_dir.join("ggml-base-q5_1.bin");

    let output_base = rendered_dir
        .join(format!("clip_{}_transcript", clip_index))
        .to_string_lossy()
        .to_string();

    if model_path.exists() {
        emit_progress(app, "render", 0.5, "Transcribing with whisper.cpp...");
        let json_path = sidecar::whisper::transcribe(
            &model_path.to_string_lossy(),
            &audio_path.to_string_lossy(),
            &output_base,
            None,
            None,
        )
        .map_err(|e| AppError::sidecar(format!("whisper.cpp transcription failed: {e}")))?;
        let json_content = std::fs::read_to_string(&json_path)
            .map_err(|e| AppError::internal(format!("Failed to read whisper output: {e}")))?;
        sidecar::whisper::parse_whisper_json(&json_content)
            .map_err(|e| AppError::internal(format!("Failed to parse whisper output: {e}")))
    } else {
        emit_progress(app, "render", 0.5, "whisper.cpp model not found, using whisper API fallback...");
        Err(AppError::sidecar("whisper.cpp model not available"))
    }
}

fn dirs_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var("APPDATA").unwrap_or_else(|_| {
            let home = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string());
            PathBuf::from(home).join("AppData").join("Roaming").to_string_lossy().to_string()
        });
        PathBuf::from(base)
    }
    #[cfg(not(target_os = "windows"))]
    {
        PathBuf::from(
            std::env::var("HOME").unwrap_or_else(|_| ".".to_string()),
        )
        .join(".local")
        .join("share")
    }
}
