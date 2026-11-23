export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface Layout {
  mode: "split" | "floating" | "blur";
  face: Rect;
  game: Rect;
}

export interface Preset {
  id: string;
  name: string;
  layout: Layout;
}

export interface CaptionWord {
  start: number;
  end: number;
  text: string;
  kind: "normal" | "hype" | "censored";
}

export interface CaptionLine {
  start: number;
  end: number;
  words: CaptionWord[];
}

export interface ClipSignals {
  heat: number;
  chat: number;
  audio: number;
}

export interface SegmentInfo {
  path: string;
  offset: number;
  start: number;
  end: number;
}

export interface Clip {
  id: string;
  rank: number;
  start: number;
  end: number;
  score: number;
  signals: ClipSignals;
  title: string;
  hashtags: string[];
  words: CaptionWord[];
  layout: Layout;
  zoom: [number, number][];
  segment: SegmentInfo | null;
  selected: boolean;
}

export interface Project {
  id: string;
  title: string;
  channel: string;
  sourceType: "youtube" | "local";
  source: string;
  duration: number;
  width?: number;
  height?: number;
  videoId?: string;
  thumbnail?: string;
  cacheDir: string;
  hasHeat: boolean;
  hasChat: boolean;
  hasAudio: boolean;
  hasCaptions: boolean;
  clips: Clip[];
}

export interface ProjectSummary {
  id: string;
  title: string;
  channel: string;
  sourceType: "youtube" | "local";
  duration: number;
  thumbnail?: string;
  clipCount: number;
  createdAt: number;
}

export interface Weights {
  heat: number;
  chat: number;
  audio: number;
}

export interface SlangReplacement {
  from: string;
  to: string;
}

export interface SlangDict {
  replacements: SlangReplacement[];
  hype: string[];
  profanity: string[];
}

export interface Watermark {
  enabled: boolean;
  text: string;
  position: "top" | "bottom";
}

export interface Settings {
  weights: Weights;
  clipLength: number;
  slang: SlangDict;
  bleep: boolean;
  watermark: Watermark;
  outputDir: string;
}

export interface SignalsData {
  heat: number[];
  chat: number[];
  chatHype: number[];
  audio: number[];
}

export interface MediaInfo {
  width: number;
  height: number;
  duration: number;
}

export interface AnalysisProgressPayload {
  projectId: string;
  stage: string;
  message: string;
}

export interface SegmentProgressPayload {
  projectId: string;
  clipId: string;
  pct: number;
}

export interface ExportProgressPayload {
  clipId: string;
  pct: number;
  status: string;
}

export interface ExportDonePayload {
  clipId: string;
  path: string;
}

export interface ExportErrorPayload {
  clipId: string;
  message: string;
}
