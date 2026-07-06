import { Loader2 } from "lucide-react";

interface ProgressBarProps {
  stage: string;
  progress: number;
  message: string;
}

export default function ProgressBar({ stage, progress, message }: ProgressBarProps) {
  return (
    <div className="bg-zinc-900 rounded-lg p-4 border border-zinc-800 space-y-2">
      <div className="flex items-center justify-between">
        <span className="text-sm text-zinc-400 uppercase tracking-wide flex items-center gap-2">
          <Loader2 className="w-4 h-4 animate-spin" />
          {stage}
        </span>
        <span className="text-sm text-zinc-500">{Math.round(progress * 100)}%</span>
      </div>
      <div className="w-full bg-zinc-800 rounded-full h-2 overflow-hidden">
        <div
          className="bg-gradient-to-r from-blue-500 to-cyan-400 h-2 rounded-full transition-all duration-300"
          style={{ width: `${Math.max(0, Math.min(100, progress * 100))}%` }}
        />
      </div>
      <p className="text-xs text-zinc-500">{message}</p>
    </div>
  );
}
