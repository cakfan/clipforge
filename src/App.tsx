import { useEffect } from "react";
import { Routes, Route } from "react-router-dom";
import { listen } from "@tauri-apps/api/event";
import { listProjects } from "./lib/api";
import { useProjectStore } from "./stores/projectStore";
import { useToastStore } from "./stores/toastStore";
import { formatError } from "./lib/api/errors";
import Layout from "./components/Layout";
import ResumeDialog from "./components/ResumeDialog";
import Dashboard from "./pages/Dashboard";
import ProjectView from "./pages/ProjectView";
import ClipReview from "./pages/ClipReview";
import Outputs from "./pages/Outputs";
import Settings from "./pages/Settings";
import type { ProgressPayload } from "./types";
import "./App.css";

function pad(n: number) {
  return n.toString().padStart(2, "0");
}

function timestamp() {
  const now = new Date();
  return `${pad(now.getHours())}:${pad(now.getMinutes())}:${pad(now.getSeconds())}`;
}

function useSplash() {
  useEffect(() => {
    const el = document.getElementById("splash");
    if (!el) return;
    const timer = setTimeout(() => {
      el.classList.add("fade-out");
      el.addEventListener("transitionend", () => el.remove(), { once: true });
    }, 800);
    return () => clearTimeout(timer);
  }, []);
}

function App() {
  useSplash();

  const setProjects = useProjectStore((s) => s.setProjects);
  const setProgress = useProjectStore((s) => s.setProgress);
  const addLogEntry = useProjectStore((s) => s.addLogEntry);
  const addToast = useToastStore((s) => s.addToast);

  useEffect(() => {
    const unlistenProgress = listen<ProgressPayload>("progress", (event) => {
      setProgress(event.payload);
      addLogEntry({ time: timestamp(), message: event.payload.message });
      if (event.payload.progress >= 1.0 && event.payload.stage !== "render" && !event.payload.message.startsWith("Failed:")) {
        setTimeout(async () => {
          setProgress(null);
          setProjects(await listProjects());
        }, 1500);
      }
    });
    const unlistenQueue = listen("queue-updated", async () => {
      setProjects(await listProjects());
    });
    const unlistenError = listen<{ stage: string; message: string }>("job-error", (event) => {
      addToast(formatError(event.payload.message), "error");
    });
    return () => {
      unlistenProgress.then((fn) => fn());
      unlistenQueue.then((fn) => fn());
      unlistenError.then((fn) => fn());
    };
  }, []);

  return (
    <>
      <ResumeDialog />
      <Layout>
        <Routes>
          <Route path="/" element={<Dashboard />} />
          <Route path="/project/:id" element={<ProjectView />} />
          <Route path="/project/:id/clips" element={<ClipReview />} />
          <Route path="/outputs" element={<Outputs />} />
          <Route path="/settings" element={<Settings />} />
        </Routes>
      </Layout>
    </>
  );
}

export default App;
