import { useEffect, useRef } from "react";

export interface LogEntry {
  time: string;
  message: string;
}

interface ProgressLogProps {
  entries: LogEntry[];
  maxHeight?: string;
  className?: string;
}

export default function ProgressLog({ entries, maxHeight = "max-h-48", className = "" }: ProgressLogProps) {
  const bottomRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [entries.length]);

  if (entries.length === 0) return null;

  return (
    <div className={`bg-black/60 rounded-lg border border-zinc-800 overflow-hidden ${className}`}>
      <div className="px-3 py-1.5 border-b border-zinc-800 flex items-center gap-2">
        <div className="flex gap-1">
          <div className="w-2 h-2 rounded-full bg-red-500/60" />
          <div className="w-2 h-2 rounded-full bg-yellow-500/60" />
          <div className="w-2 h-2 rounded-full bg-green-500/60" />
        </div>
        <span className="text-[10px] text-zinc-600 uppercase tracking-wider font-mono">logs</span>
      </div>
      <div className={`${maxHeight} overflow-y-auto p-2 font-mono text-[11px] leading-relaxed`}>
        {entries.map((entry, i) => (
          <div key={i} className="hover:bg-zinc-900/50 rounded px-1">
            <span className="text-zinc-600">[{entry.time}]</span>{" "}
            <span className="text-zinc-400">{entry.message}</span>
          </div>
        ))}
        <div ref={bottomRef} />
      </div>
    </div>
  );
}
