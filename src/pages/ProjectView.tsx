import { useEffect, useState } from "react";
import { useParams, useNavigate } from "react-router-dom";
import {
  ArrowRight,
  Brain,
  Download,
  FileText,
  Wand2,
  Film,
  ChevronDown,
  ChevronUp,
  CheckCircle2,
} from "lucide-react";
import { getProject, transcribeWithWhisper, analyzeHighlights } from "../lib/api";
import { useProjectStore } from "../stores/projectStore";
import ProgressBar from "../components/ProgressBar";
import StatusBadge from "../components/StatusBadge";
import EmptyState from "../components/EmptyState";
import type { Highlight } from "../types";

const STEPS = [
  { key: "downloaded", label: "Source", icon: Download },
  { key: "transcribed", label: "Transcript", icon: FileText },
  { key: "analyzed", label: "Highlights", icon: Brain },
  { key: "rendered", label: "Render", icon: Film },
];

const stepOrder = ["Pending", "Downloading", "Downloaded", "Transcribing", "Transcribed", "Analyzing", "Analyzed", "Rendering", "Rendered"];

function getStepIndex(status: string): number {
  const idx = stepOrder.indexOf(status);
  return idx >= 0 ? idx : 0;
}

export default function ProjectView() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const { currentProject, setCurrentProject, progress } = useProjectStore();
  const [whisperKey, setWhisperKey] = useState("");
  const [openaiKey, setOpenaiKey] = useState("");
  const [transcriptOpen, setTranscriptOpen] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (id) {
      getProject(id).then(setCurrentProject).catch((e) => setError(String(e)));
    }
  }, [id]);

  const statusStr =
    currentProject && (typeof currentProject.status === "string"
      ? currentProject.status
      : "Error");
  const currentStepIndex = getStepIndex(statusStr || "Pending");
  const hasTranscript = currentProject?.transcript && currentProject.transcript.segments.length > 0;
  const hasHighlights = currentProject?.highlights && currentProject.highlights.length > 0;

  async function handleTranscribe() {
    if (!id || !whisperKey.trim()) return;
    setError(null);
    try {
      await transcribeWithWhisper(id, whisperKey);
      const updated = await getProject(id);
      setCurrentProject(updated);
    } catch (err) {
      setError(String(err));
    }
  }

  async function handleAnalyze() {
    if (!id || !openaiKey.trim()) return;
    setError(null);
    try {
      await analyzeHighlights(id, { provider: "openai", api_key: openaiKey });
      const updated = await getProject(id);
      setCurrentProject(updated);
    } catch (err) {
      setError(String(err));
    }
  }

  if (!currentProject) {
    return (
      <div className="flex items-center justify-center h-64">
        <p className="text-zinc-500">Loading project...</p>
      </div>
    );
  }

  return (
    <div className="max-w-4xl mx-auto space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-xl font-bold text-zinc-100">{currentProject.name}</h1>
          <div className="flex items-center gap-2 mt-1">
            <StatusBadge status={currentProject.status} />
            {currentProject.source_url && (
              <span className="text-xs text-zinc-500 truncate max-w-[300px]">
                {currentProject.source_url}
              </span>
            )}
          </div>
        </div>
      </div>

      {error && (
        <div className="bg-red-900/40 border border-red-800/50 rounded-lg p-3 text-sm text-red-300">
          {error}
        </div>
      )}

      <div className="flex items-center gap-2 text-xs">
        {STEPS.map((step, i) => {
          const stepIdx = stepOrder.indexOf(step.key.charAt(0).toUpperCase() + step.key.slice(1));
          const completed = currentStepIndex > stepIdx;
          const active = currentStepIndex === stepIdx;
          return (
            <div key={step.key} className="flex items-center gap-2">
              {i > 0 && <div className="w-4 h-px bg-zinc-700" />}
              <div
                className={`flex items-center gap-1.5 px-2.5 py-1.5 rounded-full text-xs font-medium transition-colors ${
                  completed
                    ? "bg-emerald-600/20 text-emerald-400"
                    : active
                      ? "bg-blue-600/20 text-blue-400"
                      : "bg-zinc-800 text-zinc-500"
                }`}
              >
                {completed ? (
                  <CheckCircle2 className="w-3 h-3" />
                ) : (
                  <step.icon className="w-3 h-3" />
                )}
                {step.label}
              </div>
            </div>
          );
        })}
      </div>

      {progress && <ProgressBar {...progress} />}

      {statusStr && ["Downloading", "Pending"].includes(statusStr) && (
        <div className="bg-zinc-900 rounded-xl p-5 border border-zinc-800">
          <p className="text-sm text-zinc-400">
            {statusStr === "Pending" ? "Waiting to start..." : "Downloading video..."}
          </p>
        </div>
      )}

      {(statusStr === "Downloaded" || statusStr === "Downloading") && !hasTranscript && (
        <div className="bg-zinc-900 rounded-xl p-5 border border-zinc-800 space-y-3">
          <div className="flex items-center gap-2 text-zinc-400">
            <FileText className="w-4 h-4 text-amber-400" />
            <h2 className="text-sm font-medium uppercase tracking-wide">Transcribe</h2>
          </div>
          <p className="text-xs text-zinc-500">Generate transcript using Whisper API</p>
          <input
            className="w-full bg-zinc-800 border border-zinc-700 rounded-lg px-3 py-2 text-sm placeholder-zinc-500 focus:outline-none focus:ring-2 focus:ring-amber-500/50 transition-all"
            type="password"
            placeholder="Whisper API Key..."
            value={whisperKey}
            onChange={(e) => setWhisperKey(e.target.value)}
          />
          <button
            className="bg-amber-600 hover:bg-amber-500 text-white rounded-lg px-4 py-2 text-sm font-medium disabled:opacity-50 transition-colors flex items-center gap-2"
            disabled={!whisperKey.trim() || progress?.stage === "transcribe"}
            onClick={handleTranscribe}
          >
            {progress?.stage === "transcribe" ? "Transcribing..." : "Transcribe"}
          </button>
        </div>
      )}

      {hasTranscript && (
        <div className="bg-zinc-900 rounded-xl border border-zinc-800">
          <button
            onClick={() => setTranscriptOpen(!transcriptOpen)}
            className="w-full flex items-center justify-between px-5 py-3 text-sm"
          >
            <span className="flex items-center gap-2 text-zinc-400">
              <FileText className="w-4 h-4 text-amber-400" />
              <span className="font-medium uppercase tracking-wide">Transcript</span>
              <span className="text-zinc-600 normal-case">
                ({currentProject!.transcript!.segments.length} segments)
              </span>
            </span>
            {transcriptOpen ? (
              <ChevronUp className="w-4 h-4 text-zinc-500" />
            ) : (
              <ChevronDown className="w-4 h-4 text-zinc-500" />
            )}
          </button>
          {transcriptOpen && (
            <div className="px-5 pb-3 max-h-48 overflow-y-auto space-y-1 text-sm text-zinc-300">
              {currentProject!.transcript!.segments.map((seg, i) => (
                <p key={i}>
                  <span className="text-zinc-500 font-mono text-xs">
                    [{Math.floor(seg.start / 60)}:{String(Math.floor(seg.start % 60)).padStart(2, "0")}]
                  </span>{" "}
                  {seg.text}
                </p>
              ))}
            </div>
          )}
        </div>
      )}

      {(statusStr === "Transcribed" || statusStr === "Transcribing" || hasTranscript) && !hasHighlights && (
        <div className="bg-zinc-900 rounded-xl p-5 border border-zinc-800 space-y-3">
          <div className="flex items-center gap-2 text-zinc-400">
            <Brain className="w-4 h-4 text-emerald-400" />
            <h2 className="text-sm font-medium uppercase tracking-wide">AI Highlight Detection</h2>
          </div>
          <p className="text-xs text-zinc-500">
            Analyze transcript to find the most engaging moments for clips
          </p>
          <input
            className="w-full bg-zinc-800 border border-zinc-700 rounded-lg px-3 py-2 text-sm placeholder-zinc-500 focus:outline-none focus:ring-2 focus:ring-emerald-500/50 transition-all"
            type="password"
            placeholder="OpenAI API Key..."
            value={openaiKey}
            onChange={(e) => setOpenaiKey(e.target.value)}
          />
          <button
            className="bg-emerald-600 hover:bg-emerald-500 text-white rounded-lg px-4 py-2 text-sm font-medium disabled:opacity-50 transition-colors flex items-center gap-2"
            disabled={!openaiKey.trim() || progress?.stage === "analyze"}
            onClick={handleAnalyze}
          >
            <Wand2 className="w-4 h-4" />
            {progress?.stage === "analyze" ? "Analyzing..." : "Analyze Highlights"}
          </button>
        </div>
      )}

      {hasHighlights && (
        <div className="bg-zinc-900 rounded-xl border border-zinc-800">
          <div className="px-5 py-3 border-b border-zinc-800 flex items-center justify-between">
            <h2 className="text-sm font-medium text-zinc-400 uppercase tracking-wide flex items-center gap-2">
              <Brain className="w-4 h-4 text-emerald-400" />
              Highlights ({currentProject!.highlights!.length})
            </h2>
            <button
              onClick={() => navigate(`/project/${id}/clips`)}
              className="text-xs bg-blue-600 hover:bg-blue-500 text-white rounded-lg px-3 py-1.5 font-medium transition-colors flex items-center gap-1.5"
            >
              Review & Render
              <ArrowRight className="w-3 h-3" />
            </button>
          </div>
          <div className="divide-y divide-zinc-800">
            {(currentProject!.highlights! as Highlight[])
              .sort((a, b) => b.score - a.score)
              .slice(0, 5)
              .map((h, i) => (
                <div key={i} className="flex items-start gap-3 px-5 py-3">
                  <span className="text-xs font-mono text-zinc-500 mt-0.5 shrink-0 w-16">
                    {Math.floor(h.start / 60)}:{String(Math.floor(h.start % 60)).padStart(2, "0")} —{" "}
                    {Math.floor(h.end / 60)}:{String(Math.floor(h.end % 60)).padStart(2, "0")}
                  </span>
                  <p className="text-sm text-zinc-300 flex-1 min-w-0 line-clamp-2">{h.reason}</p>
                  <span className="text-xs font-mono shrink-0 px-2 py-0.5 rounded bg-zinc-800 text-zinc-400">
                    {h.score.toFixed(1)}
                  </span>
                </div>
              ))}
          </div>
        </div>
      )}

      {currentProject.clips.length > 0 && currentProject.clips.some((c) => c.rendered_path) && (
        <div className="bg-zinc-900 rounded-xl p-5 border border-zinc-800">
          <div className="flex items-center justify-between">
            <h2 className="text-sm font-medium text-zinc-400 uppercase tracking-wide flex items-center gap-2">
              <Film className="w-4 h-4 text-blue-400" />
              Rendered Clips
            </h2>
            <button
              onClick={() => navigate(`/project/${id}/output`)}
              className="text-xs bg-blue-600 hover:bg-blue-500 text-white rounded-lg px-3 py-1.5 font-medium transition-colors"
            >
              View Output
            </button>
          </div>
          <p className="text-xs text-zinc-500 mt-2">
            {currentProject.clips.filter((c) => c.rendered_path).length} of{" "}
            {currentProject.clips.length} clips rendered
          </p>
        </div>
      )}

      {!hasTranscript && !hasHighlights && statusStr === "Downloaded" && (
        <EmptyState
          icon={FileText}
          title="Ready for transcription"
          description="Enter your Whisper API key above to generate a transcript of the video."
        />
      )}
    </div>
  );
}
