import { create } from "zustand";
import type { Project } from "../types";

interface ProjectState {
  projects: Project[];
  currentProject: Project | null;
  progress: { stage: string; progress: number; message: string } | null;
  setProjects: (projects: Project[]) => void;
  setCurrentProject: (project: Project | null) => void;
  setProgress: (progress: { stage: string; progress: number; message: string } | null) => void;
  updateProject: (project: Project) => void;
}

export const useProjectStore = create<ProjectState>((set) => ({
  projects: [],
  currentProject: null,
  progress: null,
  setProjects: (projects: Project[]) => set({ projects }),
  setCurrentProject: (project: Project | null) => set({ currentProject: project }),
  setProgress: (progress: { stage: string; progress: number; message: string } | null) =>
    set({ progress }),
  updateProject: (project: Project) =>
    set((state: ProjectState) => ({
      projects: state.projects.map((p: Project) => (p.id === project.id ? project : p)),
      currentProject:
        state.currentProject?.id === project.id ? project : state.currentProject,
    })),
}));
