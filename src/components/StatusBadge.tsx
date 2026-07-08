import type { ProjectStatus } from "../types";

const colorMap: Record<string, string> = {
  Pending: "bg-zinc-700 text-zinc-300",
  Downloading: "bg-amber-600/20 text-amber-400 border-amber-600/30",
  Downloaded: "bg-blue-600/20 text-blue-400 border-blue-600/30",
  Transcribing: "bg-amber-600/20 text-amber-400 border-amber-600/30",
  Transcribed: "bg-blue-600/20 text-blue-400 border-blue-600/30",
  Analyzing: "bg-amber-600/20 text-amber-400 border-amber-600/30",
  Analyzed: "bg-blue-600/20 text-blue-400 border-blue-600/30",
  Rendering: "bg-amber-600/20 text-amber-400 border-amber-600/30",
  Rendered: "bg-emerald-600/20 text-emerald-400 border-emerald-600/30",
  Ready: "bg-emerald-600/20 text-emerald-400 border-emerald-600/30",
};

interface StatusBadgeProps {
  status: ProjectStatus;
}

export default function StatusBadge({ status }: StatusBadgeProps) {
  const label = typeof status === "string" ? status : "Error";
  const isError = typeof status === "object" && "Error" in status;
  const isInProgress = typeof status === "object" && "InProgress" in status;
  const colors = isError
    ? "bg-red-600/20 text-red-400 border-red-600/30"
    : isInProgress
      ? "bg-purple-600/20 text-purple-400 border-purple-600/30"
      : colorMap[label] || "bg-zinc-700 text-zinc-300";

  return (
    <span
      className={`inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-xs font-medium border ${colors}`}
    >
      <span
        className={`w-1.5 h-1.5 rounded-full ${
          isError
            ? "bg-red-400"
            : isInProgress
              ? "bg-purple-400 animate-pulse"
              : ["Downloading", "Transcribing", "Analyzing", "Rendering"].includes(label)
                ? "bg-amber-400 animate-pulse"
                : ["Downloaded", "Transcribed", "Analyzed"].includes(label)
                  ? "bg-blue-400"
                  : "bg-emerald-400"
        }`}
      />
      {isError
        ? `Error: ${status.Error}`
        : isInProgress
          ? status.InProgress
          : label}
    </span>
  );
}
