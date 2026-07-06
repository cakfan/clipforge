import { invoke } from "@tauri-apps/api/core";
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
} from "../../types";

export async function getAppInfo(): Promise<AppInfo> {
  return await invoke<AppInfo>("get_app_info");
}

export async function getSidecarVersions(): Promise<SidecarVersions> {
  return await invoke<SidecarVersions>("get_sidecar_versions");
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
  apiKey: string,
  language?: string
): Promise<void> {
  return await invoke<void>("transcribe_with_whisper", {
    projectId,
    apiKey,
    language: language || null,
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

export async function renderClip(config: RenderConfig): Promise<string> {
  return await invoke<string>("render_clip", { config });
}

export async function detectFaces(config: DetectConfig): Promise<FaceRegion[]> {
  return await invoke<FaceRegion[]>("detect_faces", { config });
}
