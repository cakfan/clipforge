import { useEffect, useState, useCallback } from "react";
import { useParams, useNavigate } from "react-router-dom";
import {
  ArrowLeft,
  ArrowRight,
  Clapperboard,
  Film,
  Sparkles,
} from "lucide-react";
import { getProject, renderClip, getVideoUrl, setProjectCaptionStyle } from "../lib/api";
import { useProjectStore } from "../stores/projectStore";
import HighlightCard from "../components/HighlightCard";
import VideoPreview from "../components/VideoPreview";
import RenderProgressDialog from "../components/RenderProgressDialog";
import ErrorAlert from "../components/ErrorAlert";
import CaptionStyleEditor from "../components/CaptionStyleEditor";
import type { Highlight, CaptionStyle } from "../types";

export default function ClipReview() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const { currentProject, setCurrentProject, progress, setProgress, logEntries, clearLog } = useProjectStore();
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [modes, setModes] = useState<Record<number, "Fast" | "Accurate">>({});
  const [captionEnabled, setCaptionEnabled] = useState<Record<number, boolean>>({});
  const [captionStyle, setCaptionStyle] = useState<CaptionStyle | null>(null);
  const [previewClip, setPreviewClip] = useState<{ src: string; title: string; startTime: number; endTime: number } | null>(null);
  const [rendering, setRendering] = useState(false);
  const [renderDialogOpen, setRenderDialogOpen] = useState(false);
  const [renderedCount, setRenderedCount] = useState(0);
  const [error, setError] = useState<unknown>(null);

  useEffect(() => {
    if (id) {
      getProject(id).then((p) => {
        setCurrentProject(p);
        setCaptionStyle(p.caption_style);
      }).catch((e) => setError(e));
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

  const toggleCaption = useCallback((idx: number) => {
    setCaptionEnabled((prev) => ({ ...prev, [idx]: !(prev[idx] ?? true) }));
  }, []);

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
    setError(null);
    setRenderedCount(0);
    clearLog();
    try {
      let count = 0;
      for (const idx of selected) {
        const mode = modes[idx] || "Fast";
        await renderClip({
          project_id: id,
          clip_index: idx,
          mode,
          caption_enabled: captionEnabled[idx] ?? true,
        });
        count++;
        setRenderedCount(count);
      }
      const updated = await getProject(id);
      setCurrentProject(updated);
      setProgress(null);
    } catch (err) {
      setError(err);
    } finally {
      setRendering(false);
    }
  }

  if (!currentProject) {
    return (
      <div className="flex items-center justify-center h-64">
        <p className="text-zinc-500">Loading...</p>
      </div>
    );
  }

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
            <Sparkles className="w-5 h-5 text-emerald-400" />
            Review Clips
          </h1>
          <p className="text-sm text-zinc-500 mt-0.5">
            {highlights.length} highlights found — select the ones to render
          </p>
        </div>
        <div className="flex items-center gap-2">
          <button
            onClick={toggleAll}
            className="text-xs text-zinc-500 hover:text-zinc-300 px-3 py-1.5 rounded-lg border border-zinc-800 hover:border-zinc-700 transition-colors"
          >
            {selected.size === highlights.length ? "Deselect All" : "Select All"}
          </button>
        </div>
      </div>

      {!!error && (
        <ErrorAlert error={error} onDismiss={() => setError(null)} />
      )}

      {captionStyle && (
        <CaptionStyleEditor style={captionStyle} onChange={handleCaptionStyleChange} />
      )}

      <RenderProgressDialog
        open={renderDialogOpen}
        progress={progress}
        logEntries={logEntries}
        clipCount={selected.size}
        renderedCount={renderedCount}
        onClose={() => { setRenderDialogOpen(false); clearLog(); }}
        onViewOutput={() => { setRenderDialogOpen(false); clearLog(); navigate(`/project/${id}/output`); }}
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
        <div className="sticky bottom-6 bg-zinc-900/95 backdrop-blur-sm border border-zinc-700 rounded-xl p-4 flex items-center justify-between shadow-2xl">
          <div className="flex items-center gap-2 text-sm text-zinc-300">
            <Film className="w-4 h-4 text-blue-400" />
            <span>
              <strong>{selected.size}</strong> clip{selected.size > 1 ? "s" : ""} selected
            </span>
          </div>
          <button
            onClick={handleRender}
            disabled={rendering}
            className="bg-gradient-to-r from-blue-600 to-cyan-500 hover:from-blue-500 hover:to-cyan-400 text-white rounded-lg px-6 py-2 text-sm font-medium disabled:opacity-50 transition-all flex items-center gap-2"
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
