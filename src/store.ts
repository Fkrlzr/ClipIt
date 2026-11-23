import { create } from "zustand";
import { api } from "./api";
import type {
  Clip,
  Layout,
  Preset,
  Project,
  ProjectSummary,
  Settings,
  SignalsData,
} from "./types";

export interface ExportJobState {
  pct: number;
  status: string;
  path?: string;
  error?: string;
}

interface AppState {
  project: Project | null;
  signals: SignalsData | null;
  recentProjects: ProjectSummary[];
  selectedClipId: string | null;
  presets: Preset[];
  settings: Settings | null;
  encoder: string;
  loadingStage: string | null;
  loadingMessage: string | null;
  error: string | null;
  segmentProgress: Record<string, number>;
  exportJobs: Record<string, ExportJobState>;
  settingsOpen: boolean;
  chatStatus: "idle" | "fetching" | "ready" | "none";

  init: () => Promise<void>;
  refreshRecent: () => Promise<void>;
  openYoutube: (url: string) => Promise<void>;
  openLocal: (path: string) => Promise<void>;
  openProject: (id: string) => Promise<void>;
  removeProject: (id: string) => Promise<void>;
  closeProject: () => void;
  selectClip: (clipId: string) => void;
  fetchClipSegment: (clipId: string) => Promise<void>;
  updateClip: (clipId: string, patch: Partial<Clip>) => void;
  applyLayoutToSelected: (layout: Layout) => void;
  reanalyze: () => Promise<void>;
  importSrt: (path: string) => Promise<void>;
  saveSettings: (s: Settings) => Promise<void>;
  savePreset: (p: Preset) => Promise<void>;
  deletePreset: (id: string) => Promise<void>;
  startBatchExport: () => Promise<void>;
  setLoadingProgress: (stage: string, message: string) => void;
  setSegmentProgress: (clipId: string, pct: number) => void;
  setExportProgress: (clipId: string, pct: number, status: string) => void;
  setExportDone: (clipId: string, path: string) => void;
  setExportError: (clipId: string, message: string) => void;
  setSettingsOpen: (open: boolean) => void;
  clearError: () => void;
}

let saveTimer: number | null = null;
function debouncedSave(project: Project) {
  if (saveTimer !== null) {
    window.clearTimeout(saveTimer);
  }
  saveTimer = window.setTimeout(() => {
    api.saveProject(project).catch(console.error);
  }, 500);
}

