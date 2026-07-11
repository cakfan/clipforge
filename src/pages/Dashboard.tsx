import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import {
  Download,
  FileVideo,
  Globe,
  Video,
  Trash2,
} from "lucide-react";
import {
  getAppInfo,
  getSidecarVersions,
  getVideoInfo,
  createProject,
  listProjects,
  deleteProject,
  addJob,
} from "../lib/api";
import { useProjectStore } from "../stores/projectStore";
import StatusBadge from "../components/StatusBadge";
import ProgressBar from "../components/ProgressBar";
import ConfirmDialog from "../components/ConfirmDialog";
import Skeleton from "../components/Skeleton";
import { useToastStore } from "../stores/toastStore";
import { formatError } from "../lib/api/errors";
import type { AppInfo, SidecarVersions, Project } from "../types";

export default function Dashboard() {
  const navigate = useNavigate();
  const [appInfo, setAppInfo] = useState<AppInfo | null>(null);
  const [sidecarVersions, setSidecarVersions] = useState<SidecarVersions | null>(null);
  const [url, setUrl] = useState("");
  const [localPath, setLocalPath] = useState("");
  const [cookiesPath, setCookiesPath] = useState("");
  const [loading, setLoading] = useState(false);
  const [projectsLoaded, setProjectsLoaded] = useState(false);
  const [deleteConfirm, setDeleteConfirm] = useState<string | null>(null);
  const { projects, progress, setProjects, setProgress } = useProjectStore();
  const addToast = useToastStore((s) => s.addToast);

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
        setProjects(projs);
      } catch (err) {
        addToast(formatError(err), "error");
      } finally {
        setProjectsLoaded(true);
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

  function extractTitle(inputUrl: string): string {
    try {
      return new URL(inputUrl).hostname.replace("www.", "");
    } catch {
      return "YouTube Video";
    }
  }

  async function handleCreateProject() {
    if (!url.trim()) return;
    setLoading(true);
    try {
      const info = await getVideoInfo(url).catch(() => null) as Record<string, unknown> | null;
      const title = typeof info?.title === "string" ? info.title : extractTitle(url);
      const project = await createProject(title, url);
      setProjects(await listProjects());
      await addJob(project.id, "download");
      navigate(`/project/${project.id}`);
    } catch (err) {
      addToast(formatError(err), "error");
      setLoading(false);
    }
  }

  async function handleDeleteProject(projectId: string) {
    try {
      await deleteProject(projectId);
      setProjects(await listProjects());
      addToast("Project deleted", "success");
    } catch (err) {
      addToast(formatError(err), "error");
    }
  }

  async function handleAddLocalFile() {
    if (!localPath.trim()) return;
    setLoading(true);
    try {
      const project = await createProject(
        "Local - " + localPath.split("\\").pop()?.split("/").pop() || "file",
        undefined,
        localPath,
      );
      setProjects(await listProjects());
      await addJob(project.id, "download");
      navigate(`/project/${project.id}`);
    } catch (err) {
      addToast(formatError(err), "error");
      setLoading(false);
    }
  }

  return (
    <div className="max-w-5xl mx-auto space-y-8">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-xl font-semibold tracking-tight">Dashboard</h1>
          {appInfo ? (
            <p className="text-sm text-zinc-500 mt-1">
              v{appInfo.app_version} &middot; Tauri v{appInfo.tauri_version}
            </p>
          ) : (
            <Skeleton.Text className="w-44 mt-1.5" />
          )}
        </div>
        {sidecarVersions ? (
          <div className="text-right text-[10px] text-zinc-600 space-y-0.5 leading-relaxed">
            <p>
              FFmpeg:{" "}
              {sidecarVersions.ffmpeg.startsWith("Error") ? (
                <span className="text-red-400">unavailable</span>
              ) : (
                <span className="text-emerald-400">{sidecarVersions.ffmpeg}</span>
              )}
            </p>
            <p>
              yt-dlp:{" "}
              {sidecarVersions["yt-dlp"].startsWith("Error") ? (
                <span className="text-red-400">unavailable</span>
              ) : (
                <span className="text-emerald-400">{sidecarVersions["yt-dlp"]}</span>
              )}
            </p>
            <p>
              whisper:{" "}
              {sidecarVersions.whisper.startsWith("Error") ? (
                <span className="text-red-400">unavailable</span>
              ) : (
                <span className="text-emerald-400">{sidecarVersions.whisper}</span>
              )}
            </p>
          </div>
        ) : (
          <div className="text-right space-y-1.5">
            <Skeleton.Text className="w-28 ml-auto" />
            <Skeleton.Text className="w-24 ml-auto" />
            <Skeleton.Text className="w-32 ml-auto" />
          </div>
        )}
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-5">
        <div className="bg-zinc-900/60 rounded-xl p-5 border border-zinc-800 space-y-4 hover:border-zinc-700/50 transition-all duration-150">
          <div className="flex items-center gap-2.5">
            <div className="w-8 h-8 rounded-lg bg-red-500/10 flex items-center justify-center">
              <Video className="w-4 h-4 text-red-400" />
            </div>
            <div>
              <h2 className="text-sm font-medium text-zinc-200">Download from URL</h2>
              <p className="text-[11px] text-zinc-500">YouTube or any video URL</p>
            </div>
          </div>
          <input
            className="w-full bg-zinc-800/80 border border-zinc-700/50 rounded-lg px-3 py-2 text-sm placeholder-zinc-500 focus:outline-none focus:ring-1 focus:ring-blue-500/50 focus:border-blue-500/50 transition-all"
            placeholder="YouTube URL..."
            value={url}
            onChange={(e) => setUrl(e.target.value)}
          />
          <input
            className="w-full bg-zinc-800/80 border border-zinc-700/50 rounded-lg px-3 py-2 text-sm placeholder-zinc-500 focus:outline-none focus:ring-1 focus:ring-blue-500/50 focus:border-blue-500/50 transition-all"
            placeholder="Cookies file path (optional)"
            value={cookiesPath}
            onChange={(e) => setCookiesPath(e.target.value)}
          />
          <button
            className="w-full bg-red-600 hover:bg-red-500 text-white rounded-lg px-4 py-2 text-sm font-medium disabled:opacity-40 disabled:cursor-not-allowed transition-all flex items-center justify-center gap-2 active:scale-[0.98]"
            disabled={!url.trim() || loading}
            onClick={handleCreateProject}
          >
            <Download className="w-4 h-4" />
            {loading ? "Processing..." : "Download & Create Project"}
          </button>
        </div>

        <div className="bg-zinc-900/60 rounded-xl p-5 border border-zinc-800 space-y-4 hover:border-zinc-700/50 transition-all duration-150">
          <div className="flex items-center gap-2.5">
            <div className="w-8 h-8 rounded-lg bg-purple-500/10 flex items-center justify-center">
              <FileVideo className="w-4 h-4 text-purple-400" />
            </div>
            <div>
              <h2 className="text-sm font-medium text-zinc-200">Local File</h2>
              <p className="text-[11px] text-zinc-500">Import a video from disk</p>
            </div>
          </div>
          <input
            className="w-full bg-zinc-800/80 border border-zinc-700/50 rounded-lg px-3 py-2 text-sm placeholder-zinc-500 focus:outline-none focus:ring-1 focus:ring-blue-500/50 focus:border-blue-500/50 transition-all"
            placeholder="Path to local video..."
            value={localPath}
            onChange={(e) => setLocalPath(e.target.value)}
          />
          <button
            className="w-full bg-purple-600 hover:bg-purple-500 text-white rounded-lg px-4 py-2 text-sm font-medium disabled:opacity-40 disabled:cursor-not-allowed transition-all flex items-center justify-center gap-2 active:scale-[0.98]"
            disabled={!localPath.trim() || loading}
            onClick={handleAddLocalFile}
          >
            <Globe className="w-4 h-4" />
            {loading ? "Processing..." : "Add Local File"}
          </button>
        </div>
      </div>

      {progress && <ProgressBar {...progress} />}

      {(projects.length > 0 || !projectsLoaded) ? (
        <div>
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-sm font-medium text-zinc-400">
              Projects{" "}
              {projectsLoaded ? (
                <span className="text-zinc-600">({projects.length})</span>
              ) : (
                <Skeleton.Box className="w-12 h-3.5 inline-block align-middle ml-1" />
              )}
            </h2>
          </div>
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
            {projectsLoaded
              ? projects.map((p: Project) => {
                  const ss: string = typeof p.status === "string" ? p.status : ("Error" in p.status ? "Error" : "InProgress");
                  const statusColor =
                    ss === "Ready" || ss === "Rendered"
                      ? "border-emerald-500/30 bg-emerald-500/5"
                      : ss === "Error"
                        ? "border-red-500/30 bg-red-500/5"
                        : ss === "Downloading" || ss === "Transcribing" || ss === "Analyzing" || ss === "Rendering"
                          ? "border-blue-500/30 bg-blue-500/5"
                          : "border-zinc-800 bg-zinc-900/60";
                  return (
                <div
                  key={p.id}
                  className={`group rounded-xl border p-4 cursor-pointer transition-all duration-150 hover:border-zinc-700 hover:shadow-lg ${statusColor}`}
                  onClick={() => navigate(`/project/${p.id}`)}
                >
                  <div className="flex items-start justify-between gap-2 mb-3">
                    <p className="text-sm font-medium text-zinc-200 truncate flex-1">{p.name}</p>
                    <button
                      onClick={(e) => { e.stopPropagation(); setDeleteConfirm(p.id); }}
                      className="p-1 text-zinc-600 opacity-0 group-hover:opacity-100 hover:text-red-400 hover:bg-red-900/20 rounded transition-all"
                      title="Delete project"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
                  </div>
                  <div className="flex items-center justify-between">
                    <span className="text-[10px] text-zinc-500">
                      {new Date(p.created_at).toLocaleDateString(undefined, {
                        month: "short",
                        day: "numeric",
                        hour: "2-digit",
                        minute: "2-digit",
                      })}
                    </span>
                    <div className="flex items-center gap-2">
                      {p.highlights && p.highlights.length > 0 && (
                        <span className="text-[10px] text-zinc-500">
                          {p.highlights.length} clip{p.highlights.length > 1 ? "s" : ""}
                        </span>
                      )}
                      <StatusBadge status={p.status} />
                    </div>
                  </div>
                </div>
              );
            })
              : [1, 2, 3].map((i) => (
                <Skeleton.Box key={i} className="h-28 rounded-xl" />
              ))}
          </div>
        </div>
      ) : null}

      <ConfirmDialog
        open={!!deleteConfirm}
        title="Delete Project"
        message="Delete this project? This cannot be undone."
        confirmLabel="Delete"
        variant="danger"
        onConfirm={() => {
          if (deleteConfirm) handleDeleteProject(deleteConfirm);
          setDeleteConfirm(null);
        }}
        onCancel={() => setDeleteConfirm(null)}
      />

      {projects.length === 0 && projectsLoaded && (
        <div className="flex flex-col items-center justify-center py-20 text-center">
          <FilmIcon className="w-12 h-12 text-zinc-700 mb-4" />
          <h3 className="text-base font-medium text-zinc-400 mb-1">No projects yet</h3>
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
