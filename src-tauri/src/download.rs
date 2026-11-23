use crate::bins;
use crate::models::{SegmentInfo, SegmentProgressPayload};
use regex::Regex;
use std::collections::HashSet;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::Stdio;
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Emitter};

static IN_FLIGHT: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

struct InFlightGuard(String);
impl Drop for InFlightGuard {
    fn drop(&mut self) {
        if let Some(m) = IN_FLIGHT.get() {
            if let Ok(mut set) = m.lock() {
                set.remove(&self.0);
            }
        }
    }
}

pub fn download_segment(
    app: &AppHandle,
    project_id: &str,
    clip_id: &str,
    url: &str,
    cache_dir: &Path,
    start: f64,
    end: f64,
) -> Result<SegmentInfo, String> {
    let seg_start = (start - 5.0).max(0.0);
    let seg_end = end + 5.0;
    let out_path = cache_dir.join(format!("seg-{clip_id}.mp4"));

    // Prevent concurrent downloads for the same clip_id
    let set_mutex = IN_FLIGHT.get_or_init(|| Mutex::new(HashSet::new()));
    {
        let mut set = set_mutex.lock().map_err(|e| e.to_string())?;
        if set.contains(clip_id) {
            return Err("Segment download already in progress".to_string());
        }
        set.insert(clip_id.to_string());
    }
    let _guard = InFlightGuard(clip_id.to_string());

    if out_path.exists() {
        let _ = std::fs::remove_file(&out_path);
    }
    let part_path = cache_dir.join(format!("seg-{clip_id}.mp4.part"));
    if part_path.exists() {
        let _ = std::fs::remove_file(&part_path);
    }

    let cache_root = cache_dir.parent().unwrap_or(cache_dir);
    let ff_dir = bins::ytdlp_ffmpeg_dir(cache_root)?;
    let ytdlp = bins::ytdlp_path();

    let section = format!("*{:.2}-{:.2}", seg_start, seg_end);
    let mut child = bins::cmd(&ytdlp)
        .env("PYTHONIOENCODING", "utf-8")
        .args([
            "-f",
            "bv*[height<=1080][ext=mp4]+ba[ext=m4a]/b[height<=1080]/b",
            "--download-sections",
            &section,
            "--force-keyframes-at-cuts",
            "--no-part",
            "--merge-output-format",
            "mp4",
            "--newline",
            "--no-colors",
            "--ffmpeg-location",
        ])
        .arg(&ff_dir)
        .arg("-o")
        .arg(&out_path)
        .arg(url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn yt-dlp segment download: {e}"))?;

    static PCT_RE: OnceLock<Regex> = OnceLock::new();
    let pct_re = PCT_RE.get_or_init(|| Regex::new(r"\[download\]\s+(\d+(?:\.\d+)?)%").unwrap());

    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            if let Some(caps) = pct_re.captures(&line) {
                if let Ok(pct) = caps[1].parse::<f64>() {
                    let _ = app.emit(
                        "segment-progress",
                        SegmentProgressPayload {
                            project_id: project_id.to_string(),
                            clip_id: clip_id.to_string(),
                            pct,
                        },
                    );
                }
            }
        }
    }

    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() || !out_path.exists() {
        let err = String::from_utf8_lossy(&out.stderr);
        let last = err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("Segment download failed");
        return Err(format!("Segment download failed: {last}"));
    }

    Ok(SegmentInfo {
        path: out_path.to_string_lossy().to_string(),
        offset: seg_start,
        start: seg_start,
        end: seg_end,
    })
}
