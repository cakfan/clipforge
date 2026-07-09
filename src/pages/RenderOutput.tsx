import { useEffect, useState } from "react";
import { useParams, useNavigate } from "react-router-dom";
import {
  ArrowLeft,
  CheckCircle2,
  FileVideo,
  FolderOpen,
  Play,
  RefreshCw,
  XCircle,
} from "lucide-react";
import { getProject, getVideoUrl } from "../lib/api";
import { useProjectStore } from "../stores/projectStore";
import VideoPreview from "../components/VideoPreview";
import EmptyState from "../components/EmptyState";
import ErrorAlert from "../components/ErrorAlert";
import type { ClipConfig } from "../types";

async function openFolder(path: string) {
  try {
    const { openPath } = await import("@tauri-apps/plugin-opener");
    await openPath(path);
  } catch (e) {
    console.error("Failed to open folder:", e);
  }
}

async function sendNotification(title: string, body: string) {
  try {
    const { sendNotification, isPermissionGranted, requestPermission } = await import(
      "@tauri-apps/plugin-notification"
    );
    let granted = await isPermissionGranted();
    if (!granted) {
      const permission = await requestPermission();
      granted = permission === "granted";
    }
    if (granted) {
      sendNotification({ title, body });
    }
  } catch (e) {
    console.error("Notification failed:", e);
  }
}

