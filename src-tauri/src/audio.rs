use crate::bins;
use crate::models::MediaInfo;
use regex::Regex;
use std::io::Read;
use std::path::Path;
use std::process::Stdio;
use std::sync::OnceLock;

pub fn probe_media_info(path: &Path) -> Result<MediaInfo, String> {
    let ff = bins::ffmpeg_path();
    let out = bins::cmd(&ff)
        .arg("-hide_banner")
        .arg("-i")
        .arg(path)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("Failed to run ffmpeg: {e}"))?;

    let stderr = String::from_utf8_lossy(&out.stderr);

    static DUR_RE: OnceLock<Regex> = OnceLock::new();
    let dur_re = DUR_RE.get_or_init(|| {
        Regex::new(r"Duration:\s*(\d+):(\d+):(\d+(?:\.\d+)?)").unwrap()
    });
    static DIM_RE: OnceLock<Regex> = OnceLock::new();
    let dim_re = DIM_RE.get_or_init(|| {
        Regex::new(r"Stream.*Video:.*?(\d{2,5})x(\d{2,5})").unwrap()
    });

    let duration = dur_re
        .captures(&stderr)
        .and_then(|c| {
            let h: f64 = c[1].parse().ok()?;
            let m: f64 = c[2].parse().ok()?;
            let s: f64 = c[3].parse().ok()?;
            Some(h * 3600.0 + m * 60.0 + s)
        })
        .unwrap_or(0.0);

    let (width, height) = dim_re
        .captures(&stderr)
        .and_then(|c| Some((c[1].parse().ok()?, c[2].parse().ok()?)))
        .unwrap_or((1920, 1080));

    if duration <= 0.0 {
        return Err(format!(
            "Could not read media duration from {}",
            path.display()
        ));
    }

    Ok(MediaInfo {
        width,
        height,
        duration,
    })
}

pub fn scan_audio_db<F>(path: &Path, duration: f64, mut on_progress: F) -> Result<Vec<f32>, String>
where
    F: FnMut(f64),
{
    let ff = bins::ffmpeg_path();
    let mut child = bins::cmd(&ff)
        .args(["-hide_banner", "-loglevel", "error", "-i"])
        .arg(path)
        .args(["-vn", "-ac", "1", "-ar", "4000", "-f", "s16le", "pipe:1"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn ffmpeg audio scan: {e}"))?;

    let mut stdout = child.stdout.take().ok_or("Missing ffmpeg stdout")?;
    // 4000 samples/sec * 2 bytes = 8000 bytes per second
    const CHUNK_BYTES: usize = 8000;
    let mut buf = vec![0u8; CHUNK_BYTES];
    let mut db_series = Vec::new();
    let expected_secs = duration.max(1.0);

    loop {
        let mut filled = 0;
        while filled < CHUNK_BYTES {
            let n = stdout
                .read(&mut buf[filled..])
                .map_err(|e| format!("Audio read error: {e}"))?;
            if n == 0 {
                break;
            }
            filled += n;
        }
        if filled < 2 {
            break;
        }
        let samples = filled / 2;
        let mut sum_sq = 0.0f64;
        for i in 0..samples {
            let s = i16::from_le_bytes([buf[i * 2], buf[i * 2 + 1]]) as f64 / 32768.0;
            sum_sq += s * s;
        }
        let rms = (sum_sq / samples as f64).sqrt().max(1e-5);
        let db = (20.0 * rms.log10()) as f32;
        db_series.push(db.clamp(-80.0, 0.0));
        if db_series.len() % 10 == 0 {
            on_progress((db_series.len() as f64 / expected_secs * 100.0).min(99.0));
        }
    }

    let status = child.wait().map_err(|e| e.to_string())?;
    if !status.success() && db_series.is_empty() {
        return Err("FFmpeg audio scan failed (file may have no audio track)".to_string());
    }
    on_progress(100.0);
    Ok(db_series)
}

/// Returns absolute [start, end] intervals (max 8) where audio dB > rolling 30s mean + 6 dB.
pub fn spikes(series: &[f32], start_sec: f64, end_sec: f64) -> Vec<[f64; 2]> {
    if series.is_empty() || end_sec <= start_sec {
        return Vec::new();
    }
    let s_idx = (start_sec.floor().max(0.0) as usize).min(series.len() - 1);
    let e_idx = (end_sec.ceil() as usize).min(series.len());
    if e_idx <= s_idx {
        return Vec::new();
    }

    let mut raw_intervals: Vec<[f64; 2]> = Vec::new();
    for i in s_idx..e_idx {
        let lo = i.saturating_sub(15);
        let hi = (i + 15).min(series.len());
        let mean = series[lo..hi].iter().sum::<f32>() / (hi - lo) as f32;
        if series[i] > mean + 6.0 {
            let a = i as f64;
            let b = (i + 1) as f64;
            if let Some(last) = raw_intervals.last_mut() {
                if a <= last[1] + 0.5 {
                    last[1] = b;
                    continue;
                }
            }
            raw_intervals.push([a, b]);
        }
    }
    raw_intervals.truncate(8);
    raw_intervals
}
