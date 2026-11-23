use crate::models::{ClipSignals, SignalsData, Weights};

#[derive(Debug, Clone)]
pub struct RankedWindow {
    pub rank: usize,
    pub start: f64,
    pub end: f64,
    pub score: u32,
    pub signals: ClipSignals,
}

fn rolling_mean(series: &[f32], window: usize) -> Vec<f32> {
    let n = series.len();
    if n == 0 {
        return Vec::new();
    }
    let half = window / 2;
    let mut prefix = Vec::with_capacity(n + 1);
    prefix.push(0.0f64);
    for &v in series {
        prefix.push(prefix.last().unwrap() + v as f64);
    }
    (0..n)
        .map(|i| {
            let lo = i.saturating_sub(half);
            let hi = (i + half + 1).min(n);
            ((prefix[hi] - prefix[lo]) / (hi - lo) as f64) as f32
        })
        .collect()
}

pub fn normalize_heat(heat: &[f32]) -> Vec<f32> {
    heat.iter().map(|&v| v.clamp(0.0, 1.0)).collect()
}

pub fn normalize_chat(chat: &[f32], chat_hype: &[f32]) -> Vec<f32> {
    if chat.is_empty() {
        return Vec::new();
    }
    let base = rolling_mean(chat, 300);
    let max_hype = chat_hype
        .iter()
        .copied()
        .fold(0.0f32, f32::max)
        .max(1.0);
    chat.iter()
        .enumerate()
        .map(|(i, &mps)| {
            let b = base[i].max(0.2);
            let spike = ((mps / b) / 3.0).clamp(0.0, 1.0);
            let h = chat_hype.get(i).copied().unwrap_or(0.0) / max_hype;
            (0.7 * spike + 0.3 * h).clamp(0.0, 1.0)
        })
        .collect()
}

pub fn normalize_audio(audio_db: &[f32]) -> Vec<f32> {
    if audio_db.is_empty() {
        return Vec::new();
    }
    let base = rolling_mean(audio_db, 60);
    audio_db
        .iter()
        .enumerate()
        .map(|(i, &db)| ((db - base[i]) / 12.0).clamp(0.0, 1.0))
        .collect()
}

pub fn normalize_caption(caption: &[f32]) -> Vec<f32> {
    if caption.is_empty() {
        return Vec::new();
    }
    let base = rolling_mean(caption, 120);
    caption
        .iter()
        .enumerate()
        .map(|(i, &val)| {
            let b = base[i].max(0.5);
            ((val / b - 1.0) / 2.5).clamp(0.0, 1.0)
        })
        .collect()
}

