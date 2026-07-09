use crate::commands::install;
use crate::emit_progress;
use crate::sidecar;
use crate::state::clip::{FaceRegion, RenderMode, WordTimestamp};
use crate::state::error::AppError;
use crate::state::project::{Project, ProjectStatus, TranscriptSegment};
use serde::{Deserialize, Serialize};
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
    emit_progress(&app, "render", 0.0, "Preparing sidecar...");
    install::ensure_sidecar(&app, "ffmpeg").await?;

    emit_progress(&app, "render", 0.02, "Loading project...");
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

    emit_progress(&app, "render", 0.06, "Analyzing clip...");

    let effective_mode: RenderMode = if config.mode.eq_ignore_ascii_case("accurate") {
        RenderMode::Accurate
    } else {
        RenderMode::Fast
    };

    let face_regions = if !past("detect") && effective_mode == RenderMode::Accurate {
        emit_progress(&app, "render", 0.15, "Detecting faces...");
        match detect_faces_in_clip(&video_path, clip.start, clip.end).await {
            Ok(regions) => {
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

    emit_progress(&app, "render", 0.12, "Computing crop region...");
    let (crop_x, crop_y, crop_w, crop_h) = if face_regions.is_empty() {
        center_crop_region(&video_path)?
    } else {
        compute_face_crop(&face_regions, &video_path)
    };

    let temp_crop_valid = || -> bool {
        temp_crop.exists() && temp_crop.metadata().map(|m| m.len() > 1024).unwrap_or(false)
    };

    if !past("crop") || !temp_crop_valid() {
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

        project.save_checkpoint(ProjectStatus::InProgress(format!("{}/crop", checkpoint)))
            .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;
    }

    let caption_checkpoint = format!("{}/caption_v2", checkpoint);

    if config.caption_enabled && (!past(&caption_checkpoint) || !final_output.exists()) {

        if !past("transcribe") || !final_output.exists() {
            emit_progress(&app, "render", 0.5, "Generating word timestamps from transcript...");

            let words = match &project.transcript {
                Some(t) => {
                    let w = clip_segment_words(&t.segments, clip.start, clip.end);
                    emit_progress(&app, "render", 0.5, &format!("Generated {} word{} from transcript", w.len(), if w.len() == 1 { "" } else { "s" }));
                    w
                }
                None => {
                    emit_progress(&app, "render", 0.5, "No transcript available, rendering without captions");
                    Vec::new()
                }
            };

            if words.is_empty() {
                emit_progress(&app, "render", 0.6, "No words for clip, rendering without captions");
                std::fs::rename(&temp_crop, &final_output)
                    .map_err(|e| AppError::internal(format!("Failed to move crop output: {e}")))?;
            } else {
                emit_progress(&app, "render", 0.7, "Generating captions...");

                let ass_path = rendered_dir.join(format!("clip_{}.ass", config.clip_index));
                let clip_duration = clip.end - clip.start;

                sidecar::caption::generate_ass(
                    &words,
                    &project.caption_style,
                    &ass_path.to_string_lossy(),
                    clip_duration,
                )
                .map_err(|e| AppError::sidecar(format!("Caption generation failed: {e}")))?;

                if let Ok(ass_content) = std::fs::read_to_string(&ass_path) {
                    let dialogue_count = ass_content.matches("Dialogue:").count();
                    if let Some(preview) = ass_content.lines().find(|l| l.starts_with("Dialogue:")) {
                        let preview_trimmed = if preview.len() > 80 { &preview[..80] } else { preview };
                        emit_progress(&app, "render", 0.75, &format!("ASS generated ({} events): {}", dialogue_count, preview_trimmed));
                    } else {
                        emit_progress(&app, "render", 0.75, &format!("ASS generated with {} Dialogue events (no events found!)", dialogue_count));
                    }
                }

                emit_progress(&app, "render", 0.8, "Burning captions to video...");

                sidecar::caption::burn_captions(
                    &temp_crop.to_string_lossy(),
                    &ass_path.to_string_lossy(),
                    &final_output.to_string_lossy(),
                )
                .await
                .map_err(|e| AppError::sidecar(format!("Caption burn failed: {e}")))?;

                emit_progress(&app, "render", 0.85, "Captions burned successfully");

                let _ = std::fs::remove_file(&ass_path);

                project.save_checkpoint(ProjectStatus::InProgress(caption_checkpoint.clone()))
                    .map_err(|e| AppError::internal(format!("Failed to save caption checkpoint: {e}")))?;
            }

            project.save_checkpoint(ProjectStatus::InProgress(format!("{}/transcribe", checkpoint)))
                .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;
        } else {
            let words = match &project.transcript {
                Some(t) => clip_segment_words(&t.segments, clip.start, clip.end),
                None => Vec::new(),
            };

            if !words.is_empty() && !past(&caption_checkpoint) {
                emit_progress(&app, "render", 0.7, "Generating captions...");

                let ass_path = rendered_dir.join(format!("clip_{}.ass", config.clip_index));
                let clip_duration = clip.end - clip.start;

                sidecar::caption::generate_ass(
                    &words,
                    &project.caption_style,
                    &ass_path.to_string_lossy(),
                    clip_duration,
                )
                .map_err(|e| AppError::sidecar(format!("Caption generation failed: {e}")))?;

                emit_progress(&app, "render", 0.8, "Burning captions to video...");

                sidecar::caption::burn_captions(
                    &temp_crop.to_string_lossy(),
                    &ass_path.to_string_lossy(),
                    &final_output.to_string_lossy(),
                )
                .await
                .map_err(|e| AppError::sidecar(format!("Caption burn failed: {e}")))?;

                emit_progress(&app, "render", 0.85, "Captions burned successfully");

                let _ = std::fs::remove_file(&ass_path);

                project.save_checkpoint(ProjectStatus::InProgress(caption_checkpoint.clone()))
                    .map_err(|e| AppError::internal(format!("Failed to save checkpoint: {e}")))?;
            }
        }
    } else if !config.caption_enabled && !final_output.exists() {
        emit_progress(&app, "render", 0.5, "Captions disabled, rendering without captions");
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

    sidecar::reframe::extract_frames(video_path, &frame_pattern, start, end)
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

fn clip_segment_words(
    segments: &[TranscriptSegment],
    clip_start: f64,
    clip_end: f64,
) -> Vec<WordTimestamp> {
    let mut words = Vec::new();

    for seg in segments {
        if seg.end <= clip_start || seg.start >= clip_end {
            continue;
        }

        let seg_start = seg.start.max(clip_start);
        let seg_end = seg.end.min(clip_end);
        let seg_duration = seg_end - seg_start;
        let word_texts: Vec<&str> = seg.text.split_whitespace().collect();
        if word_texts.is_empty() {
            continue;
        }

        let word_duration = seg_duration / word_texts.len() as f64;
        let mut t = seg_start - clip_start;

        for wt in word_texts {
            let clean = wt.trim_matches(|c: char| c.is_ascii_punctuation() && c != '\'');
            if !clean.is_empty() {
                words.push(WordTimestamp {
                    word: clean.to_string(),
                    start: t,
                    end: t + word_duration,
                    probability: 0.5,
                });
            }
            t += word_duration;
        }
    }

    words
}
