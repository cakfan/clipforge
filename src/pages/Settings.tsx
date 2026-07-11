import { useEffect, useState, useCallback } from "react";
import {
  KeyRound,
  Eye,
  EyeOff,
  Check,
  Trash2,
  Loader2,
  Download,
  Mic,
  FileVideo,
  Monitor,
  AlertCircle,
  ExternalLink,
  RefreshCw,
} from "lucide-react";
import {
  saveApiKey,
  getApiKey,
  checkAllApiKeys,
  deleteApiKey,
  getModelInfo,
  downloadModel,
  getSidecarVersions,
  refreshSidecarVersions,
  installSidecar,
  reinstallSidecar,
  getStorageUsage,
  cleanupTempFiles,
} from "../lib/api";
import Skeleton from "../components/Skeleton";
import { useProjectStore } from "../stores/projectStore";
import { useToastStore } from "../stores/toastStore";
import { formatError } from "../lib/api/errors";
import type { ModelInfo, SidecarVersions, StorageUsage, CleanupResult } from "../types";

interface ProviderInfo {
  id: string;
  name: string;
  description: string;
  docUrl: string;
  comingSoon?: boolean;
}

const PROVIDERS: ProviderInfo[] = [
  {
    id: "openai",
    name: "OpenAI",
    description: "Used for AI highlight detection (GPT-4o-mini).",
    docUrl: "https://platform.openai.com/api-keys",
  },
  {
    id: "anthropic",
    name: "Anthropic Claude",
    description: "Alternative AI provider for highlight analysis.",
    docUrl: "https://console.anthropic.com/keys",
    comingSoon: true,
  },
  {
    id: "gemini",
    name: "Google Gemini",
    description: "Free tier AI provider for highlight analysis (gemini-1.5-flash, 60 req/min).",
    docUrl: "https://aistudio.google.com/apikey",
  },
  {
    id: "openrouter",
    name: "OpenRouter",
    description: "Aggregator API with many free models (Mistral, Llama, etc.). No credit card required.",
    docUrl: "https://openrouter.ai/keys",
  },
  {
    id: "groq",
    name: "Groq (Free)",
    description: "Free AI highlight analysis (Llama 3.3 70B) & Whisper transcription via Groq LPU inference. Fast & no cost.",
    docUrl: "https://console.groq.com/keys",
  },
];

