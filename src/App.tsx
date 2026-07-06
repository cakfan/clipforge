import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  getAppInfo,
  getSidecarVersions,
  createProject,
  listProjects,
  startDownload,
  analyzeHighlights,
} from "./lib/api";
import { useProjectStore } from "./stores/projectStore";
import type { AppInfo, SidecarVersions, ProgressPayload, Highlight, Project } from "./types";
import "./App.css";

function App() {
  const [appInfo, setAppInfo] = useState<AppInfo | null>(null);
  const [sidecarVersions, setSidecarVersions] = useState<SidecarVersions | null>(null);
  const [url, setUrl] = useState("");
  const [apiKey, setApiKey] = useState("");
  const [error, setError] = useState<string | null>(null);

  const { projects, currentProject, progress, setProjects, setCurrentProject, setProgress, updateProject } =
    useProjectStore();

  useEffect(() => {
    async function init() {
      try {
        const [info, versions, projs] = await Promise.all([
          getAppInfo(),
          getSidecarVersions(),
          listProjects(),
        ]);
        setAppInfo(info);
        setSidecarVersions(versions);
        setProjects(projs);
      } catch (err) {
        setError(String(err));
      }
    }
    init();
  }, []);

  useEffect(() => {
    const unlisten = listen<ProgressPayload>("progress", (event) => {
      setProgress(event.payload);
      if (event.payload.progress >= 1.0) {
        listProjects().then(setProjects);
      }
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  async function handleCreateProject() {
    if (!url.trim()) return;
    setError(null);
    try {
      const project = await createProject(
        new URL(url).hostname + " - " + new Date().toLocaleDateString(),
        url
      );
      setCurrentProject(project);
      setProjects(await listProjects());
      await startDownload(project.id, url);
      const updated = await import("./lib/api").then((m) => m.getProject(project.id));
      updateProject(updated);
      setCurrentProject(updated);
    } catch (err) {
      setError(String(err));
    }
  }

  async function handleAnalyze() {
    if (!currentProject || !apiKey.trim()) return;
    setError(null);
    try {
      await analyzeHighlights(currentProject.id, {
        provider: "openai",
        api_key: apiKey,
      });
      const updated = await import("./lib/api").then((m) =>
        m.getProject(currentProject.id)
      );
      updateProject(updated);
      setCurrentProject(updated);
    } catch (err) {
      setError(String(err));
    }
  }

  return (
    <main className="min-h-screen bg-zinc-950 text-zinc-100 p-6">
      <div className="max-w-4xl mx-auto space-y-6">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-3xl font-bold">ClipForge</h1>
            {appInfo && (
              <p className="text-sm text-zinc-500">
                v{appInfo.app_version} — Tauri v{appInfo.tauri_version}
              </p>
            )}
          </div>
          {sidecarVersions && (
            <div className="text-right text-xs text-zinc-500 space-y-0.5">
              <p>FFmpeg: {sidecarVersions.ffmpeg.slice(0, 60)}</p>
              <p>yt-dlp: {sidecarVersions["yt-dlp"]}</p>
            </div>
          )}
        </div>

        {error && (
          <div className="bg-red-900/50 border border-red-700 rounded-lg p-3 text-sm text-red-200">
            {error}
          </div>
        )}

        <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
          <div className="bg-zinc-900 rounded-lg p-4 border border-zinc-800 space-y-3">
            <h2 className="text-sm font-medium text-zinc-400 uppercase tracking-wide">
              New Project
            </h2>
            <input
              className="w-full bg-zinc-800 border border-zinc-700 rounded px-3 py-2 text-sm placeholder-zinc-500"
              placeholder="YouTube URL..."
              value={url}
              onChange={(e) => setUrl(e.target.value)}
            />
            <button
              className="bg-blue-600 hover:bg-blue-500 text-white rounded px-4 py-2 text-sm font-medium disabled:opacity-50"
              disabled={!url.trim() || progress?.stage === "download"}
              onClick={handleCreateProject}
            >
              {progress?.stage === "download" ? "Downloading..." : "Download"}
            </button>
            {progress?.stage === "download" && (
              <div className="space-y-1">
                <div className="w-full bg-zinc-800 rounded-full h-2">
                  <div
                    className="bg-blue-500 h-2 rounded-full transition-all"
                    style={{ width: `${progress.progress * 100}%` }}
                  />
                </div>
                <p className="text-xs text-zinc-400">{progress.message}</p>
              </div>
            )}
          </div>

          {currentProject && currentProject.status === "Downloaded" && (
            <div className="bg-zinc-900 rounded-lg p-4 border border-zinc-800 space-y-3">
              <h2 className="text-sm font-medium text-zinc-400 uppercase tracking-wide">
                AI Analysis
              </h2>
              <input
                className="w-full bg-zinc-800 border border-zinc-700 rounded px-3 py-2 text-sm placeholder-zinc-500"
                type="password"
                placeholder="OpenAI API Key..."
                value={apiKey}
                onChange={(e) => setApiKey(e.target.value)}
              />
              <button
                className="bg-emerald-600 hover:bg-emerald-500 text-white rounded px-4 py-2 text-sm font-medium disabled:opacity-50"
                disabled={!apiKey.trim()}
                onClick={handleAnalyze}
              >
                Analyze Highlights
              </button>
            </div>
          )}
        </div>

        {currentProject?.highlights && currentProject.highlights.length > 0 && (() => {
          const highlights: Highlight[] = currentProject.highlights!;
          return (
            <div className="bg-zinc-900 rounded-lg p-4 border border-zinc-800">
              <h2 className="text-sm font-medium text-zinc-400 uppercase tracking-wide mb-3">
                Highlights
              </h2>
              <div className="space-y-2">
                {highlights.map((h: Highlight, i: number) => (
                  <div
                    key={i}
                    className="flex items-start gap-3 bg-zinc-800/50 rounded p-3"
                  >
                    <span className="text-xs font-mono text-zinc-400 mt-0.5 shrink-0">
                      {Math.floor(h.start / 60)}:
                      {String(Math.floor(h.start % 60)).padStart(2, "0")} —{" "}
                      {Math.floor(h.end / 60)}:
                      {String(Math.floor(h.end % 60)).padStart(2, "0")}
                    </span>
                    <div className="flex-1 min-w-0">
                      <p className="text-sm text-zinc-200">{h.reason}</p>
                    </div>
                    <span className="text-xs font-mono shrink-0 mt-0.5 px-2 py-0.5 rounded bg-zinc-700 text-zinc-300">
                      {h.score.toFixed(1)}
                    </span>
                  </div>
                ))}
              </div>
            </div>
          );
        })()}

        {projects.length > 0 && (
          <div className="bg-zinc-900 rounded-lg p-4 border border-zinc-800">
            <h2 className="text-sm font-medium text-zinc-400 uppercase tracking-wide mb-3">
              Projects
            </h2>
            <div className="space-y-2">
              {projects.map((p: Project) => (
                <div
                  key={p.id}
                  className="flex items-center justify-between bg-zinc-800/50 rounded p-3 cursor-pointer hover:bg-zinc-800"
                  onClick={() => setCurrentProject(p)}
                >
                  <div>
                    <p className="text-sm font-medium">{p.name}</p>
                    <p className="text-xs text-zinc-500">
                      {typeof p.status === "string" ? p.status : JSON.stringify(p.status)} —{" "}
                      {new Date(p.created_at).toLocaleString()}
                    </p>
                  </div>
                  {p.highlights && (
                    <span className="text-xs text-zinc-400">
                      {p.highlights.length} highlights
                    </span>
                  )}
                </div>
              ))}
            </div>
          </div>
        )}
      </div>
    </main>
  );
}

export default App;
