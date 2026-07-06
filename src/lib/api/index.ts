import { invoke } from "@tauri-apps/api/core";
import type { AppInfo, SidecarVersions, Project, AiConfig, Highlight, TranscriptSegment } from "../../types";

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
  url: string
): Promise<void> {
  return await invoke<void>("start_download", { projectId, url });
}

export async function validateDownloadUrl(url: string): Promise<boolean> {
  return await invoke<boolean>("validate_download_url", { url });
}

export async function getVideoInfo(url: string): Promise<Record<string, unknown>> {
  return await invoke<Record<string, unknown>>("get_video_info", { url });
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
