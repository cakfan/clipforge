import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { AlertTriangle, ArrowRight, X } from "lucide-react";
import { listIncompleteProjects } from "../lib/api";
import type { Project } from "../types";

export default function ResumeDialog() {
  const [incomplete, setIncomplete] = useState<Project[]>([]);
  const navigate = useNavigate();

  useEffect(() => {
    listIncompleteProjects()
      .then(setIncomplete)
      .catch(() => {});
  }, []);

  if (incomplete.length === 0) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm">
      <div className="bg-zinc-900 border border-zinc-700 rounded-xl shadow-2xl max-w-md w-full mx-4 overflow-hidden">
        <div className="flex items-center justify-between px-5 py-4 border-b border-zinc-800">
          <h2 className="text-sm font-semibold text-zinc-100 flex items-center gap-2">
            <AlertTriangle className="w-4 h-4 text-amber-400" />
            Incomplete Jobs Found
          </h2>
          <button
            onClick={() => setIncomplete([])}
            className="text-zinc-500 hover:text-zinc-300 transition-colors"
          >
            <X className="w-4 h-4" />
          </button>
        </div>
        <div className="p-4 space-y-3">
          <p className="text-sm text-zinc-400">
            The following projects were interrupted. Would you like to continue where you left off?
          </p>
          {incomplete.map((p) => (
            <div
              key={p.id}
              className="flex items-center justify-between bg-zinc-800/50 rounded-lg px-3 py-2.5"
            >
              <div className="min-w-0 flex-1">
                <p className="text-sm font-medium text-zinc-200 truncate">{p.name}</p>
                <p className="text-xs text-zinc-500 mt-0.5">
                  Status: {typeof p.status === "string" ? p.status : "Interrupted"}
                </p>
              </div>
              <button
                onClick={() => {
                  setIncomplete([]);
                  navigate(`/project/${p.id}`);
                }}
                className="ml-3 bg-blue-600 hover:bg-blue-500 text-white rounded-lg px-3 py-1.5 text-xs font-medium transition-colors flex items-center gap-1 shrink-0"
              >
                Open
                <ArrowRight className="w-3 h-3" />
              </button>
            </div>
          ))}
        </div>
        <div className="px-4 py-3 bg-zinc-800/30 border-t border-zinc-800">
          <button
            onClick={() => setIncomplete([])}
            className="text-xs text-zinc-500 hover:text-zinc-300 transition-colors"
          >
            Dismiss
          </button>
        </div>
      </div>
    </div>
  );
}
