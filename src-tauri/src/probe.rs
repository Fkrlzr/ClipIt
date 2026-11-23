use crate::bins;
use crate::captions;
use crate::chat;
use crate::models::{AnalysisProgressPayload, CaptionWord, SignalsData};
use serde_json::Value;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

pub struct YouTubeProbeResult {
    pub title: String,
    pub channel: String,
    pub duration: f64,
    pub video_id: String,
    pub thumbnail: Option<String>,
    pub heat: Vec<f32>,
    pub words: Vec<CaptionWord>,
}

pub fn emit_progress(app: &AppHandle, project_id: &str, stage: &str, message: &str) {
    let _ = app.emit(
        "analysis-progress",
        AnalysisProgressPayload {
            project_id: project_id.to_string(),
            stage: stage.to_string(),
            message: message.to_string(),
        },
    );
}

fn find_json3_file(dir: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json3"))
        .collect();
    // Prefer Indonesian (.id.) over English (.en.)
    files.sort_by_key(|p| {
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name.contains(".id.") || name.contains(".id-orig.") {
            0
        } else {
            1
        }
    });
    files.into_iter().next()
}

pub fn probe_youtube(
    app: &AppHandle,
    project_id: &str,
    url: &str,
    cache_dir: &Path,
) -> Result<YouTubeProbeResult, String> {
    std::fs::create_dir_all(cache_dir).map_err(|e| e.to_string())?;
    let ytdlp = bins::ytdlp_path();

    emit_progress(app, project_id, "info", "Reading video info...");
    let out = bins::cmd(&ytdlp)
        .env("PYTHONIOENCODING", "utf-8")
        .args(["-J", "--skip-download", "--no-warnings", "--no-colors", url])
        .output()
        .map_err(|e| format!("Failed to run yt-dlp: {e}"))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let last_line = err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("yt-dlp failed");
        return Err(format!("yt-dlp error: {last_line}"));
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    let v: Value = serde_json::from_str(&stdout)
        .map_err(|e| format!("Failed to parse yt-dlp metadata: {e}"))?;

    let title = v
        .get("title")
        .and_then(|x| x.as_str())
        .unwrap_or("Untitled VOD")
        .to_string();
    let channel = v
        .get("uploader")
        .or_else(|| v.get("channel"))
        .and_then(|x| x.as_str())
        .unwrap_or("Unknown")
        .to_string();
    let duration = v.get("duration").and_then(|x| x.as_f64()).unwrap_or(0.0);
    let video_id = v
        .get("id")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let thumbnail = v
        .get("thumbnail")
        .and_then(|x| x.as_str())
        .map(String::from);

    if duration <= 0.0 {
        return Err("Video duration is missing or zero (livestreams still in progress are not supported).".to_string());
    }

    let total_secs = duration.ceil() as usize;
    let mut heat = Vec::new();
    if let Some(markers) = v.get("heatmap").and_then(|h| h.as_array()) {
        if !markers.is_empty() {
            heat = vec![0.0f32; total_secs];
            for m in markers {
                let s = m.get("start_time").and_then(|x| x.as_f64()).unwrap_or(0.0);
                let e = m.get("end_time").and_then(|x| x.as_f64()).unwrap_or(s + 1.0);
                let val = m.get("value").and_then(|x| x.as_f64()).unwrap_or(0.0) as f32;
                let si = (s.floor().max(0.0) as usize).min(total_secs - 1);
                let ei = (e.ceil() as usize).min(total_secs);
                for slot in si..ei {
                    if val > heat[slot] {
                        heat[slot] = val;
                    }
                }
            }
        }
    }

    emit_progress(app, project_id, "captions", "Fetching captions...");
    let sub_tmpl = cache_dir.join("subs.%(ext)s");
    let _ = bins::cmd(&ytdlp)
        .env("PYTHONIOENCODING", "utf-8")
        .args([
            "--skip-download",
            "--no-warnings",
            "--no-colors",
            "--write-auto-subs",
            "--write-subs",
            "--sub-langs",
            "id,id-orig,en",
            "--sub-format",
            "json3",
            "-o",
        ])
        .arg(&sub_tmpl)
        .arg(url)
        .output();

    let mut words = Vec::new();
    if let Some(sub_path) = find_json3_file(cache_dir) {
        if let Ok(raw) = std::fs::read_to_string(&sub_path) {
            if let Ok(parsed) = captions::parse_json3(&raw) {
                words = parsed;
            }
        }
    }

    Ok(YouTubeProbeResult {
        title,
        channel,
        duration,
        video_id,
        thumbnail,
        heat,
        words,
    })
}

pub fn fetch_live_chat_background(
    url: String,
    cache_dir: PathBuf,
    duration: f64,
) -> Result<(Vec<f32>, Vec<f32>, Vec<(f64, String)>), String> {
    let ytdlp = bins::ytdlp_path();
    let chat_tmpl = cache_dir.join("chat.%(ext)s");
    let out = bins::cmd(&ytdlp)
        .env("PYTHONIOENCODING", "utf-8")
        .args([
            "--skip-download",
            "--no-warnings",
            "--no-colors",
            "--write-subs",
            "--sub-langs",
            "live_chat",
            "-o",
        ])
        .arg(&chat_tmpl)
        .arg(&url)
        .output()
        .map_err(|e| e.to_string())?;

    if !out.status.success() {
        return Err("No live chat available".to_string());
    }

    let chat_file = std::fs::read_dir(&cache_dir)
        .ok()
        .and_then(|entries| {
            entries
                .filter_map(|e| e.ok().map(|x| x.path()))
                .find(|p| {
                    p.file_name()
                        .and_then(|s| s.to_str())
                        .map(|n| n.contains("live_chat") && n.ends_with(".json"))
                        .unwrap_or(false)
                })
        })
        .ok_or_else(|| "Live chat file not found".to_string())?;

    let content = std::fs::read_to_string(&chat_file).map_err(|e| e.to_string())?;
    let parsed = chat::parse_live_chat_jsonl(&content, duration);
    if parsed.messages.is_empty() {
        return Err("Empty live chat".to_string());
    }
    Ok((parsed.per_sec, parsed.hype_per_sec, parsed.messages))
}

pub fn load_signals(cache_dir: &Path) -> SignalsData {
    let p = cache_dir.join("signals.json");
    if let Ok(s) = std::fs::read_to_string(p) {
        if let Ok(d) = serde_json::from_str(&s) {
            return d;
        }
    }
    SignalsData::default()
}

pub fn save_signals(cache_dir: &Path, signals: &SignalsData) -> Result<(), String> {
    let p = cache_dir.join("signals.json");
    let s = serde_json::to_string(signals).map_err(|e| e.to_string())?;
    std::fs::write(p, s).map_err(|e| e.to_string())
}
