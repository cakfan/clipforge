import { useEffect, useState, useCallback } from "react";
import { useParams, useNavigate } from "react-router-dom";
import {
  ArrowLeft,
  ArrowRight,
  Clapperboard,
  Film,
} from "lucide-react";
import { getProject, addJob, getVideoUrl, setProjectCaptionStyle } from "../lib/api";
import { useProjectStore } from "../stores/projectStore";
import HighlightCard from "../components/HighlightCard";
import VideoPreview from "../components/VideoPreview";
import RenderProgressDialog from "../components/RenderProgressDialog";
import { useToastStore } from "../stores/toastStore";
import { formatError } from "../lib/api/errors";
import Skeleton from "../components/Skeleton";
import CaptionStyleEditor from "../components/CaptionStyleEditor";
import type { Highlight, CaptionStyle } from "../types";

export default function ClipReview() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const { currentProject, setCurrentProject, progress, logEntries, clearLog } = useProjectStore();
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [modes, setModes] = useState<Record<number, "Fast" | "Accurate">>({});
  const [captionEnabled, setCaptionEnabled] = useState<Record<number, boolean>>({});
  const [captionStyle, setCaptionStyle] = useState<CaptionStyle | null>(null);
  const [previewClip, setPreviewClip] = useState<{ src: string; title: string; startTime: number; endTime: number } | null>(null);
  const [rendering, setRendering] = useState(false);
  const [renderDialogOpen, setRenderDialogOpen] = useState(false);
  const [completedCount, setCompletedCount] = useState(0);
  const addToast = useToastStore((s) => s.addToast);

  useEffect(() => {
    if (progress?.stage === "render" && progress.progress >= 1.0) {
      setCompletedCount((prev) => prev + 1);
    }
  }, [progress]);

  useEffect(() => {
    if (id) {
      getProject(id).then((p) => {
        setCurrentProject(p);
        setCaptionStyle(p.caption_style);
      }).catch((e) => addToast(formatError(e), "error"));
    }
  }, [id]);

  const highlights: Highlight[] = (currentProject?.highlights || []) as Highlight[];

  const toggleAll = useCallback(() => {
    if (selected.size === highlights.length) {
      setSelected(new Set());
    } else {
      setSelected(new Set(highlights.map((_, i) => i)));
    }
  }, [highlights, selected]);

  const toggleOne = useCallback((idx: number) => {
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(idx)) next.delete(idx);
      else next.add(idx);
      return next;
    });
  }, []);

  const setMode = useCallback((idx: number, mode: "Fast" | "Accurate") => {
    setModes((prev) => ({ ...prev, [idx]: mode }));
  }, []);

  const setAllModes = useCallback((mode: "Fast" | "Accurate") => {
    setModes(Object.fromEntries(highlights.map((_, i) => [i, mode])));
  }, [highlights]);

  const toggleCaption = useCallback((idx: number) => {
    setCaptionEnabled((prev) => ({ ...prev, [idx]: !(prev[idx] ?? true) }));
  }, []);

  const setAllCaptions = useCallback((enabled: boolean) => {
    setCaptionEnabled(Object.fromEntries(highlights.map((_, i) => [i, enabled])));
  }, [highlights]);

  const handleCaptionStyleChange = useCallback(async (style: CaptionStyle) => {
    setCaptionStyle(style);
    if (id) {
      try {
        await setProjectCaptionStyle(id, style);
      } catch (err) {
        console.error("Failed to save caption style:", err);
      }
    }
  }, [id]);

  async function handleRender() {
    if (!id || selected.size === 0) return;
    setRendering(true);
    setRenderDialogOpen(true);
    setCompletedCount(0);
    clearLog();
    try {
      let count = 0;
      for (const idx of selected) {
        await addJob(id, "render", idx);
        count++;
      }
      addToast(`${count} render job${count > 1 ? "s" : ""} queued`, "success");
    } catch (err) {
      addToast(formatError(err), "error");
    } finally {
      setRendering(false);
    }
  }

  if (!currentProject) {
    return (
      <div className="max-w-5xl mx-auto space-y-8">
        <div className="flex items-start justify-between gap-4">
          <div className="space-y-3">
            <Skeleton.Box className="h-4 w-24" />
            <Skeleton.Box className="h-6 w-36" />
            <Skeleton.Box className="h-4 w-52" />
          </div>
          <Skeleton.Box className="h-7 w-28 rounded-lg mt-7" />
        </div>
        <Skeleton.Box className="h-28 rounded-xl" />
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          {[1, 2, 3, 4].map((i) => (
            <Skeleton.Box key={i} className="h-48 rounded-xl" />
          ))}
        </div>
      </div>
    );
  }

  return (
    <div className="max-w-5xl mx-auto space-y-8">
      <div className="flex items-start justify-between gap-4">
        <div>
          <button
            onClick={() => navigate(`/project/${id}`)}
            className="text-xs text-zinc-500 hover:text-zinc-300 flex items-center gap-1 mb-2 transition-colors"
          >
            <ArrowLeft className="w-3 h-3" />
            Back to project
          </button>
          <h1 className="text-xl font-semibold tracking-tight">Review Clips</h1>
          <p className="text-sm text-zinc-500 mt-1">
            {highlights.length} highlight{highlights.length !== 1 ? "s" : ""} found &middot; select the ones to render
          </p>
        </div>
        <button
          onClick={toggleAll}
          className="mt-7 text-xs text-zinc-500 hover:text-zinc-300 px-3 py-1.5 rounded-lg border border-zinc-800 hover:border-zinc-700 transition-colors"
        >
          {selected.size === highlights.length ? "Deselect All" : "Select All"}
        </button>
      </div>

      {captionStyle && (
        <CaptionStyleEditor style={captionStyle} onChange={handleCaptionStyleChange} />
      )}

      <RenderProgressDialog
        open={renderDialogOpen}
        progress={progress}
        logEntries={logEntries}
        clipCount={selected.size}
        completedCount={completedCount}
        onClose={() => { setRenderDialogOpen(false); clearLog(); }}
        onViewOutput={() => { setRenderDialogOpen(false); clearLog(); navigate(`/outputs?project=${id}`); }}
      />

      {highlights.length === 0 ? (
        <div className="flex flex-col items-center justify-center py-16 text-center">
          <Clapperboard className="w-12 h-12 text-zinc-700 mb-4" />
          <h3 className="text-lg font-medium text-zinc-400 mb-1">No highlights yet</h3>
          <p className="text-sm text-zinc-600 max-w-sm">
            Run AI highlight detection on the project page first.
          </p>
          <button
            onClick={() => navigate(`/project/${id}`)}
            className="mt-4 text-sm text-blue-400 hover:text-blue-300 flex items-center gap-1"
          >
            Go to project <ArrowRight className="w-3 h-3" />
          </button>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          {highlights.map((h, i) => (
            <HighlightCard
              key={i}
              highlight={h}
              index={i}
              selected={selected.has(i)}
              onToggle={() => toggleOne(i)}
              onPreview={() =>
                setPreviewClip({
                  src: getVideoUrl(currentProject.source_path),
                  title: `Clip ${i + 1}: ${Math.floor(h.start / 60)}:${String(Math.floor(h.start % 60)).padStart(2, "0")} — ${Math.floor(h.end / 60)}:${String(Math.floor(h.end % 60)).padStart(2, "0")}`,
                  startTime: h.start,
                  endTime: h.end,
                })
              }
              mode={modes[i] || "Fast"}
              onModeChange={(m) => setMode(i, m)}
              captionEnabled={captionEnabled[i] ?? true}
              onCaptionToggle={() => toggleCaption(i)}
            />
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

      {selected.size > 0 && (
        <div className="sticky bottom-6 bg-zinc-900/95 backdrop-blur-sm border border-zinc-700 rounded-xl p-4 flex items-center justify-between shadow-2xl gap-3">
          <div className="flex items-center gap-3 text-sm text-zinc-300 min-w-0">
            <Film className="w-4 h-4 text-blue-400 shrink-0" />
            <span className="whitespace-nowrap shrink-0">
              <strong>{selected.size}</strong> clip{selected.size > 1 ? "s" : ""}
            </span>
            <div className="w-px h-5 bg-zinc-700 shrink-0" />
              <div className="flex items-center gap-1.5">
                <span className="text-xs text-zinc-500">Mode:</span>
                <button
                  onClick={() => setAllModes("Fast")}
                  className="text-xs px-2 py-1 rounded bg-zinc-800 text-zinc-400 hover:text-zinc-200 transition-colors"
                >
                  Fast
                </button>
                <button
                  onClick={() => setAllModes("Accurate")}
                  className="text-xs px-2 py-1 rounded bg-zinc-800 text-zinc-400 hover:text-zinc-200 transition-colors"
                >
                  Accurate
                </button>
              </div>
            <div className="w-px h-5 bg-zinc-700 shrink-0" />
            <div className="flex items-center gap-1.5">
              <span className="text-xs text-zinc-500">CC:</span>
              <button
                onClick={() => setAllCaptions(true)}
                className="text-xs px-2 py-1 rounded bg-zinc-800 text-zinc-400 hover:text-zinc-200 transition-colors"
              >
                All On
              </button>
              <button
                onClick={() => setAllCaptions(false)}
                className="text-xs px-2 py-1 rounded bg-zinc-800 text-zinc-400 hover:text-zinc-200 transition-colors"
              >
                All Off
              </button>
            </div>
          </div>
          <button
            onClick={handleRender}
            disabled={rendering}
            className="bg-gradient-to-r from-blue-600 to-cyan-500 hover:from-blue-500 hover:to-cyan-400 text-white rounded-lg px-6 py-2 text-sm font-medium disabled:opacity-50 transition-all flex items-center gap-2 shrink-0"
          >
            {rendering ? (
              "Rendering..."
            ) : (
              <>
                Render {selected.size > 1 ? `(${selected.size})` : ""}
                <ArrowRight className="w-4 h-4" />
              </>
            )}
          </button>
        </div>
      )}
    </div>
  );
}
