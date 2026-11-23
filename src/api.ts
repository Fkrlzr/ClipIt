import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AnalysisProgressPayload,
  CaptionLine,
  CaptionWord,
  Clip,
  ExportDonePayload,
  ExportErrorPayload,
  ExportProgressPayload,
  MediaInfo,
  Preset,
  Project,
  ProjectSummary,
  SegmentProgressPayload,
  Settings,
  SignalsData,
  Weights,
} from "./types";

export const api = {
  createProjectYoutube: (url: string) =>
    invoke<Project>("create_project_youtube", { url }),
  createProjectLocal: (path: string) =>
    invoke<Project>("create_project_local", { path }),
  listProjects: () => invoke<ProjectSummary[]>("list_projects"),
  getProject: (id: string) => invoke<Project>("get_project", { id }),
  saveProject: (project: Project) => invoke<void>("save_project", { project }),
  deleteProject: (id: string) => invoke<void>("delete_project", { id }),
  analyze: (projectId: string, weights: Weights, clipLength: number) =>
    invoke<Project>("analyze", { projectId, weights, clipLength }),
  fetchSegment: (projectId: string, clipId: string) =>
    invoke<Clip>("fetch_segment", { projectId, clipId }),
  importSrt: (projectId: string, path: string) =>
    invoke<Project>("import_srt", { projectId, path }),
  captionLines: (words: CaptionWord[]) =>
    invoke<CaptionLine[]>("caption_lines", { words }),
  getSignals: (projectId: string) =>
    invoke<SignalsData>("get_signals", { projectId }),
  listPresets: () => invoke<Preset[]>("list_presets"),
  savePreset: (preset: Preset) => invoke<Preset[]>("save_preset", { preset }),
  deletePreset: (id: string) => invoke<Preset[]>("delete_preset", { id }),
  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) =>
    invoke<void>("save_settings", { settings }),
  getEncoder: () => invoke<string>("get_encoder"),
  exportClips: (projectId: string, clipIds: string[]) =>
    invoke<void>("export_clips", { projectId, clipIds }),
  mediaInfo: (path: string) => invoke<MediaInfo>("media_info", { path }),
  assetUrl: (path: string) => convertFileSrc(path),
};

export function onAnalysisProgress(
  cb: (payload: AnalysisProgressPayload) => void
): Promise<UnlistenFn> {
  return listen<AnalysisProgressPayload>("analysis-progress", (e) =>
    cb(e.payload)
  );
}

export function onChatReady(cb: (projectId: string) => void): Promise<UnlistenFn> {
  return listen<string>("chat-ready", (e) => cb(e.payload));
}

export function onChatStatus(
  cb: (payload: { projectId: string; status: "fetching" | "ready" | "none" }) => void
): Promise<UnlistenFn> {
  return listen<{ projectId: string; status: "fetching" | "ready" | "none" }>(
    "chat-status",
    (e) => cb(e.payload)
  );
}

export function onSegmentProgress(
  cb: (payload: SegmentProgressPayload) => void
): Promise<UnlistenFn> {
  return listen<SegmentProgressPayload>("segment-progress", (e) =>
    cb(e.payload)
  );
}

export function onExportProgress(
  cb: (payload: ExportProgressPayload) => void
): Promise<UnlistenFn> {
  return listen<ExportProgressPayload>("export-progress", (e) =>
    cb(e.payload)
  );
}

export function onExportDone(
  cb: (payload: ExportDonePayload) => void
): Promise<UnlistenFn> {
  return listen<ExportDonePayload>("export-done", (e) => cb(e.payload));
}

export function onExportError(
  cb: (payload: ExportErrorPayload) => void
): Promise<UnlistenFn> {
  return listen<ExportErrorPayload>("export-error", (e) => cb(e.payload));
}