export default function RenderOutput() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const { currentProject, setCurrentProject } = useProjectStore();
  const [previewClip, setPreviewClip] = useState<{ src: string; title: string; startTime: number; endTime: number } | null>(null);
  const [error, setError] = useState<unknown>(null);

  useEffect(() => {
    if (id) {
      getProject(id).then(setCurrentProject).catch((e) => setError(e));
    }
  }, [id]);

  useEffect(() => {
    if (error) return;
    const renderedCount =
      currentProject?.clips?.filter((c: ClipConfig) => c.rendered_path).length || 0;
    if (renderedCount > 0 && currentProject) {
      sendNotification(
        "ClipForge",
        `Render complete! ${renderedCount} clip${renderedCount > 1 ? "s" : ""} ready.`,
      );
    }
  }, [currentProject]);

  if (!currentProject) {
    return (
      <div className="flex items-center justify-center h-64">
        <p className="text-zinc-500">Loading...</p>
      </div>
    );
  }

  const renderedClips = (currentProject.clips || []).filter(
    (c: ClipConfig) => c.rendered_path,
  );

  return (
    <div className="max-w-4xl mx-auto space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <button
            onClick={() => navigate(`/project/${id}`)}
            className="text-xs text-zinc-500 hover:text-zinc-300 flex items-center gap-1 mb-1 transition-colors"
          >
            <ArrowLeft className="w-3 h-3" />
            Back to project
          </button>
          <h1 className="text-xl font-bold text-zinc-100 flex items-center gap-2">
            <FileVideo className="w-5 h-5 text-blue-400" />
            Rendered Clips
          </h1>
          <p className="text-sm text-zinc-500 mt-0.5">
            {renderedClips.length} clip{renderedClips.length > 1 ? "s" : ""} ready for export
          </p>
        </div>
        <button
          onClick={() => {
            const projectDir = currentProject.project_dir;
            if (projectDir) openFolder(projectDir + "/rendered");
          }}
          className="bg-zinc-800 hover:bg-zinc-700 text-zinc-300 rounded-lg px-4 py-2 text-sm font-medium transition-colors flex items-center gap-2"
        >
          <FolderOpen className="w-4 h-4" />
          Open Folder
        </button>
      </div>

      {!!error && (
        <ErrorAlert error={error} onDismiss={() => setError(null)} />
      )}

      {renderedClips.length === 0 ? (
        <EmptyState
          icon={FileVideo}
          title="No clips rendered yet"
          description="Select and render clips from the review page first."
          action={{
            label: "Review Clips",
            onClick: () => navigate(`/project/${id}/clips`),
          }}
        />
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          {renderedClips.map((clip: ClipConfig, i: number) => (
            <div
              key={i}
              className="bg-zinc-900 rounded-xl border border-zinc-800 overflow-hidden hover:border-zinc-700 transition-colors"
            >
              {clip.rendered_path ? (
                <div className="relative group">
                  <video
                    src={getVideoUrl(clip.rendered_path)}
                    className="w-full aspect-[9/16] object-cover bg-black"
                    preload="metadata"
                    onClick={() =>
                      setPreviewClip({
                        src: getVideoUrl(clip.rendered_path),
                        title: `Clip ${i + 1}`,
                        startTime: 0,
                        endTime: clip.end - clip.start,
                      })
                    }
                  />
                  <div className="absolute inset-0 flex items-center justify-center bg-black/0 group-hover:bg-black/40 transition-colors">
                    <Play className="w-12 h-12 text-white/80 opacity-0 group-hover:opacity-100 transition-opacity" />
                  </div>
                </div>
              ) : (
                <div className="w-full aspect-[9/16] bg-zinc-800 flex items-center justify-center">
                  <XCircle className="w-8 h-8 text-zinc-600" />
                </div>
              )}

              <div className="p-3 space-y-2">
                <div className="flex items-center justify-between">
                  <h3 className="text-sm font-medium text-zinc-200">Clip {i + 1}</h3>
                  {clip.rendered_path ? (
                    <span className="flex items-center gap-1 text-xs text-emerald-400">
                      <CheckCircle2 className="w-3 h-3" />
                      Done
                    </span>
                  ) : (
                    <span className="flex items-center gap-1 text-xs text-zinc-500">
                      <XCircle className="w-3 h-3" />
                      Failed
                    </span>
                  )}
                </div>
                <div className="flex items-center gap-2 text-xs text-zinc-500">
                  <span>
                    {Math.floor(clip.start / 60)}:{String(Math.floor(clip.start % 60)).padStart(2, "0")} —{" "}
                    {Math.floor(clip.end / 60)}:{String(Math.floor(clip.end % 60)).padStart(2, "0")}
                  </span>
                  <span>|</span>
                  <span>{clip.mode}</span>
                  <span>|</span>
                  <span>{(clip.end - clip.start).toFixed(0)}s</span>
                </div>
                <div className="flex gap-2">
                  {clip.rendered_path && (
                    <>
                      <button
                        onClick={() =>
                          setPreviewClip({
                            src: getVideoUrl(clip.rendered_path),
                            title: `Clip ${i + 1}`,
                            startTime: 0,
                            endTime: clip.end - clip.start,
                          })
                        }
                        className="flex-1 bg-zinc-800 hover:bg-zinc-700 text-zinc-300 rounded-lg py-1.5 text-xs font-medium transition-colors flex items-center justify-center gap-1"
                      >
                        <Play className="w-3 h-3" />
                        Preview
                      </button>
                      <button
                        onClick={() => {
                          if (clip.rendered_path) {
                            const path = clip.rendered_path;
                            const folder = path.substring(0, path.lastIndexOf("\\"));
                            openFolder(folder || path);
                          }
                        }}
                        className="flex-1 bg-zinc-800 hover:bg-zinc-700 text-zinc-300 rounded-lg py-1.5 text-xs font-medium transition-colors flex items-center justify-center gap-1"
                      >
                        <FolderOpen className="w-3 h-3" />
                        Show File
                      </button>
                    </>
                  )}
                </div>
              </div>
            </div>
          ))}
        </div>
      )}

      {previewClip && (
        <VideoPreview
          src={previewClip.src}
          title={previewClip.title}
          startTime={previewClip.startTime}
          endTime={previewClip.endTime}
          onClose={() => setPreviewClip(null)}
        />
      )}

      {renderedClips.length > 0 && (
        <div className="flex justify-center gap-3 pt-2">
          <button
            onClick={() => navigate(`/project/${id}/clips`)}
            className="bg-zinc-800 hover:bg-zinc-700 text-zinc-300 rounded-lg px-4 py-2 text-sm font-medium transition-colors flex items-center gap-2"
          >
            <RefreshCw className="w-4 h-4" />
            Render More Clips
          </button>
        </div>
      )}
    </div>
  );
}
