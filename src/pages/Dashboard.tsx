import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import {
  Download,
  FileVideo,
  ListVideo,
  Globe,
  Video,
  Trash2,
} from "lucide-react";
import {
  getAppInfo,
  getSidecarVersions,
  createProject,
  listProjects,
  getProject,
  deleteProject,
  startDownload,
  addLocalFile,
  getVideoInfo,
} from "../lib/api";
import { useProjectStore } from "../stores/projectStore";
import StatusBadge from "../components/StatusBadge";
import ProgressBar from "../components/ProgressBar";
import ErrorAlert from "../components/ErrorAlert";
import type { AppInfo, SidecarVersions, Project } from "../types";

export default function Dashboard() {
  const navigate = useNavigate();
  const [appInfo, setAppInfo] = useState<AppInfo | null>(null);
  const [sidecarVersions, setSidecarVersions] = useState<SidecarVersions | null>(null);
  const [url, setUrl] = useState("");
  const [localPath, setLocalPath] = useState("");
  const [cookiesPath, setCookiesPath] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const { projects, progress, setProjects, setProgress } = useProjectStore();

  useEffect(() => {
    async function init() {
      try {
        const [info, versions, projs] = await Promise.all([
          getAppInfo(),
          getSidecarVersions(),
          listProjects(),
        ]);
        setAppInfo(info);
        setSidecarVersions(versions);
        setProjects(projs);
      } catch (err) {
        setError(err);
      }
    }
    init();
  }, []);

  useEffect(() => {
    if (progress && progress.progress >= 1.0) {
      const timer = setTimeout(async () => {
        setProgress(null);
        setProjects(await listProjects());
        setLoading(false);
      }, 1500);
      return () => clearTimeout(timer);
    }
  }, [progress]);

  async function handleCreateProject() {
    if (!url.trim()) return;
    setError(null);
    setLoading(true);
    try {
      const info = await getVideoInfo(url);
      const title = (info.title as string) || new URL(url).hostname;

      const project = await createProject(
        title,
        url,
      );
      setProjects(await listProjects());
      await startDownload(project.id, url, cookiesPath || undefined);
      const updated = await getProject(project.id);
      useProjectStore.getState().updateProject(updated);
      navigate(`/project/${project.id}`);
    } catch (err) {
      setError(err);
      setLoading(false);
    }
  }

  async function handleDeleteProject(e: React.MouseEvent, projectId: string) {
    e.stopPropagation();
    if (!window.confirm("Delete this project? This cannot be undone.")) return;
    try {
      await deleteProject(projectId);
      setProjects(await listProjects());
    } catch (err) {
      setError(err);
    }
  }

  async function handleAddLocalFile() {
    if (!localPath.trim()) return;
    setError(null);
    setLoading(true);
    try {
      const project = await createProject(
        "Local - " + localPath.split("\\").pop()?.split("/").pop() || "file",
        undefined,
        localPath,
      );
      setProjects(await listProjects());
      await addLocalFile(project.id, localPath);
      const updated = await getProject(project.id);
      useProjectStore.getState().updateProject(updated);
      navigate(`/project/${project.id}`);
    } catch (err) {
      setError(err);
      setLoading(false);
    }
  }

  return (
    <div className="max-w-4xl mx-auto space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold flex items-center gap-2">
            <ListVideo className="w-6 h-6 text-blue-400" />
            Dashboard
          </h1>
          {appInfo && (
            <p className="text-sm text-zinc-500 mt-0.5">
              v{appInfo.app_version} — Tauri v{appInfo.tauri_version}
            </p>
          )}
        </div>
        {sidecarVersions && (
          <div className="text-right text-[10px] text-zinc-600 space-y-0.5">
            <p>
              FFmpeg:{" "}
              {sidecarVersions.ffmpeg.startsWith("Error") ? (
                <span className="text-red-400">unavailable</span>
              ) : (
                <span className="text-emerald-400">{sidecarVersions.ffmpeg.split(" ")[1] || "ok"}</span>
              )}
            </p>
            <p>
              yt-dlp:{" "}
              {sidecarVersions["yt-dlp"].startsWith("Error") ? (
                <span className="text-red-400">unavailable</span>
              ) : (
                <span className="text-emerald-400">{sidecarVersions["yt-dlp"].split(" ")[1] || "ok"}</span>
              )}
            </p>
            <p>
              whisper:{" "}
              {sidecarVersions.whisper.startsWith("Error") ? (
                <span className="text-red-400">unavailable</span>
              ) : (
                <span className="text-emerald-400">{sidecarVersions.whisper.split(" ")[1] || "ok"}</span>
              )}
            </p>
          </div>
        )}
      </div>

      {!!error && (
        <ErrorAlert error={error} onDismiss={() => setError(null)} />
      )}

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div className="bg-zinc-900 rounded-xl p-5 border border-zinc-800 space-y-3">
          <div className="flex items-center gap-2 text-zinc-400">
            <Video className="w-4 h-4 text-red-400" />
            <h2 className="text-sm font-medium uppercase tracking-wide">Download from URL</h2>
          </div>
          <input
            className="w-full bg-zinc-800 border border-zinc-700 rounded-lg px-3 py-2 text-sm placeholder-zinc-500 focus:outline-none focus:ring-2 focus:ring-blue-500/50 focus:border-blue-500/50 transition-all"
            placeholder="YouTube URL..."
            value={url}
            onChange={(e) => setUrl(e.target.value)}
          />
          <input
            className="w-full bg-zinc-800 border border-zinc-700 rounded-lg px-3 py-2 text-sm placeholder-zinc-500 focus:outline-none focus:ring-2 focus:ring-blue-500/50 focus:border-blue-500/50 transition-all"
            placeholder="Cookies file (optional)"
            value={cookiesPath}
            onChange={(e) => setCookiesPath(e.target.value)}
          />
          <button
            className="w-full bg-red-600 hover:bg-red-500 text-white rounded-lg px-4 py-2 text-sm font-medium disabled:opacity-50 disabled:cursor-not-allowed transition-colors flex items-center justify-center gap-2"
            disabled={!url.trim() || loading}
            onClick={handleCreateProject}
          >
            <Download className="w-4 h-4" />
            {loading ? "Processing..." : "Download & Create Project"}
          </button>
        </div>

        <div className="bg-zinc-900 rounded-xl p-5 border border-zinc-800 space-y-3">
          <div className="flex items-center gap-2 text-zinc-400">
            <FileVideo className="w-4 h-4 text-purple-400" />
            <h2 className="text-sm font-medium uppercase tracking-wide">Local File</h2>
          </div>
          <input
            className="w-full bg-zinc-800 border border-zinc-700 rounded-lg px-3 py-2 text-sm placeholder-zinc-500 focus:outline-none focus:ring-2 focus:ring-purple-500/50 focus:border-purple-500/50 transition-all"
            placeholder="Path to local video..."
            value={localPath}
            onChange={(e) => setLocalPath(e.target.value)}
          />
          <button
            className="w-full bg-purple-600 hover:bg-purple-500 text-white rounded-lg px-4 py-2 text-sm font-medium disabled:opacity-50 disabled:cursor-not-allowed transition-colors flex items-center justify-center gap-2"
            disabled={!localPath.trim() || loading}
            onClick={handleAddLocalFile}
          >
            <Globe className="w-4 h-4" />
            {loading ? "Processing..." : "Add Local File"}
          </button>
        </div>
      </div>

      {progress && <ProgressBar {...progress} />}

      {projects.length > 0 && (
        <div className="bg-zinc-900 rounded-xl border border-zinc-800">
          <div className="px-5 py-3 border-b border-zinc-800">
            <h2 className="text-sm font-medium text-zinc-400 uppercase tracking-wide">
              Projects ({projects.length})
            </h2>
          </div>
          <div className="divide-y divide-zinc-800">
            {projects.map((p: Project) => (
              <div
                key={p.id}
                className="flex items-center justify-between px-5 py-3 cursor-pointer hover:bg-zinc-800/50 transition-colors"
                onClick={() => navigate(`/project/${p.id}`)}
              >
                <div className="min-w-0 flex-1">
                  <p className="text-sm font-medium text-zinc-200 truncate">{p.name}</p>
                  <p className="text-xs text-zinc-500 mt-0.5">
                    {new Date(p.created_at).toLocaleDateString(undefined, {
                      month: "short",
                      day: "numeric",
                      hour: "2-digit",
                      minute: "2-digit",
                    })}
                  </p>
                </div>
                <div className="flex items-center gap-3 ml-3">
                  {p.highlights && p.highlights.length > 0 && (
                    <span className="text-xs text-zinc-500">
                      {p.highlights.length} clips
                    </span>
                  )}
                  <StatusBadge status={p.status} />
                  <button
                    onClick={(e) => handleDeleteProject(e, p.id)}
                    className="p-1.5 text-zinc-600 hover:text-red-400 hover:bg-red-900/20 rounded transition-colors"
                    title="Delete project"
                  >
                    <Trash2 className="w-4 h-4" />
                  </button>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {projects.length === 0 && !loading && (
        <div className="flex flex-col items-center justify-center py-16 text-center">
          <FilmIcon className="w-12 h-12 text-zinc-700 mb-4" />
          <h3 className="text-lg font-medium text-zinc-400 mb-1">No projects yet</h3>
          <p className="text-sm text-zinc-600 max-w-sm">
            Enter a YouTube URL or select a local video file above to get started.
          </p>
        </div>
      )}
    </div>
  );
}

function FilmIcon({ className }: { className?: string }) {
  return (
    <svg
      className={className}
      fill="none"
      viewBox="0 0 24 24"
      strokeWidth={1}
      stroke="currentColor"
    >
      <path
        strokeLinecap="round"
        strokeLinejoin="round"
        d="m15.75 10.5 4.72-4.72a.75.75 0 0 1 1.28.53v11.38a.75.75 0 0 1-1.28.53l-4.72-4.72M4.5 18.75h9a2.25 2.25 0 0 0 2.25-2.25v-9a2.25 2.25 0 0 0-2.25-2.25h-9A2.25 2.25 0 0 0 2.25 7.5v9a2.25 2.25 0 0 0 2.25 2.25Z"
      />
    </svg>
  );
}
