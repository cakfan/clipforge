import { useEffect, useRef } from "react";
import { X, CheckCircle2, FileVideo } from "lucide-react";
import ProgressBar from "./ProgressBar";
import type { LogEntry } from "../stores/projectStore";

interface RenderProgressDialogProps {
  open: boolean;
  progress: { stage: string; progress: number; message: string } | null;
  logEntries: LogEntry[];
  clipCount: number;
  renderedCount: number;
  onClose: () => void;
  onViewOutput: () => void;
}

export default function RenderProgressDialog({
  open,
  progress,
  logEntries,
  clipCount,
  renderedCount,
  onClose,
  onViewOutput,
}: RenderProgressDialogProps) {
  const bottomRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (open) {
      bottomRef.current?.scrollIntoView({ behavior: "smooth" });
    }
  }, [logEntries.length, open]);

  if (!open) return null;

  const done = renderedCount >= clipCount && clipCount > 0;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm">
      <div className="bg-zinc-900 rounded-xl border border-zinc-700 shadow-2xl w-full max-w-lg mx-4 flex flex-col max-h-[80vh]">
        <div className="flex items-center justify-between px-4 py-3 border-b border-zinc-800 shrink-0">
          <h3 className="text-sm font-medium text-zinc-200 flex items-center gap-2">
            {done ? (
              <CheckCircle2 className="w-4 h-4 text-emerald-400" />
            ) : (
              <FileVideo className="w-4 h-4 text-blue-400" />
            )}
            {done ? "Render Complete" : "Rendering Clips..."}
          </h3>
          <button
            onClick={onClose}
            className="text-zinc-500 hover:text-zinc-200 transition-colors"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        <div className="px-4 py-3 border-b border-zinc-800 shrink-0">
          {progress && <ProgressBar {...progress} />}
          {!progress && done && (
            <p className="text-sm text-emerald-400">
              {renderedCount} clip{renderedCount > 1 ? "s" : ""} rendered successfully.
            </p>
          )}
        </div>

        {logEntries.length > 0 && (
          <div className="flex-1 overflow-y-auto p-3 font-mono text-[11px] leading-relaxed min-h-0">
            {logEntries.map((entry, i) => (
              <div key={i} className="hover:bg-zinc-800/50 rounded px-1 py-0.5">
                <span className="text-zinc-600">[{entry.time}]</span>{" "}
                <span className="text-zinc-400">{entry.message}</span>
              </div>
            ))}
            <div ref={bottomRef} />
          </div>
        )}

        <div className="flex items-center justify-end gap-2 px-4 py-3 border-t border-zinc-800 shrink-0">
          <button
            onClick={onClose}
            className="px-3 py-1.5 text-xs font-medium text-zinc-400 hover:text-zinc-200 transition-colors"
          >
            Close
          </button>
          {done && (
            <button
              onClick={onViewOutput}
              className="px-3 py-1.5 text-xs font-medium bg-blue-600 hover:bg-blue-500 text-white rounded-lg transition-colors"
            >
              View Output
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