pub fn score_windows(
    signals: &SignalsData,
    duration: f64,
    weights: &Weights,
    clip_length: u32,
    max_clips: usize,
) -> Vec<RankedWindow> {
    let total_secs = duration.ceil().max(1.0) as usize;
    let len = (clip_length as usize).max(10).min(total_secs);

    let has_heat = !signals.heat.is_empty();
    let has_chat = !signals.chat.is_empty();
    let has_audio = !signals.audio.is_empty();
    let has_caption = !signals.caption.is_empty() && signals.caption.iter().any(|&v| v > 0.0);

    if !has_heat && !has_chat && !has_audio && !has_caption {
        return Vec::new();
    }

    let nh = if has_heat {
        normalize_heat(&signals.heat)
    } else {
        vec![0.0; total_secs]
    };
    let nc = if has_chat {
        normalize_chat(&signals.chat, &signals.chat_hype)
    } else {
        vec![0.0; total_secs]
    };
    let na = if has_audio {
        normalize_audio(&signals.audio)
    } else {
        vec![0.0; total_secs]
    };
    let ncap = if has_caption {
        normalize_caption(&signals.caption)
    } else {
        vec![0.0; total_secs]
    };

    let wh = if has_heat { weights.heat.max(0.0) } else { 0.0 };
    let wc = if has_chat { weights.chat.max(0.0) } else { 0.0 };
    let wa = if has_audio { weights.audio.max(0.0) } else { 0.0 };
    // Use caption density/hype when primary signals are missing, or as a 0.15 helper when heat is absent
    let wcap = if !has_heat && !has_chat && !has_audio {
        1.0
    } else if has_caption && !has_heat {
        0.15
    } else {
        0.0
    };
    let wsum = (wh + wc + wa + wcap).max(1e-6);

    let mut combined = vec![0.0f64; total_secs];
    for s in 0..total_secs {
        let vh = *nh.get(s).unwrap_or(&0.0) as f64;
        let vc = *nc.get(s).unwrap_or(&0.0) as f64;
        let va = *na.get(s).unwrap_or(&0.0) as f64;
        let vcap = *ncap.get(s).unwrap_or(&0.0) as f64;
        combined[s] = (wh * vh + wc * vc + wa * va + wcap * vcap) / wsum;
    }

    // Moving average over clip_length
    let mut prefix = Vec::with_capacity(total_secs + 1);
    prefix.push(0.0f64);
    for &v in &combined {
        prefix.push(prefix.last().unwrap() + v);
    }

    let mut candidates: Vec<(usize, f64)> = (0..=total_secs.saturating_sub(len))
        .map(|start| {
            let avg = (prefix[start + len] - prefix[start]) / len as f64;
            (start, avg)
        })
        .collect();

    candidates.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut picked: Vec<(usize, usize, f64)> = Vec::new();
    for (w_start, w_score) in candidates {
        if picked.len() >= max_clips {
            break;
        }
        // Find peak second inside this window
        let mut peak_s = w_start;
        let mut peak_v = -1.0f64;
        for s in w_start..(w_start + len).min(total_secs) {
            if combined[s] > peak_v {
                peak_v = combined[s];
                peak_s = s;
            }
        }
        // Place peak at 60% of clip
        let offset = (len as f64 * 0.6).round() as usize;
        let mut start = peak_s.saturating_sub(offset);
        if start + len > total_secs {
            start = total_secs.saturating_sub(len);
        }
        let end = (start + len).min(total_secs);

        let overlaps = picked
            .iter()
            .any(|&(ps, pe, _)| start < pe && end > ps);
        if !overlaps {
            picked.push((start, end, w_score));
        }
    }

    // Sort picked by score descending (already in order, keep consistent)
    let max_score = picked
        .iter()
        .map(|x| x.2)
        .fold(0.0f64, f64::max)
        .max(1e-6);

    picked
        .into_iter()
        .enumerate()
        .map(|(idx, (start, end, w_score))| {
            let count = (end - start).max(1) as f64;
            let mean_h = if has_heat {
                (start..end).map(|s| *nh.get(s).unwrap_or(&0.0) as f64).sum::<f64>() / count
            } else {
                0.0
            };
            let mean_c = if has_chat {
                (start..end).map(|s| *nc.get(s).unwrap_or(&0.0) as f64).sum::<f64>() / count
            } else {
                0.0
            };
            let mean_a = if has_audio {
                (start..end).map(|s| *na.get(s).unwrap_or(&0.0) as f64).sum::<f64>() / count
            } else {
                0.0
            };
            let score = (1.0 + 99.0 * (w_score / max_score)).round().clamp(1.0, 100.0) as u32;
            RankedWindow {
                rank: idx + 1,
                start: start as f64,
                end: (end as f64).min(duration),
                score,
                signals: ClipSignals {
                    heat: mean_h,
                    chat: mean_c,
                    audio: mean_a,
                },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_known_peak_without_overlap() {
        let mut heat = vec![0.05f32; 300];
        for s in 115..125 {
            heat[s] = 0.95;
        }
        for s in 235..245 {
            heat[s] = 0.70;
        }
        let sig = SignalsData {
            heat,
            chat: vec![],
            chat_hype: vec![],
            audio: vec![],
            caption: vec![],
        };
        let w = Weights {
            heat: 0.5,
            chat: 0.3,
            audio: 0.2,
        };
        let res = score_windows(&sig, 300.0, &w, 30, 5);
        assert!(!res.is_empty());
        assert_eq!(res[0].score, 100);
        // Peak around 120 should be inside first clip
        assert!(res[0].start <= 120.0 && res[0].end >= 120.0);
        // No overlaps
        for i in 0..res.len() {
            for j in (i + 1)..res.len() {
                assert!(res[i].end <= res[j].start || res[j].end <= res[i].start);
            }
        }
    }
}
