import { useEffect, useState, useCallback } from "react";
import { useNavigate } from "react-router-dom";
import {
  ListOrdered,
  X,
  RefreshCw,
  Trash2,
  ExternalLink,
  Loader2,
  CheckCircle2,
  AlertCircle,
  Clock,
} from "lucide-react";
import { getQueue, removeJob, clearCompletedJobs, retryFailedJob } from "../lib/api";
import type { QueuedJob, JobStatus } from "../types";

function statusIcon(status: JobStatus) {
  if (status === "Pending") return <Clock className="w-3.5 h-3.5 text-zinc-400" />;
  if (status === "Running") return <Loader2 className="w-3.5 h-3.5 text-blue-400 animate-spin" />;
  if (status === "Completed") return <CheckCircle2 className="w-3.5 h-3.5 text-green-400" />;
  if (typeof status === "object" && "Failed" in status) return <AlertCircle className="w-3.5 h-3.5 text-red-400" />;
  return null;
}

function jobLabel(job: QueuedJob): string {
  if (typeof job.job_type === "string") return job.job_type;
  if (typeof job.job_type === "object" && "RenderClip" in job.job_type) {
    return `Render Clip #${job.job_type.RenderClip}`;
  }
  return "Unknown";
}

function statusText(status: JobStatus): string {
  if (status === "Pending") return "Pending";
  if (status === "Running") return "Running";
  if (status === "Completed") return "Completed";
  if (typeof status === "object" && "Failed" in status) return `Failed: ${status.Failed}`;
  return "Unknown";
}

export default function QueuePanel() {
  const [open, setOpen] = useState(false);
  const [jobs, setJobs] = useState<QueuedJob[]>([]);
  const navigate = useNavigate();

  const fetchQueue = useCallback(async () => {
    try {
      setJobs(await getQueue());
    } catch {
      // silently fail
    }
  }, []);

  useEffect(() => {
    if (!open) return;
    fetchQueue();
    const interval = setInterval(fetchQueue, 3000);
    return () => clearInterval(interval);
  }, [open, fetchQueue]);

  const pendingCount = jobs.filter((j) => j.status === "Pending" || j.status === "Running").length;

  return (
    <>
      <button
        onClick={() => setOpen(!open)}
        className="relative flex items-center gap-2 px-3 py-2 text-xs font-medium text-zinc-400 hover:text-zinc-200 transition-colors rounded-lg hover:bg-zinc-800/50"
      >
        <ListOrdered className="w-4 h-4" />
        Queue
        {pendingCount > 0 && (
          <span className="absolute -top-1 -right-1 bg-blue-500 text-white text-[10px] font-bold rounded-full w-4 h-4 flex items-center justify-center">
            {pendingCount}
          </span>
        )}
      </button>

      {open && (
        <div className="absolute right-0 top-full mt-2 w-80 bg-zinc-900 border border-zinc-700 rounded-xl shadow-2xl z-50 max-h-96 flex flex-col">
          <div className="flex items-center justify-between px-4 py-3 border-b border-zinc-800">
            <h3 className="text-sm font-semibold text-zinc-100">Job Queue</h3>
            <div className="flex items-center gap-1">
              <button
                onClick={fetchQueue}
                className="p-1 text-zinc-500 hover:text-zinc-300 transition-colors"
                title="Refresh"
              >
                <RefreshCw className="w-3.5 h-3.5" />
              </button>
              <button
                onClick={async () => {
                  await clearCompletedJobs();
                  fetchQueue();
                }}
                className="p-1 text-zinc-500 hover:text-zinc-300 transition-colors"
                title="Clear completed"
              >
                <Trash2 className="w-3.5 h-3.5" />
              </button>
              <button
                onClick={() => setOpen(false)}
                className="p-1 text-zinc-500 hover:text-zinc-300 transition-colors"
              >
                <X className="w-3.5 h-3.5" />
              </button>
            </div>
          </div>

          <div className="flex-1 overflow-y-auto p-2 space-y-1">
            {jobs.length === 0 && (
              <p className="text-xs text-zinc-500 text-center py-6">No jobs in queue</p>
            )}
            {jobs.map((job) => (
              <div
                key={job.id}
                className="flex items-center gap-2 px-3 py-2 rounded-lg hover:bg-zinc-800/50 group"
              >
                <span className="shrink-0">{statusIcon(job.status)}</span>
                <div className="flex-1 min-w-0">
                  <p className="text-xs font-medium text-zinc-200 truncate">
                    {jobLabel(job)}
                  </p>
                  <p className="text-[10px] text-zinc-500 truncate">
                    {statusText(job.status)}
                  </p>
                </div>
                <div className="flex items-center gap-0.5 opacity-0 group-hover:opacity-100 transition-opacity">
                  {typeof job.status === "object" && "Failed" in job.status && (
                    <button
                      onClick={async () => {
                        await retryFailedJob(job.id);
                        fetchQueue();
                      }}
                      className="p-1 text-zinc-500 hover:text-blue-400 transition-colors"
                      title="Retry"
                    >
                      <RefreshCw className="w-3 h-3" />
                    </button>
                  )}
                  <button
                    onClick={() => {
                      navigate(`/project/${job.project_id}`);
                      setOpen(false);
                    }}
                    className="p-1 text-zinc-500 hover:text-zinc-300 transition-colors"
                    title="Open project"
                  >
                    <ExternalLink className="w-3 h-3" />
                  </button>
                  <button
                    onClick={async () => {
                      await removeJob(job.id);
                      fetchQueue();
                    }}
                    className="p-1 text-zinc-500 hover:text-red-400 transition-colors"
                    title="Remove"
                  >
                    <X className="w-3 h-3" />
                  </button>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </>
  );
}