export const useStore = create<AppState>((set, get) => ({
  project: null,
  signals: null,
  recentProjects: [],
  selectedClipId: null,
  presets: [],
  settings: null,
  encoder: "libx264",
  loadingStage: null,
  loadingMessage: null,
  error: null,
  segmentProgress: {},
  exportJobs: {},
  settingsOpen: false,
  chatStatus: "idle",

  init: async () => {
    try {
      const [recentProjects, presets, settings, encoder] = await Promise.all([
        api.listProjects(),
        api.listPresets(),
        api.getSettings(),
        api.getEncoder(),
      ]);
      set({ recentProjects, presets, settings, encoder });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  refreshRecent: async () => {
    const recentProjects = await api.listProjects();
    set({ recentProjects });
  },

  openYoutube: async (url: string) => {
    set({
      loadingStage: "info",
      loadingMessage: "Reading video info...",
      error: null,
    });
    try {
      const project = await api.createProjectYoutube(url);
      const signals = await api.getSignals(project.id);
      const firstId = project.clips[0]?.id ?? null;
      set({
        project,
        signals,
        selectedClipId: firstId,
        loadingStage: null,
        loadingMessage: null,
        chatStatus: project.hasChat ? "ready" : "fetching",
      });
      get().refreshRecent();
      if (firstId) {
        get().fetchClipSegment(firstId);
      }
    } catch (e) {
      set({
        loadingStage: null,
        loadingMessage: null,
        error: String(e),
      });
    }
  },

  openLocal: async (path: string) => {
    set({
      loadingStage: "info",
      loadingMessage: "Reading video info...",
      error: null,
    });
    try {
      const project = await api.createProjectLocal(path);
      const signals = await api.getSignals(project.id);
      const firstId = project.clips[0]?.id ?? null;
      set({
        project,
        signals,
        selectedClipId: firstId,
        loadingStage: null,
        loadingMessage: null,
        chatStatus: project.hasChat ? "ready" : "fetching",
      });
      get().refreshRecent();
    } catch (e) {
      set({
        loadingStage: null,
        loadingMessage: null,
        error: String(e),
      });
    }
  },

  openProject: async (id: string) => {
    set({ error: null });
    try {
      const [project, signals] = await Promise.all([
        api.getProject(id),
        api.getSignals(id),
      ]);
      const firstId = project.clips[0]?.id ?? null;
      set({ project, signals, selectedClipId: firstId, exportJobs: {} });
      if (project.sourceType === "youtube" && firstId) {
        const firstClip = project.clips[0];
        if (!firstClip.segment) {
          get().fetchClipSegment(firstId);
        }
      }
    } catch (e) {
      set({ error: String(e) });
    }
  },

  removeProject: async (id: string) => {
    await api.deleteProject(id);
    await get().refreshRecent();
  },

  closeProject: () => {
    set({
      project: null,
      signals: null,
      selectedClipId: null,
      exportJobs: {},
    });
  },

  selectClip: (clipId: string) => {
    set({ selectedClipId: clipId });
    const proj = get().project;
    if (!proj) return;
    const clip = proj.clips.find((c) => c.id === clipId);
    if (proj.sourceType === "youtube" && clip && !clip.segment) {
      get().fetchClipSegment(clipId);
    }
  },

  fetchClipSegment: async (clipId: string) => {
    const proj = get().project;
    if (!proj || proj.sourceType !== "youtube") return;
    if (get().segmentProgress[clipId] !== undefined) return;
    set((s) => ({
      segmentProgress: { ...s.segmentProgress, [clipId]: 1 },
    }));
    try {
      const updated = await api.fetchSegment(proj.id, clipId);
      set((s) => {
        if (!s.project || s.project.id !== proj.id) return s;
        const clips = s.project.clips.map((c) =>
          c.id === clipId ? updated : c
        );
        const nextSeg = { ...s.segmentProgress };
        delete nextSeg[clipId];
        return {
          project: { ...s.project, clips },
          segmentProgress: nextSeg,
        };
      });
    } catch (e) {
      set((s) => {
        const nextSeg = { ...s.segmentProgress };
        delete nextSeg[clipId];
        return { segmentProgress: nextSeg, error: String(e) };
      });
    }
  },

  updateClip: (clipId: string, patch: Partial<Clip>) => {
    const proj = get().project;
    if (!proj) return;
    const clips = proj.clips.map((c) =>
      c.id === clipId ? { ...c, ...patch } : c
    );
    const nextProj = { ...proj, clips };
    set({ project: nextProj });
    debouncedSave(nextProj);
  },

  applyLayoutToSelected: (layout: Layout) => {
    const proj = get().project;
    if (!proj) return;
    const clips = proj.clips.map((c) =>
      c.selected ? { ...c, layout: structuredClone(layout) } : c
    );
    const nextProj = { ...proj, clips };
    set({ project: nextProj });
    debouncedSave(nextProj);
  },

  reanalyze: async () => {
    const { project, settings } = get();
    if (!project || !settings) return;
    try {
      const updated = await api.analyze(
        project.id,
        settings.weights,
        settings.clipLength
      );
      const signals = await api.getSignals(project.id);
      set({
        project: updated,
        signals,
        selectedClipId: updated.clips[0]?.id ?? null,
      });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  importSrt: async (path: string) => {
    const { project } = get();
    if (!project) return;
    try {
      const updated = await api.importSrt(project.id, path);
      set({ project: updated });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  saveSettings: async (settings: Settings) => {
    await api.saveSettings(settings);
    set({ settings });
  },

  savePreset: async (preset: Preset) => {
    const presets = await api.savePreset(preset);
    set({ presets });
  },

  deletePreset: async (id: string) => {
    const presets = await api.deletePreset(id);
    set({ presets });
  },

  startBatchExport: async () => {
    const { project } = get();
    if (!project) return;
    const selectedIds = project.clips.filter((c) => c.selected).map((c) => c.id);
    if (selectedIds.length === 0) return;

    // Persist any unsaved edits first
    await api.saveProject(project);

    const jobs: Record<string, ExportJobState> = {};
    for (const id of selectedIds) {
      jobs[id] = { pct: 0, status: "Queued" };
    }
    set({ exportJobs: jobs });
    await api.exportClips(project.id, selectedIds);
  },

  setLoadingProgress: (stage, message) => {
    set({ loadingStage: stage, loadingMessage: message });
  },

  setSegmentProgress: (clipId, pct) => {
    set((s) => ({
      segmentProgress: { ...s.segmentProgress, [clipId]: pct },
    }));
  },

  setExportProgress: (clipId, pct, status) => {
    set((s) => ({
      exportJobs: { ...s.exportJobs, [clipId]: { pct, status } },
    }));
  },

  setExportDone: (clipId, path) => {
    set((s) => ({
      exportJobs: {
        ...s.exportJobs,
        [clipId]: { pct: 100, status: "Done", path },
      },
    }));
  },

  setExportError: (clipId, message) => {
    set((s) => ({
      exportJobs: {
        ...s.exportJobs,
        [clipId]: { pct: 0, status: "Failed", error: message },
      },
    }));
  },

  setSettingsOpen: (open) => set({ settingsOpen: open }),
  clearError: () => set({ error: null }),
}));
