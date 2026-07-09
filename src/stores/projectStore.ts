import { create } from "zustand";
import type { Project } from "../types";

export interface LogEntry {
  time: string;
  message: string;
}

interface ProjectState {
  projects: Project[];
  currentProject: Project | null;
  progress: { stage: string; progress: number; message: string } | null;
  logEntries: LogEntry[];
  setProjects: (projects: Project[]) => void;
  setCurrentProject: (project: Project | null) => void;
  setProgress: (progress: { stage: string; progress: number; message: string } | null) => void;
  addLogEntry: (entry: LogEntry) => void;
  clearLog: () => void;
  updateProject: (project: Project) => void;
}

export const useProjectStore = create<ProjectState>((set) => ({
  projects: [],
  currentProject: null,
  progress: null,
  logEntries: [],
  setProjects: (projects: Project[]) => set({ projects }),
  setCurrentProject: (project: Project | null) => set({ currentProject: project }),
  setProgress: (progress: { stage: string; progress: number; message: string } | null) =>
    set({ progress }),
  addLogEntry: (entry: LogEntry) =>
    set((state) => ({ logEntries: [...state.logEntries, entry] })),
  clearLog: () => set({ logEntries: [] }),
  updateProject: (project: Project) =>
    set((state: ProjectState) => ({
      projects: state.projects.map((p: Project) => (p.id === project.id ? project : p)),
      currentProject:
        state.currentProject?.id === project.id ? project : state.currentProject,
    })),
}));
