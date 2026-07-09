export interface AppInfo {
  app_version: string;
  tauri_version: string;
}

export interface SidecarVersions {
  ffmpeg: string;
  "yt-dlp": string;
  whisper: string;
}

export interface ProgressPayload {
  stage: string;
  progress: number;
  message: string;
}

export interface TranscriptSegment {
  start: number;
  end: number;
  text: string;
}

export interface Transcript {
  segments: TranscriptSegment[];
  source: string;
}

export interface Highlight {
  start: number;
  end: number;
  score: number;
  reason: string;
}

export type ProjectStatus =
  | "Pending"
  | "Downloading"
  | "Downloaded"
  | "Transcribing"
  | "Transcribed"
  | "Analyzing"
  | "Analyzed"
  | "Rendering"
  | "Rendered"
  | "Ready"
  | { InProgress: string }
  | { Error: string };

export interface Project {
  id: string;
  name: string;
  source_url: string | null;
  source_path: string | null;
  status: ProjectStatus;
  transcript: Transcript | null;
  highlights: Highlight[] | null;
  clips: ClipConfig[];
  created_at: string;
  updated_at: string;
  project_dir: string;
  caption_style: CaptionStyle;
}

export type RenderMode = "Fast" | "Accurate";

export interface CaptionStyle {
  font_family: string;
  font_size: number;
  font_color: string;
  highlight_color: string;
  outline_color: string;
  outline_width: number;
  position: string;
  animation: string;
}

export interface ClipConfig {
  start: number;
  end: number;
  mode: RenderMode;
  caption_enabled: boolean;
  rendered_path: string | null;
}

export interface WordTimestamp {
  word: string;
  start: number;
  end: number;
  probability: number;
}

export interface FaceRegion {
  x_center: number;
  y_center: number;
  width: number;
  height: number;
  confidence: number;
}

export interface RenderConfig {
  project_id: string;
  clip_index: number;
  mode: string;
  caption_enabled: boolean;
}

export interface DetectConfig {
  project_id: string;
  clip_index: number;
}

export interface AiConfig {
  provider: string;
  model?: string;
}

export interface GpuInfo {
  available: boolean;
  encoder: string;
  label: string;
}

export interface MediaInfo {
  duration: number;
  width: number;
  height: number;
  codec: string;
}

export type JobType =
  | "Download"
  | "Transcribe"
  | "Analyze"
  | { RenderClip: number };

export type JobStatus =
  | "Pending"
  | "Running"
  | "Completed"
  | { Failed: string };

export interface ModelInfo {
  exists: boolean;
  filename: string;
  size: string;
}

export interface SidecarStatus {
  installed: boolean;
  name: string;
  path: string;
  version: string;
}

export interface QueuedJob {
  id: string;
  project_id: string;
  job_type: JobType;
  status: JobStatus;
  created_at: string;
  updated_at: string;
}

export interface StorageEntry {
  label: string;
  path: string;
  bytes: number;
  formatted: string;
}

export interface StorageUsage {
  entries: StorageEntry[];
  total_bytes: number;
  total_formatted: string;
}

export interface CleanupResult {
  bytes_freed: number;
  formatted: string;
  details: string[];
}
