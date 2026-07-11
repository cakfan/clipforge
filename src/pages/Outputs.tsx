import { useEffect, useState } from "react";
import { useNavigate, useSearchParams } from "react-router-dom";
import {
  FileVideo,
  FolderOpen,
  Play,
  ExternalLink,
  CheckCircle2,
  XCircle,
  Trash2,
} from "lucide-react";
import { listProjects, getVideoUrl, deleteClipRender } from "../lib/api";
import { useProjectStore } from "../stores/projectStore";
import { useToastStore } from "../stores/toastStore";
import { formatError } from "../lib/api/errors";
import ConfirmDialog from "../components/ConfirmDialog";
import EmptyState from "../components/EmptyState";
import Skeleton from "../components/Skeleton";
import VideoPreview from "../components/VideoPreview";
import type { ClipConfig } from "../types";

type ClipWithProject = ClipConfig & {
  projectId: string;
  projectName: string;
  clipIndex: number;
};

async function openFolder(path: string) {
  try {
    const { openPath } = await import("@tauri-apps/plugin-opener");
    await openPath(path);
  } catch (e) {
    console.error("Failed to open folder:", e);
  }
}

export default function Outputs() {
  const navigate = useNavigate();
  const [searchParams] = useSearchParams();
  const projectFilter = searchParams.get("project");
  const projects = useProjectStore((s) => s.projects);
  const setProjects = useProjectStore((s) => s.setProjects);
  const [loading, setLoading] = useState(true);
  const [deleteTarget, setDeleteTarget] = useState<{ projectId: string; clipIndex: number } | null>(null);
  const [previewClip, setPreviewClip] = useState<{ src: string; title: string; startTime: number; endTime: number } | null>(null);
  const addToast = useToastStore((s) => s.addToast);

  useEffect(() => {
    listProjects()
      .then(setProjects)
      .catch(console.error)
      .finally(() => setLoading(false));
  }, []);

  const allClips: ClipWithProject[] = [];
  for (const p of projects) {
    if (projectFilter && p.id !== projectFilter) continue;
    const clips = p.clips || [];
    for (let i = 0; i < clips.length; i++) {
      if (!clips[i].rendered_path) continue;
      allClips.push({
        ...clips[i],
        projectId: p.id,
        projectName: p.name,
        clipIndex: i,
      });
    }
  }

  if (loading) {
    return (
      <div className="max-w-5xl mx-auto space-y-6">
        <div className="space-y-1">
          <Skeleton.Box className="h-6 w-44" />
          <Skeleton.Box className="h-3.5 w-32" />
        </div>
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {[1, 2, 3, 4, 5, 6].map((i) => (
            <Skeleton.Box key={i} className="h-72 rounded-xl" />
          ))}
        </div>
      </div>
    );
  }

  return (
    <div className="max-w-5xl mx-auto space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-xl font-bold text-zinc-100 flex items-center gap-2">
            <FileVideo className="w-5 h-5 text-blue-400" />
            Rendered Outputs
          </h1>
          <p className="text-sm text-zinc-500 mt-0.5">
            {allClips.length} clip{allClips.length !== 1 ? "s" : ""} across{" "}
            {projects.filter((p) => (p.clips || []).some((c) => c.rendered_path)).length} project
            {projects.filter((p) => (p.clips || []).some((c) => c.rendered_path)).length !== 1 ? "s" : ""}
          </p>
        </div>
      </div>

      {allClips.length === 0 ? (
        <EmptyState
          icon={FileVideo}
          title="No rendered clips yet"
          description="Render clips from any project and they will appear here."
        />
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {allClips.map((clip) => (
            <div
              key={`${clip.projectId}-${clip.clipIndex}`}
              className="bg-zinc-900 rounded-xl border border-zinc-800 overflow-hidden hover:border-zinc-700 transition-colors group"
            >
              {clip.rendered_path ? (
                <div className="relative cursor-pointer">
                  <video
                    src={getVideoUrl(clip.rendered_path)}
                    className="w-full aspect-[9/16] object-cover bg-black"
                    preload="metadata"
                    onClick={() =>
                      setPreviewClip({
                        src: getVideoUrl(clip.rendered_path),
                        title: `${clip.projectName} — Clip ${clip.clipIndex}`,
                        startTime: 0,
                        endTime: clip.end - clip.start,
                      })
                    }
                  />
                  <div
                    className="absolute inset-0 flex items-center justify-center bg-black/0 group-hover:bg-black/40 transition-colors"
                    onClick={() =>
                      setPreviewClip({
                        src: getVideoUrl(clip.rendered_path),
                        title: `${clip.projectName} — Clip ${clip.clipIndex}`,
                        startTime: 0,
                        endTime: clip.end - clip.start,
                      })
                    }
                  >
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
                  <h3 className="text-sm font-medium text-zinc-200 truncate">
                    {clip.projectName}
                  </h3>
                  {clip.rendered_path ? (
                    <span className="flex items-center gap-1 text-xs text-emerald-400 shrink-0">
                      <CheckCircle2 className="w-3 h-3" />
                      Done
                    </span>
                  ) : (
                    <span className="flex items-center gap-1 text-xs text-zinc-500 shrink-0">
                      <XCircle className="w-3 h-3" />
                      Failed
                    </span>
                  )}
                </div>
                <div className="flex items-center gap-2 text-xs text-zinc-500">
                  <span>Clip {clip.clipIndex + 1}</span>
                  <span>|</span>
                  <span>
                    {Math.floor(clip.start / 60)}:{String(Math.floor(clip.start % 60)).padStart(2, "0")} &mdash;{" "}
                    {Math.floor(clip.end / 60)}:{String(Math.floor(clip.end % 60)).padStart(2, "0")}
                  </span>
                </div>
                <div className="flex items-center gap-2 text-xs text-zinc-500">
                  <span>{clip.mode}</span>
                  <span>|</span>
                  <span>{(clip.end - clip.start).toFixed(0)}s</span>
                  {clip.caption_enabled && (
                    <>
                      <span>|</span>
                      <span className="text-yellow-500">CC</span>
                    </>
                  )}
                </div>
                <div className="flex gap-2 pt-1">
                  {clip.rendered_path && (
                    <>
                      <button
                        onClick={() =>
                          navigate(`/project/${clip.projectId}`)
                        }
                        className="flex-1 bg-zinc-800 hover:bg-zinc-700 text-zinc-300 rounded-lg py-1.5 text-xs font-medium transition-colors flex items-center justify-center gap-1"
                      >
                        <ExternalLink className="w-3 h-3" />
                        Open Project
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
                      <button
                        onClick={() => setDeleteTarget({ projectId: clip.projectId, clipIndex: clip.clipIndex })}
                        className="bg-zinc-800 hover:bg-red-900/50 text-zinc-400 hover:text-red-400 rounded-lg py-1.5 text-xs font-medium transition-colors flex items-center justify-center gap-1 px-2"
                      >
                        <Trash2 className="w-3 h-3" />
                      </button>
                    </>
                  )}
                </div>
              </div>
            </div>
          ))}
        </div>
      )}

      <ConfirmDialog
        open={!!deleteTarget}
        title="Delete Clip"
        message="Delete this rendered clip? This cannot be undone."
        confirmLabel="Delete"
        variant="danger"
        onConfirm={async () => {
          if (!deleteTarget) return;
          try {
            await deleteClipRender(deleteTarget.projectId, deleteTarget.clipIndex);
            const updated = await listProjects();
            setProjects(updated);
            addToast("Clip deleted", "success");
          } catch (e) {
            addToast(formatError(e), "error");
          }
          setDeleteTarget(null);
        }}
        onCancel={() => setDeleteTarget(null)}
      />

      {previewClip && (
        <VideoPreview
          src={previewClip.src}
          title={previewClip.title}
          startTime={previewClip.startTime}
          endTime={previewClip.endTime}
          onClose={() => setPreviewClip(null)}
        />
      )}
    </div>
  );
}
