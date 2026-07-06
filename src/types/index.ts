export interface AppInfo {
  app_version: string;
  tauri_version: string;
}

export interface SidecarVersions {
  ffmpeg: string;
  "yt-dlp": string;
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
  | "Ready"
  | { Error: string };

export interface Project {
  id: string;
  name: string;
  source_url: string | null;
  source_path: string | null;
  status: ProjectStatus;
  transcript: Transcript | null;
  highlights: Highlight[] | null;
  created_at: string;
  updated_at: string;
}

export interface AiConfig {
  provider: string;
  api_key: string;
  model?: string;
}

export interface MediaInfo {
  duration: number;
  width: number;
  height: number;
  codec: string;
}
