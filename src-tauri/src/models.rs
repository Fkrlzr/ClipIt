use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Layout {
    pub mode: String, // "split" | "floating" | "blur"
    pub face: Rect,
    pub game: Rect,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub layout: Layout,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CaptionWord {
    pub start: f64,
    pub end: f64,
    pub text: String,
    pub kind: String, // "normal" | "hype" | "censored"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptionLine {
    pub start: f64,
    pub end: f64,
    pub words: Vec<CaptionWord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipSignals {
    pub heat: f64,
    pub chat: f64,
    pub audio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentInfo {
    pub path: String,
    pub offset: f64,
    pub start: f64,
    pub end: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clip {
    pub id: String,
    pub rank: usize,
    pub start: f64,
    pub end: f64,
    pub score: u32,
    pub signals: ClipSignals,
    pub title: String,
    pub hashtags: Vec<String>,
    pub words: Vec<CaptionWord>,
    pub layout: Layout,
    pub zoom: Vec<[f64; 2]>,
    pub segment: Option<SegmentInfo>,
    pub selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub title: String,
    pub channel: String,
    pub source_type: String, // "youtube" | "local"
    pub source: String,
    pub duration: f64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub video_id: Option<String>,
    pub thumbnail: Option<String>,
    pub cache_dir: String,
    pub has_heat: bool,
    pub has_chat: bool,
    pub has_audio: bool,
    pub has_captions: bool,
    pub clips: Vec<Clip>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSummary {
    pub id: String,
    pub title: String,
    pub channel: String,
    pub source_type: String,
    pub duration: f64,
    pub thumbnail: Option<String>,
    pub clip_count: usize,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Weights {
    pub heat: f64,
    pub chat: f64,
    pub audio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlangReplacement {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlangDict {
    pub replacements: Vec<SlangReplacement>,
    pub hype: Vec<String>,
    pub profanity: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Watermark {
    pub enabled: bool,
    pub text: String,
    pub position: String, // "top" | "bottom"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub weights: Weights,
    pub clip_length: u32,
    pub slang: SlangDict,
    pub bleep: bool,
    pub watermark: Watermark,
    pub output_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SignalsData {
    pub heat: Vec<f32>,
    pub chat: Vec<f32>,
    pub chat_hype: Vec<f32>,
    pub audio: Vec<f32>,
    #[serde(default)]
    pub caption: Vec<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    pub width: u32,
    pub height: u32,
    pub duration: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisProgressPayload {
    pub project_id: String,
    pub stage: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentProgressPayload {
    pub project_id: String,
    pub clip_id: String,
    pub pct: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportProgressPayload {
    pub clip_id: String,
    pub pct: f64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDonePayload {
    pub clip_id: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportErrorPayload {
    pub clip_id: String,
    pub message: String,
}
