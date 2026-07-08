import { useEffect } from "react";
import { Routes, Route } from "react-router-dom";
import { listen } from "@tauri-apps/api/event";
import { listProjects } from "./lib/api";
import { useProjectStore } from "./stores/projectStore";
import Layout from "./components/Layout";
import ResumeDialog from "./components/ResumeDialog";
import Dashboard from "./pages/Dashboard";
import ProjectView from "./pages/ProjectView";
import ClipReview from "./pages/ClipReview";
import RenderOutput from "./pages/RenderOutput";
import Settings from "./pages/Settings";
import type { ProgressPayload } from "./types";
import "./App.css";

function App() {
  const setProjects = useProjectStore((s) => s.setProjects);
  const setProgress = useProjectStore((s) => s.setProgress);

  useEffect(() => {
    const unlisten = listen<ProgressPayload>("progress", (event) => {
      setProgress(event.payload);
      if (event.payload.progress >= 1.0) {
        setTimeout(async () => {
          setProgress(null);
          setProjects(await listProjects());
        }, 1500);
      }
    });
    return () => {
      unlisten.then((fn) => fn());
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
          <Route path="/project/:id/output" element={<RenderOutput />} />
          <Route path="/settings" element={<Settings />} />
        </Routes>
      </Layout>
    </>
  );
}

export default App;
