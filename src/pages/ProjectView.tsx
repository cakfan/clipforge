import { useEffect, useRef, useState } from "react";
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
  Lock,
  X,
  RefreshCw,
} from "lucide-react";
import {
  getProject,
  transcribeWithWhisper,
  analyzeHighlights,
  listModels,
  saveApiKey,
  hasApiKey,
  deleteApiKey,
  getVideoUrl,
} from "../lib/api";
import { useProjectStore } from "../stores/projectStore";
import ProgressBar from "../components/ProgressBar";
import ProgressLog from "../components/ProgressLog";
import type { LogEntry } from "../components/ProgressLog";
import StatusBadge from "../components/StatusBadge";
import EmptyState from "../components/EmptyState";
import ErrorAlert from "../components/ErrorAlert";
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
  const [providerKey, setProviderKey] = useState("");
  const [providerSaved, setProviderSaved] = useState<Record<string, boolean>>({});
  const [selectedProvider, setSelectedProvider] = useState("openai");
  const [transcriptOpen, setTranscriptOpen] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const [isAnalyzing, setIsAnalyzing] = useState(false);
  const [models, setModels] = useState<Record<string, Array<{ id: string; is_free: boolean }>>>({});
  const [selectedModel, setSelectedModel] = useState<Record<string, string>>({});
  const [modelsLoading, setModelsLoading] = useState<Record<string, boolean>>({});
  const [modelError, setModelError] = useState<Record<string, string>>({});
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [logOpen, setLogOpen] = useState(false);
  const t0 = useRef(Date.now());

  useEffect(() => {
    if (!progress) {
      t0.current = Date.now();
      return;
    }
    if (progress.stage !== "transcribe") return;
    const elapsed = ((Date.now() - t0.current) / 1000).toFixed(1);
    const sec = String(Math.floor(Number(elapsed))).padStart(2, "0");
    setLogs((prev) => {
      if (prev.length > 0 && prev[prev.length - 1].message === progress.message) return prev;
      return [...prev, { time: `00:${sec}`, message: progress.message }];
    });
    if (progress.progress >= 1) {
      setLogs((prev) => {
        if (prev.length > 0 && prev[prev.length - 1].message === "Done") return prev;
        return [...prev, { time: `00:${sec}`, message: "Done" }];
      });
    }
  }, [progress]);

  useEffect(() => {
    if (id) {
      getProject(id).then(setCurrentProject).catch((e) => setError(e));
    }
  }, [id]);

  useEffect(() => {
    async function checkKeys() {
      const saved: Record<string, boolean> = {};
      for (const p of ["openai", "gemini", "openrouter"]) {
        saved[p] = await hasApiKey(p).catch(() => false);
      }
      setProviderSaved(saved);
      if (saved.openai) setSelectedProvider("openai");
      else if (saved.gemini) setSelectedProvider("gemini");
      else if (saved.openrouter) setSelectedProvider("openrouter");
    }
    checkKeys();
  }, []);

  useEffect(() => {
    if (!providerSaved[selectedProvider]) return;
    if (models[selectedProvider] && models[selectedProvider].length > 0) return;
    setModelsLoading((prev) => ({ ...prev, [selectedProvider]: true }));
    listModels(selectedProvider)
      .then((list) => {
        setModels((prev) => ({ ...prev, [selectedProvider]: list }));
        setModelError((prev) => ({ ...prev, [selectedProvider]: "" }));
        if (list.length > 0 && !selectedModel[selectedProvider]) {
          const firstReliable = list.find((m) => !m.id.includes(":free")) ?? list[0];
          setSelectedModel((prev) => ({ ...prev, [selectedProvider]: firstReliable.id }));
        }
      })
      .catch((e: unknown) => {
        setModels((prev) => ({ ...prev, [selectedProvider]: [] }));
        setModelError((prev) => ({ ...prev, [selectedProvider]: String(e) }));
      })
      .finally(() => {
        setModelsLoading((prev) => ({ ...prev, [selectedProvider]: false }));
      });
  }, [selectedProvider, providerSaved]);

  const statusRaw = currentProject?.status;
  const statusStr = (() => {
    if (!currentProject || !statusRaw) return "Pending";
    if (typeof statusRaw === "string") return statusRaw;
    if ("InProgress" in statusRaw) {
      const step = (statusRaw as { InProgress: string }).InProgress;
      if (step.startsWith("downloading")) return "Downloading";
      if (step.startsWith("transcribing")) return "Transcribing";
      if (step.startsWith("analyzing")) return "Analyzing";
      if (step.startsWith("rendering")) return "Rendering";
      return "Rendering";
    }
    return "Error";
  })();
  const currentStepIndex = getStepIndex(statusStr || "Pending");
  const hasTranscript = currentProject?.transcript && currentProject.transcript.segments.length > 0;
  const hasHighlights = currentProject?.highlights && currentProject.highlights.length > 0;

  async function handleTranscribe(skipVtt?: boolean) {
    if (!id) return;
    setError(null);
    try {
      await transcribeWithWhisper(id, undefined, undefined, skipVtt);
      const updated = await getProject(id);
      setCurrentProject(updated);
    } catch (err) {
      setError(err);
    }
  }

  async function handleAnalyze() {
    if (!id || isAnalyzing) return;
    if (!providerSaved[selectedProvider] && !providerKey.trim()) return;
    setIsAnalyzing(true);
    setError(null);
    try {
      if (!providerSaved[selectedProvider] && providerKey.trim()) {
        await saveApiKey(selectedProvider, providerKey);
        setProviderSaved((prev) => ({ ...prev, [selectedProvider]: true }));
        setProviderKey("");
      }
      const model = selectedModel[selectedProvider];
      await analyzeHighlights(id, { provider: selectedProvider, model: model || undefined });
      const updated = await getProject(id);
      setCurrentProject(updated);
    } catch (err) {
      setError(err);
    } finally {
      setIsAnalyzing(false);
    }
  }

  async function handleDeleteKey(provider: string) {
    try {
      await deleteApiKey(provider);
      setProviderSaved((prev) => ({ ...prev, [provider]: false }));
      setProviderKey("");
    } catch (e) {
      setError(e);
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

      {!!error && (
        <ErrorAlert error={error} onDismiss={() => setError(null)} />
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

      {(progress || logs.length > 0) && (
        <div className="space-y-2">
          {progress && <ProgressBar {...progress} />}
          {logs.length > 0 && (
            <button
              onClick={() => setLogOpen(true)}
              className="text-xs text-zinc-500 hover:text-zinc-300 flex items-center gap-1.5 transition-colors"
            >
              <FileText className="w-3 h-3" />
              View transcription log ({logs.length} entries)
            </button>
          )}
        </div>
      )}

      {logOpen && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/80 backdrop-blur-sm"
          onClick={(e) => { if (e.target === e.currentTarget) setLogOpen(false); }}
        >
          <div className="bg-zinc-900 rounded-xl border border-zinc-700 shadow-2xl w-full max-w-2xl mx-4 max-h-[80vh] flex flex-col">
            <div className="flex items-center justify-between px-4 py-3 border-b border-zinc-800 shrink-0">
              <h3 className="text-sm font-medium text-zinc-200">Transcription Log</h3>
              <button
                onClick={() => setLogOpen(false)}
                className="text-zinc-500 hover:text-zinc-200 transition-colors"
              >
                <X className="w-5 h-5" />
              </button>
            </div>
            <ProgressLog entries={logs} maxHeight="max-h-[60vh]" />
          </div>
        </div>
      )}

      {currentProject.source_path && (
        <div className="bg-zinc-900 rounded-xl border border-zinc-800 overflow-hidden">
          <video
            controls
            className="w-full max-h-[50vh] bg-black"
            preload="metadata"
          >
            <source src={getVideoUrl(currentProject.source_path)} type="video/mp4" />
            Your browser does not support video playback.
          </video>
        </div>
      )}

      {statusStr && ["Downloading", "Pending"].includes(statusStr) && (
        <div className="bg-zinc-900 rounded-xl p-5 border border-zinc-800">
          <p className="text-sm text-zinc-400">
            {statusStr === "Pending" ? "Waiting to start..." : "Downloading video..."}
          </p>
        </div>
      )}

      {(statusStr === "Downloaded" || statusStr === "Downloading" || statusStr === "Transcribing") && !hasTranscript && (
        <div className="bg-zinc-900 rounded-xl p-5 border border-zinc-800 space-y-3">
          <div className="flex items-center gap-2 text-zinc-400">
            <FileText className="w-4 h-4 text-amber-400" />
            <h2 className="text-sm font-medium uppercase tracking-wide">Transcribe</h2>
          </div>
          <p className="text-xs text-zinc-500">
            Get transcript from YouTube auto captions — no API key needed, instant
          </p>
          <button
            className="bg-amber-600 hover:bg-amber-500 text-white rounded-lg px-4 py-2 text-sm font-medium disabled:opacity-50 transition-colors flex items-center gap-2"
            disabled={progress?.stage === "transcribe"}
            onClick={() => handleTranscribe()}
          >
            {progress?.stage === "transcribe" ? "Loading captions..." : "Get Transcript"}
          </button>
        </div>
      )}

      {hasTranscript && (
        <div className="bg-zinc-900 rounded-xl border border-zinc-800">
          <div className="w-full flex items-center justify-between px-5 py-3 text-sm">
            <span className="flex items-center gap-2 text-zinc-400">
              <FileText className="w-4 h-4 text-amber-400" />
              <span className="font-medium uppercase tracking-wide">Transcript</span>
              <span className="text-zinc-600 normal-case">
                ({currentProject!.transcript!.segments.length} segments
                {currentProject!.transcript!.source === "youtube-captions" && (
                  <> · <span className="text-sky-400">YouTube captions</span></>
                )}
                )
              </span>
            </span>
            <span className="flex items-center gap-2">
              <button
                onClick={(e) => { e.stopPropagation(); handleTranscribe(true); }}
                disabled={progress?.stage === "transcribe"}
                className="flex items-center gap-1.5 text-xs font-medium px-2.5 py-1 rounded-lg border border-amber-700/50 text-amber-400 hover:bg-amber-500/10 hover:border-amber-600 disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
              >
                <RefreshCw className={`w-3 h-3 ${progress?.stage === "transcribe" ? "animate-spin" : ""}`} />
                {progress?.stage === "transcribe" ? "Transcribing..." : "Re-transcribe"}
              </button>
              <button
                onClick={() => setTranscriptOpen(!transcriptOpen)}
                className="p-0.5"
              >
                {transcriptOpen ? (
                  <ChevronUp className="w-4 h-4 text-zinc-500" />
                ) : (
                  <ChevronDown className="w-4 h-4 text-zinc-500" />
                )}
              </button>
            </span>
          </div>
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

      {(statusStr === "Transcribed" || statusStr === "Transcribing" || hasTranscript) && (
        <div className="bg-zinc-900 rounded-xl p-5 border border-zinc-800 space-y-3">
          <div className="flex items-center gap-2 text-zinc-400">
            <Brain className="w-4 h-4 text-emerald-400" />
            <h2 className="text-sm font-medium uppercase tracking-wide">AI Highlight Detection</h2>
          </div>
          <p className="text-xs text-zinc-500">
            Analyze transcript to find the most engaging moments for clips
          </p>

          <div className="flex gap-2 flex-wrap">
            {["openai", "gemini", "openrouter"].map((p) => (
              <button
                key={p}
                onClick={() => setSelectedProvider(p)}
                className={`text-xs font-medium px-3 py-1.5 rounded-lg transition-colors ${
                  selectedProvider === p
                    ? "bg-emerald-600/20 text-emerald-400 border border-emerald-600/30"
                    : "bg-zinc-800 text-zinc-400 border border-zinc-700 hover:border-zinc-600"
                }`}
              >
                {p === "openai" ? "OpenAI" : p === "gemini" ? "Gemini" : "OpenRouter"}
              </button>
            ))}
          </div>

          {providerSaved[selectedProvider] ? (
            <div className="flex items-center justify-between bg-zinc-800/50 rounded-lg px-3 py-2">
              <span className="flex items-center gap-2 text-sm text-zinc-400">
                <Lock className="w-3.5 h-3.5 text-emerald-400" />
                {selectedProvider === "openai" ? "OpenAI" : selectedProvider === "gemini" ? "Gemini" : "OpenRouter"} API key saved securely
              </span>
              <button
                onClick={() => handleDeleteKey(selectedProvider)}
                className="text-xs text-zinc-500 hover:text-red-400 transition-colors"
              >
                Remove
              </button>
            </div>
          ) : (
            <input
              className="w-full bg-zinc-800 border border-zinc-700 rounded-lg px-3 py-2 text-sm placeholder-zinc-500 focus:outline-none focus:ring-2 focus:ring-emerald-500/50 transition-all"
              type="password"
              placeholder={
                selectedProvider === "openai"
                  ? "OpenAI API Key (sk-...)"
                  : selectedProvider === "gemini"
                    ? "Gemini API Key (from Google AI Studio)"
                    : "OpenRouter API Key (from openrouter.ai/keys)"
              }
              value={providerKey}
              onChange={(e) => setProviderKey(e.target.value)}
            />
          )}

          {providerSaved[selectedProvider] && (
            <div className="flex items-center gap-2">
              <label className="text-xs text-zinc-500 shrink-0">Model:</label>
              {modelsLoading[selectedProvider] ? (
                <span className="text-xs text-zinc-600">Loading models...</span>
              ) : models[selectedProvider] && models[selectedProvider].length > 0 ? (
                <select
                  className="flex-1 bg-zinc-800 border border-zinc-700 rounded-lg px-3 py-2 text-sm text-zinc-300 focus:outline-none focus:ring-2 focus:ring-emerald-500/50 transition-all"
                  value={selectedModel[selectedProvider] || ""}
                  onChange={(e) =>
                    setSelectedModel((prev) => ({ ...prev, [selectedProvider]: e.target.value }))
                  }
                >
                  {models[selectedProvider].map((m) => (
                    <option key={m.id} value={m.id}>
                      {m.id}{m.is_free ? " 🆓" : ""}
                    </option>
                  ))}
                </select>
              ) : modelError[selectedProvider] ? (
                <span className="text-xs text-red-400">{modelError[selectedProvider]}</span>
              ) : (
                <span className="text-xs text-zinc-600">No models available</span>
              )}
            </div>
          )}

          <button
            className="bg-emerald-600 hover:bg-emerald-500 text-white rounded-lg px-4 py-2 text-sm font-medium disabled:opacity-50 transition-colors flex items-center gap-2"
            disabled={
              (!providerSaved[selectedProvider] && !providerKey.trim()) || isAnalyzing
            }
            onClick={handleAnalyze}
          >
            <Wand2 className="w-4 h-4" />
            {isAnalyzing ? "Analyzing..." : "Analyze Highlights"}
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
          description="Click Transcribe to generate a transcript using whisper.cpp (local, no API key needed)."
        />
      )}
    </div>
  );
}
