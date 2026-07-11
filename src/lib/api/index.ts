import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import type {
  AppInfo,
  SidecarVersions,
  Project,
  AiConfig,
  Highlight,
  TranscriptSegment,
  MediaInfo,
  RenderConfig,
  DetectConfig,
  FaceRegion,
  QueuedJob,
  GpuInfo,
  ModelInfo,
  CaptionStyle,
} from "../../types";

export function getVideoUrl(filePath: string | null | undefined): string {
  if (!filePath) return "";
  return convertFileSrc(filePath);
}

export async function getAppInfo(): Promise<AppInfo> {
  return await invoke<AppInfo>("get_app_info");
}

export async function getGpuInfo(): Promise<GpuInfo> {
  return await invoke<GpuInfo>("get_gpu_info");
}

export async function getSidecarVersions(): Promise<SidecarVersions> {
  return await invoke<SidecarVersions>("get_sidecar_versions");
}

export async function refreshSidecarVersions(): Promise<SidecarVersions> {
  return await invoke<SidecarVersions>("refresh_sidecar_versions");
}

export async function createProject(
  name: string,
  sourceUrl?: string,
  sourcePath?: string
): Promise<Project> {
  return await invoke<Project>("create_project", {
    name,
    sourceUrl: sourceUrl || null,
    sourcePath: sourcePath || null,
  });
}

export async function getProject(projectId: string): Promise<Project> {
  return await invoke<Project>("get_project", { projectId });
}

export async function listProjects(): Promise<Project[]> {
  return await invoke<Project[]>("list_projects");
}

export async function deleteProject(projectId: string): Promise<void> {
  return await invoke<void>("delete_project", { projectId });
}

export async function startDownload(
  projectId: string,
  url: string,
  cookiesPath?: string
): Promise<void> {
  return await invoke<void>("start_download", {
    projectId,
    url,
    cookiesPath: cookiesPath || null,
  });
}

export async function addLocalFile(
  projectId: string,
  filePath: string
): Promise<MediaInfo> {
  return await invoke<MediaInfo>("add_local_file", { projectId, filePath });
}

export async function validateDownloadUrl(url: string): Promise<boolean> {
  return await invoke<boolean>("validate_download_url", { url });
}

export async function getVideoInfo(
  url: string
): Promise<Record<string, unknown>> {
  return await invoke<Record<string, unknown>>("get_video_info", { url });
}

export async function transcribeWithWhisper(
  projectId: string,
  language?: string,
  model?: string,
  skipVtt?: boolean
): Promise<void> {
  return await invoke<void>("transcribe_with_whisper", {
    projectId,
    language: language || null,
    model: model || null,
    skipVtt: skipVtt || false,
  });
}

export async function setTranscript(
  projectId: string,
  segments: TranscriptSegment[],
  source: string
): Promise<void> {
  return await invoke<void>("set_transcript", { projectId, segments, source });
}

export async function analyzeHighlights(
  projectId: string,
  config: AiConfig
): Promise<Highlight[]> {
  return await invoke<Highlight[]>("analyze_highlights", { projectId, config });
}

export async function listModels(provider: string): Promise<Array<{ id: string; is_free: boolean }>> {
  return await invoke<Array<{ id: string; is_free: boolean }>>("list_models", { provider });
}

export async function renderClip(config: RenderConfig): Promise<string> {
  return await invoke<string>("render_clip", { config });
}

export async function detectFaces(config: DetectConfig): Promise<FaceRegion[]> {
  return await invoke<FaceRegion[]>("detect_faces", { config });
}

export async function setProjectCaptionStyle(
  projectId: string,
  style: CaptionStyle
): Promise<void> {
  return await invoke<void>("set_project_caption_style", {
    projectId,
    style,
  });
}

export async function deleteClipRender(
  projectId: string,
  clipIndex: number
): Promise<void> {
  return await invoke<void>("delete_clip_render", {
    projectId,
    clipIndex,
  });
}

// --- Credentials (secure API key storage via OS keychain) ---

export async function saveApiKey(provider: string, key: string): Promise<void> {
  return await invoke<void>("save_api_key", { provider, key });
}

export async function getApiKey(provider: string): Promise<string | null> {
  return await invoke<string | null>("get_api_key", { provider });
}

export async function hasApiKey(provider: string): Promise<boolean> {
  return await invoke<boolean>("has_api_key", { provider });
}

export async function checkAllApiKeys(): Promise<Record<string, boolean>> {
  return await invoke<Record<string, boolean>>("check_all_api_keys");
}

export async function deleteApiKey(provider: string): Promise<void> {
  return await invoke<void>("delete_api_key", { provider });
}

// --- Checkpoint & Resume ---

export async function listIncompleteProjects(): Promise<Project[]> {
  return await invoke<Project[]>("list_incomplete_projects");
}

export async function resumeProject(projectId: string): Promise<Project> {
  return await invoke<Project>("resume_project", { projectId });
}

// --- Queue ---

export async function getQueue(): Promise<QueuedJob[]> {
  return await invoke<QueuedJob[]>("get_queue");
}

export async function addJob(
  projectId: string,
  jobType: string,
  clipIndex?: number,
  aiProvider?: string
): Promise<QueuedJob> {
  return await invoke<QueuedJob>("add_job", {
    projectId,
    jobType,
    clipIndex: clipIndex ?? null,
    aiProvider: aiProvider ?? null,
  });
}

export async function removeJob(jobId: string): Promise<void> {
  return await invoke<void>("remove_job", { jobId });
}

export async function clearCompletedJobs(): Promise<void> {
  return await invoke<void>("clear_completed_jobs");
}

export async function retryFailedJob(jobId: string): Promise<void> {
  return await invoke<void>("retry_failed_job", { jobId });
}

// --- Whisper.cpp Model ---

export async function getModelInfo(model?: string): Promise<ModelInfo> {
  return await invoke<ModelInfo>("get_model_info", { model: model ?? null });
}

export async function downloadModel(model?: string): Promise<void> {
  return await invoke<void>("download_model", { model: model ?? null });
}

// --- Sidecar Install ---

export async function checkSidecar(
  name: string
): Promise<import("../../types").SidecarStatus> {
  return await invoke<import("../../types").SidecarStatus>("check_sidecar", {
    name,
  });
}

export async function installSidecar(name: string): Promise<void> {
  return await invoke<void>("install_sidecar", { name });
}

export async function reinstallSidecar(name: string): Promise<void> {
  return await invoke<void>("reinstall_sidecar", { name });
}

// --- Storage ---

export async function getStorageUsage(): Promise<import("../../types").StorageUsage> {
  return await invoke<import("../../types").StorageUsage>("get_storage_usage");
}

export async function cleanupTempFiles(): Promise<import("../../types").CleanupResult> {
  return await invoke<import("../../types").CleanupResult>("cleanup_temp_files");
}
