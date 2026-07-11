import { useEffect, useState } from "react";
import { NavLink, useLocation } from "react-router-dom";
import {
  Film,
  LayoutDashboard,
  Settings,
  Menu,
  ChevronLeft,
  Cpu,
  FolderOpen,
  ListOrdered,
} from "lucide-react";
import { useProjectStore } from "../stores/projectStore";
import { useUiStore } from "../stores/uiStore";
import { getGpuInfo, getQueue } from "../lib/api";
import QueuePanel from "./QueuePanel";
import ToastContainer from "./Toast";
import type { GpuInfo } from "../types";

const navItems = [
  { to: "/", label: "Dashboard", icon: LayoutDashboard },
  { to: "/outputs", label: "Outputs", icon: FolderOpen },
  { to: "/settings", label: "Settings", icon: Settings },
];

export default function Layout({ children }: { children: React.ReactNode }) {
  const { sidebarOpen, toggleSidebar } = useUiStore();
  const projects = useProjectStore((s) => s.projects);
  const location = useLocation();
  const [gpuInfo, setGpuInfo] = useState<GpuInfo | null>(null);
  const [queueCount, setQueueCount] = useState(0);

  useEffect(() => {
    getGpuInfo().then(setGpuInfo).catch(() => {});
  }, []);

  useEffect(() => {
    if (!sidebarOpen) return;
    const fetch = async () => {
      try {
        const jobs = await getQueue();
        setQueueCount(jobs.filter((j) => j.status === "Pending" || j.status === "Running").length);
      } catch { /* ignore */ }
    };
    fetch();
    const interval = setInterval(fetch, 5000);
    return () => clearInterval(interval);
  }, [sidebarOpen]);

  const currentProjectId = location.pathname.split("/")[2];
  const currentProject = projects.find((p) => p.id === currentProjectId);

  return (
    <div className="min-h-screen bg-zinc-950 text-zinc-100">
      <aside
        className={`fixed left-0 top-0 h-screen z-30 flex flex-col border-r border-zinc-800 bg-zinc-950 transition-all duration-200 ${
          sidebarOpen ? "w-56" : "w-0 overflow-hidden"
        }`}
      >
        <div className="flex items-center gap-2.5 px-4 h-14 border-b border-zinc-800 shrink-0">
          <div className="w-7 h-7 rounded-lg bg-blue-600 flex items-center justify-center">
            <Film className="w-4 h-4 text-white" />
          </div>
          {sidebarOpen && <span className="font-semibold text-sm tracking-tight">ClipForge</span>}
        </div>

        <nav className="flex-1 p-2 space-y-0.5 overflow-y-auto">
          {navItems.map((item) => (
            <NavLink
              key={item.to}
              to={item.to}
              end={item.to === "/"}
              className={({ isActive }) =>
                `flex items-center gap-2.5 px-3 py-2 rounded-lg text-sm transition-all duration-150 ${
                  isActive
                    ? "bg-blue-600/15 text-blue-400 font-medium"
                    : "text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800/60"
                }`
              }
            >
              <item.icon className="w-4 h-4 shrink-0" />
              {item.label}
            </NavLink>
          ))}

          {sidebarOpen && currentProject && (
            <>
              <div className="pt-4 pb-1 px-3">
                <p className="text-[10px] uppercase tracking-widest text-zinc-600 font-medium">
                  Current Project
                </p>
              </div>
              <div className="px-3 py-2 rounded-lg bg-zinc-800/50 mx-1 border border-zinc-800/50">
                <p className="text-xs font-medium text-zinc-200 truncate">
                  {currentProject.name}
                </p>
                <p className="text-[10px] text-zinc-500 mt-0.5">
                  {typeof currentProject.status === "string"
                    ? currentProject.status
                    : "InProgress" in currentProject.status
                      ? currentProject.status.InProgress
                      : "Error"}
                </p>
              </div>
            </>
          )}

          {sidebarOpen && (
            <div className="pt-4 pb-1 px-3 mt-auto">
              <div className="flex items-center gap-2 px-2 py-1.5 rounded-lg text-[10px] text-zinc-500 uppercase tracking-widest">
                <ListOrdered className="w-3 h-3" />
                Queue
                {queueCount > 0 && (
                  <span className="ml-auto bg-blue-500 text-white text-[9px] font-bold rounded-full min-w-[16px] h-4 flex items-center justify-center px-1">
                    {queueCount}
                  </span>
                )}
              </div>
            </div>
          )}
        </nav>
      </aside>

      {sidebarOpen && (
        <div
          className="fixed inset-0 bg-black/50 z-20 xl:hidden"
          onClick={toggleSidebar}
        />
      )}

      <div className={`h-screen flex flex-col transition-all duration-200 ${sidebarOpen ? "xl:ml-56" : ""}`}>
        <header className="h-14 border-b border-zinc-800 flex items-center px-4 gap-3 bg-zinc-950/80 backdrop-blur-md shrink-0">
          <button
            onClick={toggleSidebar}
            className="text-zinc-500 hover:text-zinc-200 transition-colors"
          >
            {sidebarOpen ? <ChevronLeft className="w-5 h-5" /> : <Menu className="w-5 h-5" />}
          </button>
          {currentProject && (
            <div className="flex items-center gap-2 text-sm">
              <NavLink to="/" className="text-zinc-500 hover:text-zinc-300 transition-colors">
                Dashboard
              </NavLink>
              <span className="text-zinc-700">/</span>
              <span className="text-zinc-200 truncate max-w-[200px]">
                {currentProject.name}
              </span>
            </div>
          )}
          <div className="ml-auto flex items-center gap-2">
            {gpuInfo && (
              <div
                className="flex items-center gap-1.5 px-2 py-1 rounded-md text-[10px] font-medium"
                title={`Encoder: ${gpuInfo.label}`}
              >
                <Cpu className={`w-3 h-3 ${gpuInfo.available ? "text-green-400" : "text-zinc-500"}`} />
                <span className={gpuInfo.available ? "text-green-400" : "text-zinc-500"}>
                  {gpuInfo.available ? gpuInfo.label : "CPU"}
                </span>
              </div>
            )}
            <div className="relative">
              <QueuePanel />
            </div>
          </div>
        </header>

        <main className="flex-1 overflow-y-auto p-6">{children}</main>
      </div>
      <ToastContainer />
    </div>
  );
}
