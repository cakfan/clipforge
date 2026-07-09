import { Sparkles, Clock, CheckSquare, Square, Zap, Eye, Subtitles } from "lucide-react";
import type { Highlight } from "../types";

interface HighlightCardProps {
  highlight: Highlight;
  index: number;
  selected: boolean;
  onToggle: () => void;
  onPreview: () => void;
  mode: "Fast" | "Accurate";
  onModeChange: (mode: "Fast" | "Accurate") => void;
  captionEnabled: boolean;
  onCaptionToggle: () => void;
}

function fmtTime(secs: number) {
  const m = Math.floor(secs / 60);
  const s = Math.floor(secs % 60);
  return `${m}:${s.toString().padStart(2, "0")}`;
}

export default function HighlightCard({
  highlight,
  selected,
  onToggle,
  onPreview,
  mode,
  onModeChange,
  captionEnabled,
  onCaptionToggle,
}: HighlightCardProps) {
  const scoreColor =
    highlight.score >= 8
      ? "text-emerald-400 border-emerald-500/30 bg-emerald-500/10"
      : highlight.score >= 6
        ? "text-amber-400 border-amber-500/30 bg-amber-500/10"
        : "text-zinc-400 border-zinc-600/30 bg-zinc-700/30";

  return (
    <div
      className={`rounded-lg border transition-all ${
        selected
          ? "border-blue-500/50 bg-blue-500/5 ring-1 ring-blue-500/20"
          : "border-zinc-800 bg-zinc-900 hover:border-zinc-700"
      }`}
    >
      <div className="p-3 space-y-3">
        <div className="flex items-start gap-3">
          <button
            onClick={onToggle}
            className="mt-0.5 text-zinc-500 hover:text-blue-400 transition-colors shrink-0"
          >
            {selected ? <CheckSquare className="w-5 h-5 text-blue-400" /> : <Square className="w-5 h-5" />}
          </button>

          <div className="flex-1 min-w-0">
            <div className="flex items-center gap-2 mb-1">
              <span className={`text-xs font-mono px-1.5 py-0.5 rounded ${scoreColor}`}>
                <Sparkles className="w-3 h-3 inline mr-0.5 -mt-0.5" />
                {highlight.score.toFixed(1)}
              </span>
              <span className="text-xs text-zinc-500 flex items-center gap-1">
                <Clock className="w-3 h-3" />
                {fmtTime(highlight.start)} – {fmtTime(highlight.end)}
              </span>
              <span className="text-xs text-zinc-600">|</span>
              <span className="text-xs text-zinc-500">
                {(highlight.end - highlight.start).toFixed(0)}s
              </span>
            </div>
            <p className="text-sm text-zinc-300 line-clamp-2">{highlight.reason}</p>
          </div>
        </div>

        <div className="flex items-center gap-2 justify-between pl-8">
          <div className="flex items-center gap-2">
            <span className="text-xs text-zinc-500">Render:</span>
            <button
              onClick={() => onModeChange("Fast")}
              className={`text-xs px-2 py-0.5 rounded transition-colors ${
                mode === "Fast"
                  ? "bg-blue-600/20 text-blue-400 border border-blue-500/30"
                  : "text-zinc-500 hover:text-zinc-300 border border-transparent"
              }`}
            >
              Fast
            </button>
            <button
              onClick={() => onModeChange("Accurate")}
              className={`text-xs px-2 py-0.5 rounded transition-colors ${
                mode === "Accurate"
                  ? "bg-blue-600/20 text-blue-400 border border-blue-500/30"
                  : "text-zinc-500 hover:text-zinc-300 border border-transparent"
              }`}
            >
              <Zap className="w-3 h-3 inline mr-0.5 -mt-0.5" />
              Accurate
            </button>
            <div className="w-px h-4 bg-zinc-800" />
            <button
              onClick={onCaptionToggle}
              className={`text-xs px-2 py-0.5 rounded transition-colors flex items-center gap-1 ${
                captionEnabled
                  ? "bg-cyan-600/20 text-cyan-400 border border-cyan-500/30"
                  : "text-zinc-500 hover:text-zinc-300 border border-transparent"
              }`}
            >
              <Subtitles className="w-3 h-3" />
              CC
            </button>
          </div>
          <button
            onClick={onPreview}
            className="text-xs text-zinc-400 hover:text-zinc-200 flex items-center gap-1 transition-colors"
          >
            <Eye className="w-3 h-3" />
            Preview
          </button>
        </div>
      </div>
    </div>
  );
}