export default function Settings() {
  const [keys, setKeys] = useState<Record<string, string>>({});
  const [saved, setSaved] = useState<Record<string, boolean>>({});
  const [visible, setVisible] = useState<Record<string, boolean>>({});
  const [loading, setLoading] = useState<Record<string, boolean>>({});
  const [dirty, setDirty] = useState<Record<string, boolean>>({});
  const [pageLoading, setPageLoading] = useState(true);
  const addToast = useToastStore((s) => s.addToast);
  const [selectedModel, setSelectedModel] = useState("tiny");
  const [modelInfo, setModelInfo] = useState<ModelInfo | null>(null);
  const [modelDownloading, setModelDownloading] = useState(false);
  const [sidecarVersions, setSidecarVersions] = useState<SidecarVersions | null>(null);
  const [sidecarInstalling, setSidecarInstalling] = useState<string | null>(null);
  const [storageUsage, setStorageUsage] = useState<StorageUsage | null>(null);
  const [cleaningUp, setCleaningUp] = useState(false);
  const [cleanupResult, setCleanupResult] = useState<CleanupResult | null>(null);
  const progress = useProjectStore((s) => s.progress);

  useEffect(() => {
    async function load() {
      const exists: Record<string, boolean> = await checkAllApiKeys().catch(() => ({} as Record<string, boolean>));
      const results: Record<string, string> = {};
      const batch: Promise<void>[] = [];
      for (const p of PROVIDERS) {
        if (exists[p.id]) {
          batch.push(
            getApiKey(p.id).then((key) => { results[p.id] = key ?? ""; })
          );
        } else {
          results[p.id] = "";
        }
      }
      await Promise.all(batch);
      setKeys(results);
      setSaved(exists);
    }
    load();
  }, []);

  useEffect(() => {
    Promise.all([
      getModelInfo(selectedModel).catch(() => null),
      getSidecarVersions().catch(() => null),
      getStorageUsage().catch(() => null),
    ])
      .then(([mi, sv, su]) => {
        if (mi) setModelInfo(mi as ModelInfo);
        if (sv) setSidecarVersions(sv as SidecarVersions);
        if (su) setStorageUsage(su as StorageUsage);
      })
      .finally(() => setPageLoading(false));
  }, []);

  useEffect(() => {
    getModelInfo(selectedModel).then(setModelInfo).catch(() => {});
  }, [selectedModel]);

  const refreshFromCache = useCallback(async () => {
    try {
      const versions = await refreshSidecarVersions();
      setSidecarVersions(versions);
    } catch {
      // ignore
    }
  }, []);

  const handleInstallSidecar = useCallback(async (name: string) => {
    setSidecarInstalling(name);
    try {
      await installSidecar(name);
      await refreshFromCache();
      addToast(`${name} installed successfully.`, "success");
    } catch (err) {
      addToast(formatError(err), "error");
    } finally {
      setSidecarInstalling(null);
    }
  }, [refreshFromCache]);

  const handleReinstallSidecar = useCallback(async (name: string) => {
    setSidecarInstalling(name);
    try {
      await reinstallSidecar(name);
      await refreshFromCache();
      addToast(`${name} updated successfully.`, "success");
    } catch (err) {
      addToast(formatError(err), "error");
    } finally {
      setSidecarInstalling(null);
    }
  }, [refreshFromCache]);

  const handleDownloadModel = useCallback(async () => {
    setModelDownloading(true);
    try {
      await downloadModel(selectedModel);
      setModelInfo((prev) => prev ? { ...prev, exists: true } : null);
      addToast(`${selectedModel} model downloaded successfully.`, "success");
    } catch (err) {
      addToast(formatError(err), "error");
    } finally {
      setModelDownloading(false);
    }
  }, [selectedModel]);

  const handleSave = useCallback(async (providerId: string) => {
    setLoading((prev) => ({ ...prev, [providerId]: true }));
    try {
      const value = keys[providerId]?.trim() ?? "";
      if (!value) {
        addToast("API key cannot be empty.", "error");
        setLoading((prev) => ({ ...prev, [providerId]: false }));
        return;
      }
      await saveApiKey(providerId, value);
      setSaved((prev) => ({ ...prev, [providerId]: true }));
      setDirty((prev) => ({ ...prev, [providerId]: false }));
      addToast(`${providerId.toUpperCase()} API key saved securely.`, "success");
    } catch (err) {
      addToast(formatError(err), "error");
    } finally {
      setLoading((prev) => ({ ...prev, [providerId]: false }));
    }
  }, [keys]);

  const handleDelete = useCallback(async (providerId: string) => {
    setLoading((prev) => ({ ...prev, [providerId]: true }));
    try {
      await deleteApiKey(providerId);
      setKeys((prev) => ({ ...prev, [providerId]: "" }));
      setSaved((prev) => ({ ...prev, [providerId]: false }));
      setDirty((prev) => ({ ...prev, [providerId]: false }));
      addToast(`${providerId.toUpperCase()} API key removed.`, "success");
    } catch (err) {
      addToast(formatError(err), "error");
    } finally {
      setLoading((prev) => ({ ...prev, [providerId]: false }));
    }
  }, []);

  const handleCleanup = useCallback(async () => {
    setCleaningUp(true);
    try {
      const result = await cleanupTempFiles();
      setCleanupResult(result);
      addToast(`Freed ${result.formatted}`, "success");
      getStorageUsage().then(setStorageUsage).catch(() => {});
    } catch (err) {
      addToast(formatError(err), "error");
    } finally {
      setCleaningUp(false);
    }
  }, []);

  if (pageLoading) {
    return (
      <div className="max-w-2xl mx-auto space-y-8">
        <div className="space-y-2">
          <Skeleton.Box className="h-6 w-24" />
          <Skeleton.Box className="h-3.5 w-96" />
        </div>
        <Skeleton.Card />
        <Skeleton.Card />
        {[1, 2, 3, 4, 5].map((i) => (
          <Skeleton.Card key={i} />
        ))}
      </div>
    );
  }

  return (
    <div className="max-w-2xl mx-auto space-y-8">
      <div>
        <h1 className="text-xl font-semibold tracking-tight">Settings</h1>
        <p className="text-sm text-zinc-500 mt-1">
          Manage API keys and system components. Keys are stored securely in your OS keychain.
        </p>
      </div>

      <div className="bg-zinc-900/60 rounded-xl border border-zinc-800 p-5 space-y-5 hover:border-zinc-700/50 transition-all duration-150">
        <div className="flex items-center gap-2.5">
          <div className="w-7 h-7 rounded-lg bg-zinc-800 flex items-center justify-center">
            <Monitor className="w-4 h-4 text-zinc-400" />
          </div>
          <div>
            <h2 className="text-sm font-medium text-zinc-200">System Requirements</h2>
            <p className="text-[11px] text-zinc-500">
              ClipForge requires these tools to be installed and available in your system PATH.
            </p>
          </div>
        </div>
        <div className="space-y-2">
          {[
            { key: "ffmpeg" as const, label: "FFmpeg", url: "https://ffmpeg.org/download.html", desc: "Video processing" },
            { key: "yt-dlp" as const, label: "yt-dlp", url: "https://github.com/yt-dlp/yt-dlp/releases", desc: "YouTube / URL download" },
            { key: "whisper" as const, label: "whisper.cpp", url: "https://github.com/ggml-org/whisper.cpp/releases", desc: "Local speech-to-text" },
          ].map((tool) => {
            const raw = sidecarVersions?.[tool.key];
            const ok = raw && !raw.startsWith("Error");
            const version = ok ? raw : "";
            return (
              <div key={tool.key} className="flex items-center justify-between py-1.5">
                <div className="flex items-center gap-2 min-w-0">
                  <FileVideo className="w-4 h-4 text-zinc-600 shrink-0" />
                  <div className="min-w-0">
                    <p className="text-sm text-zinc-300">{tool.label}</p>
                    <p className="text-[11px] text-zinc-600">{tool.desc}</p>
                  </div>
                </div>
                <div className="flex items-center gap-1.5 shrink-0 ml-3">
                  {sidecarVersions ? (
                    ok ? (
                      <span className="flex items-center gap-1 text-[11px] text-emerald-400">
                        <Check className="w-3 h-3" />
                        {version}
                      </span>
                    ) : (
                      <span className="flex items-center gap-1 text-[11px] text-red-400">
                        <AlertCircle className="w-3 h-3" />
                        Not found
                      </span>
                    )
                  ) : (
                    <Loader2 className="w-3 h-3 animate-spin text-zinc-500" />
                  )}
                  {ok ? (
                    <button
                      onClick={() => handleReinstallSidecar(tool.key)}
                      disabled={sidecarInstalling === tool.key}
                      className="p-1 text-zinc-600 hover:text-zinc-300 transition-colors disabled:opacity-40"
                      title={`Update ${tool.label}`}
                    >
                      {sidecarInstalling === tool.key ? (
                        <Loader2 className="w-3.5 h-3.5 animate-spin" />
                      ) : (
                        <RefreshCw className="w-3.5 h-3.5" />
                      )}
                    </button>
                  ) : (
                    <button
                      onClick={() => handleInstallSidecar(tool.key)}
                      disabled={sidecarInstalling === tool.key}
                      className="p-1 text-zinc-600 hover:text-zinc-300 transition-colors disabled:opacity-40"
                      title={`Install ${tool.label}`}
                    >
                      {sidecarInstalling === tool.key ? (
                        <Loader2 className="w-3.5 h-3.5 animate-spin" />
                      ) : (
                        <Download className="w-3.5 h-3.5" />
                      )}
                    </button>
                  )}
                  <a
                    href={tool.url}
                    target="_blank"
                    rel="noopener noreferrer"
                    className="text-zinc-600 hover:text-zinc-400 transition-colors"
                    title={`Download ${tool.label} manually`}
                  >
                    <ExternalLink className="w-3.5 h-3.5" />
                  </a>
                </div>
              </div>
            );
          })}
        </div>
      </div>

      <div className="bg-zinc-900/60 rounded-xl border border-zinc-800 p-5 space-y-5 hover:border-zinc-700/50 transition-all duration-150">
        <div className="flex items-center gap-2.5">
          <div className="w-7 h-7 rounded-lg bg-zinc-800 flex items-center justify-center">
            <Monitor className="w-4 h-4 text-zinc-400" />
          </div>
          <div>
            <h2 className="text-sm font-medium text-zinc-200">Storage</h2>
            <p className="text-[11px] text-zinc-500">
              Disk space used by ClipForge data, models, and project files.
            </p>
          </div>
        </div>

        {storageUsage ? (
          <div className="space-y-2">
            <div className="w-full bg-zinc-800 rounded-full h-3 overflow-hidden flex">
              {storageUsage.entries.map((e, i) => {
                const pct = storageUsage.total_bytes > 0 ? (e.bytes / storageUsage.total_bytes) * 100 : 0;
                const colors = ["bg-blue-500", "bg-emerald-500", "bg-amber-500"];
                return pct > 0 ? (
                  <div
                    key={e.label}
                    className={`${colors[i] || "bg-zinc-600"} h-3 transition-all`}
                    style={{ width: `${Math.max(0.5, pct)}%` }}
                    title={`${e.label}: ${e.formatted}`}
                  />
                ) : null;
              })}
            </div>
            <div className="flex flex-wrap gap-x-4 gap-y-1 text-xs">
              {storageUsage.entries.map((e, i) => {
                const colors = ["text-blue-400", "text-emerald-400", "text-amber-400"];
                return (
                  <span key={e.label} className="flex items-center gap-1.5">
                    <span className={`w-2 h-2 rounded-full ${colors[i]}`} />
                    {e.label}: <span className="text-zinc-400">{e.formatted}</span>
                  </span>
                );
              })}
            </div>
            <p className="text-sm font-medium text-zinc-300 mt-1">
              Total: {storageUsage.total_formatted}
            </p>
          </div>
        ) : (
          <p className="text-xs text-zinc-600">Calculating storage usage...</p>
        )}

        <div className="border-t border-zinc-800 pt-3">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-xs text-zinc-500">Temporary files</p>
              {cleanupResult && (
                <p className="text-[11px] text-emerald-400 mt-0.5">
                  Freed {cleanupResult.formatted}
                </p>
              )}
            </div>
            <button
              onClick={handleCleanup}
              disabled={cleaningUp}
              className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium bg-zinc-800 text-zinc-300 hover:bg-zinc-700 disabled:opacity-40 transition-colors"
            >
              {cleaningUp ? (
                <Loader2 className="w-3.5 h-3.5 animate-spin" />
              ) : (
                <Trash2 className="w-3.5 h-3.5" />
              )}
              Clean Up
            </button>
          </div>
        </div>
      </div>

      <div className="space-y-4">
        {PROVIDERS.map((provider) => (
          <div
            key={provider.id}
            className="bg-zinc-900/60 rounded-xl border border-zinc-800 p-5 space-y-4 hover:border-zinc-700/50 transition-all duration-150"
          >
            <div className="flex items-start justify-between">
              <div className="space-y-1">
                <div className="flex items-center gap-2">
                  <h2 className="text-sm font-medium text-zinc-200">{provider.name}</h2>
                  {provider.comingSoon && (
                    <span className="text-[10px] px-1.5 py-0.5 rounded bg-zinc-800 text-zinc-500 font-medium uppercase tracking-wider">
                      Coming Soon
                    </span>
                  )}
                  {saved[provider.id] && !provider.comingSoon && (
                    <span className="text-[10px] px-1.5 py-0.5 rounded bg-emerald-900/40 text-emerald-400 font-medium uppercase tracking-wider flex items-center gap-1">
                      <Check className="w-3 h-3" /> Saved
                    </span>
                  )}
                </div>
                <p className="text-xs text-zinc-500">{provider.description}</p>
              </div>
            </div>

            {!provider.comingSoon && (
              <>
                <div className="flex items-center gap-2">
                  <div className="flex-1 relative">
                    <input
                      type="password"
                      value={keys[provider.id] ?? ""}
                      onChange={(e) => {
                        setKeys((prev) => ({ ...prev, [provider.id]: e.target.value }));
                        setDirty((prev) => ({ ...prev, [provider.id]: true }));
                      }}
                      placeholder="sk-..."
                      className="w-full bg-zinc-950 border border-zinc-700 rounded-lg px-3 py-2 text-sm text-zinc-100 placeholder-zinc-600 focus:outline-none focus:ring-1 focus:ring-blue-500 font-mono"
                    />
                  </div>
                  <button
                    type="button"
                    onClick={() => {
                      const val = keys[provider.id] ?? "";
                      if (val) {
                        setVisible((prev) => ({ ...prev, [provider.id]: !prev[provider.id] }));
                      }
                    }}
                    className="p-2 text-zinc-500 hover:text-zinc-300 transition-colors"
                    title={visible[provider.id] ? "Hide key" : "Show key"}
                  >
                    {visible[provider.id] ? <EyeOff className="w-4 h-4" /> : <Eye className="w-4 h-4" />}
                  </button>
                </div>

                <div className="flex items-center gap-2">
                  <button
                    onClick={() => handleSave(provider.id)}
                    disabled={loading[provider.id] || !dirty[provider.id]}
                    className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium bg-blue-600 text-white hover:bg-blue-500 disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
                  >
                    {loading[provider.id] ? (
                      <Loader2 className="w-3.5 h-3.5 animate-spin" />
                    ) : (
                      <Check className="w-3.5 h-3.5" />
                    )}
                    Save
                  </button>
                  {saved[provider.id] && (
                    <button
                      onClick={() => handleDelete(provider.id)}
                      disabled={loading[provider.id]}
                      className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium text-red-400 hover:bg-red-900/30 disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                      Remove
                    </button>
                  )}
                  <a
                    href={provider.docUrl}
                    target="_blank"
                    rel="noopener noreferrer"
                    className="ml-auto text-xs text-blue-400 hover:text-blue-300 underline underline-offset-2 transition-colors"
                  >
                    Get API key
                  </a>
                </div>
              </>
            )}

            {provider.comingSoon && (
              <div className="bg-zinc-950 rounded-lg p-3 border border-zinc-800/50">
                <div className="flex items-center gap-2">
                  <KeyRound className="w-4 h-4 text-zinc-600" />
                  <p className="text-xs text-zinc-600">
                    Provider integration not yet available. Check back in a future release.
                  </p>
                </div>
              </div>
            )}
          </div>
        ))}
      </div>

      <div className="bg-zinc-900/60 rounded-xl border border-zinc-800 p-5 space-y-5 hover:border-zinc-700/50 transition-all duration-150">
        <div className="flex items-center gap-2.5">
          <div className="w-7 h-7 rounded-lg bg-zinc-800 flex items-center justify-center">
            <Mic className="w-4 h-4 text-zinc-400" />
          </div>
          <div>
            <h2 className="text-sm font-medium text-zinc-200">Whisper.cpp Model</h2>
            <p className="text-[11px] text-zinc-500">
              Local speech-to-text model for transcription. Runs entirely offline.
            </p>
          </div>
        </div>

        <div className="space-y-4">
          <div className="grid grid-cols-3 gap-2">
            {(["tiny", "base", "small"] as const).map((name) => (
              <button
                key={name}
                onClick={() => setSelectedModel(name)}
                className={`rounded-lg border p-3 text-left transition-colors ${
                  selectedModel === name
                    ? "border-blue-500 bg-blue-900/20"
                    : "border-zinc-800 bg-zinc-800/50 hover:border-zinc-700"
                }`}
              >
                <p className="text-sm font-medium text-zinc-200 capitalize">{name}</p>
                <p className="text-[10px] text-zinc-500 mt-0.5">
                  {name === "tiny" ? "31 MB" : name === "base" ? "79.6 MB" : "251 MB"}
                </p>
                {selectedModel === name && modelInfo?.exists && (
                  <span className="inline-flex items-center gap-1 text-[10px] mt-1.5 px-1.5 py-0.5 rounded bg-emerald-900/40 text-emerald-400 font-medium uppercase tracking-wider">
                    <Check className="w-2.5 h-2.5" /> Ready
                  </span>
                )}
              </button>
            ))}
          </div>

          <div className="flex items-center justify-between">
            <div className="space-y-1">
              <p className="text-sm font-medium text-zinc-200">{modelInfo?.filename ?? "ggml-tiny-q5_1.bin"}</p>
              <p className="text-xs text-zinc-500">{modelInfo?.size ?? "31 MB"}</p>
            </div>
            {modelInfo?.exists ? (
              <span className="flex items-center gap-1.5 text-[10px] px-2 py-1 rounded bg-emerald-900/40 text-emerald-400 font-medium uppercase tracking-wider">
                <Check className="w-3 h-3" /> Downloaded
              </span>
            ) : modelDownloading ? (
              <span className="flex items-center gap-1.5 text-[10px] px-2 py-1 rounded bg-blue-900/40 text-blue-400 font-medium uppercase tracking-wider">
                <Loader2 className="w-3 h-3 animate-spin" /> Downloading
              </span>
            ) : null}
          </div>

          {modelDownloading && progress && progress.stage === "model" && (
            <div className="w-full bg-zinc-800 rounded-full h-2 overflow-hidden">
              <div
                className="bg-gradient-to-r from-blue-500 to-cyan-400 h-2 rounded-full transition-all duration-300"
                style={{ width: `${Math.max(0, Math.min(100, progress.progress * 100))}%` }}
              />
            </div>
          )}

          {modelDownloading && progress && (
            <p className="text-xs text-zinc-500">{progress.message}</p>
          )}

          {!modelInfo?.exists && !modelDownloading && (
            <button
              onClick={handleDownloadModel}
              className="flex items-center gap-2 px-4 py-2 rounded-lg text-sm font-medium bg-blue-600 text-white hover:bg-blue-500 transition-colors"
            >
              <Download className="w-4 h-4" />
              Download {selectedModel} model ({modelInfo?.size ?? "31 MB"})
            </button>
          )}

          {modelInfo?.exists && (
            <p className="text-xs text-zinc-600 leading-relaxed">
              Model is ready at <code className="text-zinc-400 bg-zinc-800 px-1 rounded">{modelInfo.filename}</code>.
              Transcription will run locally on your device.
            </p>
          )}
        </div>
      </div>
    </div>
  );
}
