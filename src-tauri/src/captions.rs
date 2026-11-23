use crate::models::{CaptionLine, CaptionWord, SlangDict, Watermark};
use regex::Regex;
use serde_json::Value;

pub fn parse_json3(content: &str) -> Result<Vec<CaptionWord>, String> {
    let v: Value = serde_json::from_str(content).map_err(|e| format!("Invalid json3: {e}"))?;
    let events = v
        .get("events")
        .and_then(|e| e.as_array())
        .ok_or_else(|| "Missing events array in json3".to_string())?;

    let mut raw: Vec<CaptionWord> = Vec::new();
    for ev in events {
        let Some(t_start_ms) = ev.get("tStartMs").and_then(|x| x.as_f64()) else {
            continue;
        };
        let d_duration_ms = ev
            .get("dDurationMs")
            .and_then(|x| x.as_f64())
            .unwrap_or(2000.0);
        let ev_end_s = (t_start_ms + d_duration_ms) / 1000.0;

        let Some(segs) = ev.get("segs").and_then(|s| s.as_array()) else {
            continue;
        };
        let mut ev_words: Vec<CaptionWord> = Vec::new();
        for seg in segs {
            let Some(utf8) = seg.get("utf8").and_then(|u| u.as_str()) else {
                continue;
            };
            let cleaned = utf8.replace('\n', " ");
            let trimmed = cleaned.trim();
            if trimmed.is_empty() {
                continue;
            }
            let offset_ms = seg.get("tOffsetMs").and_then(|o| o.as_f64()).unwrap_or(0.0);
            let start_s = (t_start_ms + offset_ms) / 1000.0;
            for part in trimmed.split_whitespace() {
                ev_words.push(CaptionWord {
                    start: start_s,
                    end: ev_end_s,
                    text: part.to_string(),
                    kind: "normal".to_string(),
                });
            }
        }
        // Set each word's end to next word's start inside event
        for i in 0..ev_words.len() {
            if i + 1 < ev_words.len() {
                let next_start = ev_words[i + 1].start;
                if next_start > ev_words[i].start {
                    ev_words[i].end = next_start;
                } else {
                    // Multiple words in same seg: distribute evenly
                    let count = ev_words.len() as f64;
                    let span = (ev_end_s - ev_words[i].start).max(0.2);
                    let step = span / count;
                    for (j, w) in ev_words.iter_mut().enumerate() {
                        let base = w.start;
                        w.start = base + j as f64 * step;
                        w.end = w.start + step;
                    }
                    break;
                }
            }
        }
        raw.extend(ev_words);
    }

    // Clamp overlaps between adjacent events
    for i in 0..raw.len().saturating_sub(1) {
        if raw[i].end > raw[i + 1].start && raw[i + 1].start > raw[i].start {
            raw[i].end = raw[i + 1].start;
        }
        if raw[i].end <= raw[i].start {
            raw[i].end = raw[i].start + 0.15;
        }
    }
    Ok(raw)
}

fn parse_srt_time(s: &str) -> Option<f64> {
    let s = s.trim().replace(',', ".");
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let h: f64 = parts[0].parse().ok()?;
    let m: f64 = parts[1].parse().ok()?;
    let sec: f64 = parts[2].parse().ok()?;
    Some(h * 3600.0 + m * 60.0 + sec)
}

pub fn parse_srt(content: &str) -> Result<Vec<CaptionWord>, String> {
    let normalized = content.replace("\r\n", "\n");
    let mut words = Vec::new();
    for block in normalized.split("\n\n") {
        let lines: Vec<&str> = block.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if lines.len() < 2 {
            continue;
        }
        let time_idx = if lines[0].contains("-->") { 0 } else { 1 };
        if time_idx >= lines.len() || !lines[time_idx].contains("-->") {
            continue;
        }
        let mut split = lines[time_idx].split("-->");
        let Some(start) = split.next().and_then(parse_srt_time) else {
            continue;
        };
        let Some(end) = split
            .next()
            .and_then(|x| x.split_whitespace().next())
            .and_then(parse_srt_time)
        else {
            continue;
        };
        let text = lines[(time_idx + 1)..].join(" ");
        let tokens: Vec<&str> = text.split_whitespace().collect();
        if tokens.is_empty() {
            continue;
        }
        let step = ((end - start).max(0.2)) / tokens.len() as f64;
        for (i, tok) in tokens.iter().enumerate() {
            let ws = start + i as f64 * step;
            words.push(CaptionWord {
                start: ws,
                end: ws + step,
                text: (*tok).to_string(),
                kind: "normal".to_string(),
            });
        }
    }
    Ok(words)
}

fn mask_word(w: &str) -> String {
    let mut chars = w.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let rest_len = chars.count().max(1);
    format!("{}{}", first, "*".repeat(rest_len))
}

pub fn apply_slang_dict(words: &[CaptionWord], dict: &SlangDict) -> Vec<CaptionWord> {
    if words.is_empty() {
        return Vec::new();
    }
    // Join words and track original word boundaries to support multi-word replacements
    let mut joined = String::new();
    let mut spans: Vec<(usize, usize, f64, f64)> = Vec::with_capacity(words.len());
    for (i, w) in words.iter().enumerate() {
        if i > 0 {
            joined.push(' ');
        }
        let s = joined.len();
        joined.push_str(&w.text);
        let e = joined.len();
        spans.push((s, e, w.start, w.end));
    }

    // Apply replacements over joined text and map back
    let mut updated_words = words.to_vec();
    for rep in &dict.replacements {
        if rep.from.trim().is_empty() {
            continue;
        }
        let pattern = format!(r"(?i)\b{}\b", regex::escape(rep.from.trim()));
        let Ok(re) = Regex::new(&pattern) else {
            continue;
        };
        let from_toks: Vec<&str> = rep.from.split_whitespace().collect();
        let to_toks: Vec<&str> = rep.to.split_whitespace().collect();
        if from_toks.is_empty() {
            continue;
        }
        if from_toks.len() == 1 && to_toks.len() == 1 {
            for w in &mut updated_words {
                if re.is_match(&w.text) {
                    w.text = re.replace_all(&w.text, rep.to.as_str()).to_string();
                }
            }
        } else {
            // Multi-word replacement across consecutive tokens
            let mut i = 0;
            while i + from_toks.len() <= updated_words.len() {
                let slice_joined = updated_words[i..i + from_toks.len()]
                    .iter()
                    .map(|w| w.text.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                if slice_joined.eq_ignore_ascii_case(rep.from.trim()) {
                    let start = updated_words[i].start;
                    let end = updated_words[i + from_toks.len() - 1].end;
                    let step = ((end - start).max(0.1)) / to_toks.len().max(1) as f64;
                    let replacement: Vec<CaptionWord> = to_toks
                        .iter()
                        .enumerate()
                        .map(|(k, t)| CaptionWord {
                            start: start + k as f64 * step,
                            end: start + (k + 1) as f64 * step,
                            text: (*t).to_string(),
                            kind: "normal".to_string(),
                        })
                        .collect();
                    updated_words.splice(i..i + from_toks.len(), replacement);
                    i += to_toks.len();
                } else {
                    i += 1;
                }
            }
        }
    }

    let hype_lower: Vec<String> = dict.hype.iter().map(|s| s.to_lowercase()).collect();
    let prof_lower: Vec<String> = dict.profanity.iter().map(|s| s.to_lowercase()).collect();

    for w in &mut updated_words {
        let clean = w
            .text
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if prof_lower.iter().any(|p| p == &clean) {
            w.text = mask_word(&w.text);
            w.kind = "censored".to_string();
        } else if hype_lower.iter().any(|h| clean.contains(h)) {
            w.kind = "hype".to_string();
        }
    }

    updated_words
}

pub fn caption_signal_series(words: &[CaptionWord], duration: f64) -> Vec<f32> {
    let total_secs = duration.ceil().max(1.0) as usize;
    let mut series = vec![0.0f32; total_secs];
    if words.is_empty() {
        return series;
    }
    let re = crate::chat::hype_regex();
    for w in words {
        let sec = (w.start.floor().max(0.0) as usize).min(total_secs - 1);
        let boost = if w.kind == "hype" || w.kind == "censored" || re.is_match(&w.text) {
            3.5
        } else {
            1.0
        };
        series[sec] += boost;
    }
    series
}

pub fn group_caption_lines(words: &[CaptionWord]) -> Vec<CaptionLine> {
    let mut lines: Vec<CaptionLine> = Vec::new();
    let mut cur: Vec<CaptionWord> = Vec::new();

    for w in words {
        let should_break = if let Some(first) = cur.first() {
            let last = cur.last().unwrap();
            cur.len() >= 3 || (w.end - first.start) > 1.6 || (w.start - last.end) > 0.6
        } else {
            false
        };
        if should_break {
            let start = cur.first().unwrap().start;
            let end = cur.last().unwrap().end;
            lines.push(CaptionLine {
                start,
                end,
                words: std::mem::take(&mut cur),
            });
        }
        cur.push(w.clone());
    }
    if !cur.is_empty() {
        let start = cur.first().unwrap().start;
        let end = cur.last().unwrap().end;
        lines.push(CaptionLine {
            start,
            end,
            words: cur,
        });
    }
    lines
}

fn format_ass_time(sec: f64) -> String {
    let s = sec.max(0.0);
    let h = (s / 3600.0).floor() as u32;
    let m = ((s % 3600.0) / 60.0).floor() as u32;
    let rem = s % 60.0;
    let whole = rem.floor() as u32;
    let cs = ((rem - whole as f64) * 100.0).round().min(99.0) as u32;
    format!("{h}:{m:02}:{whole:02}.{cs:02}")
}

fn escape_ass_text(s: &str) -> String {
    s.replace('{', "(").replace('}', ")")
}

pub fn build_ass(
    words: &[CaptionWord],
    clip_start: f64,
    clip_end: f64,
    layout_mode: &str,
    watermark: &Watermark,
) -> String {
    let margin_v = if layout_mode == "split" { 520 } else { 420 };
    // ASS BGR hex: Stabilo yellow #FFE14D -> &H004DE1FF&, Red #FF6B5B -> &H005B6BFF&, White -> &H00FFFFFF&
    let mut out = format!(
        "[Script Info]\n\
ScriptType: v4.00+\n\
PlayResX: 1080\n\
PlayResY: 1920\n\
WrapStyle: 2\n\
ScaledBorderAndShadow: yes\n\
\n\
[V4+ Styles]\n\
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n\
Style: Default,Montserrat Black,92,&H004DE1FF,&H00FFFFFF,&H00000000,&H00000000,-1,0,0,0,100,100,0,0,1,6,0,2,40,40,{margin_v},1\n\
Style: Watermark,Montserrat Black,44,&H80FFFFFF,&H80FFFFFF,&H80000000,&H00000000,-1,0,0,0,100,100,0,0,1,3,0,8,40,40,48,1\n\
\n\
[Events]\n\
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n"
    );

    let clip_words: Vec<CaptionWord> = words
        .iter()
        .filter(|w| w.end > clip_start && w.start < clip_end)
        .map(|w| CaptionWord {
            start: (w.start - clip_start).max(0.0),
            end: (w.end - clip_start).min(clip_end - clip_start).max(0.05),
            text: w.text.clone(),
            kind: w.kind.clone(),
        })
        .collect();

    let lines = group_caption_lines(&clip_words);
    for line in lines {
        let start_s = format_ass_time(line.start);
        let end_s = format_ass_time(line.end.max(line.start + 0.1));
        let mut text = String::new();
        for (i, w) in line.words.iter().enumerate() {
            if i > 0 {
                text.push(' ');
            }
            let cs = (((w.end - w.start) * 100.0).round() as i64).max(5);
            let upper = escape_ass_text(&w.text.to_uppercase());
            match w.kind.as_str() {
                "hype" => text.push_str(&format!("{{\\kf{cs}\\1c&H004DE1FF&}}{upper}")),
                "censored" => text.push_str(&format!("{{\\kf{cs}\\1c&H005B6BFF&}}{upper}")),
                _ => text.push_str(&format!("{{\\kf{cs}}}{upper}")),
            }
        }
        out.push_str(&format!(
            "Dialogue: 0,{start_s},{end_s},Default,,0,0,0,,{text}\n"
        ));
    }

    if watermark.enabled && !watermark.text.trim().is_empty() {
        let dur = (clip_end - clip_start).max(0.5);
        let align_tag = if watermark.position == "bottom" {
            "{\\an2}"
        } else {
            "{\\an8}"
        };
        let wm_text = escape_ass_text(watermark.text.trim());
        out.push_str(&format!(
            "Dialogue: 1,0:00:00.00,{},Watermark,,0,0,0,,{}{}\n",
            format_ass_time(dur),
            align_tag,
            wm_text
        ));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::SlangReplacement;

    #[test]
    fn parses_json3_words() {
        let j = r#"{"events":[{"tStartMs":1000,"dDurationMs":1500,"segs":[{"utf8":"Halo","tOffsetMs":0},{"utf8":" guys","tOffsetMs":500}]}]}"#;
        let w = parse_json3(j).unwrap();
        assert_eq!(w.len(), 2);
        assert_eq!(w[0].text, "Halo");
        assert!((w[0].start - 1.0).abs() < 1e-6);
        assert!((w[0].end - 1.5).abs() < 1e-6);
        assert_eq!(w[1].text, "guys");
    }

    #[test]
    fn parses_srt_words() {
        let srt = "1\n00:00:01,000 --> 00:00:03,000\nHalo bocil kematian\n\n";
        let w = parse_srt(srt).unwrap();
        assert_eq!(w.len(), 3);
        assert_eq!(w[1].text, "bocil");
    }

    #[test]
    fn applies_slang_and_profanity() {
        let words = vec![
            CaptionWord { start: 0.0, end: 0.4, text: "bocil".into(), kind: "normal".into() },
            CaptionWord { start: 0.4, end: 0.8, text: "ke".into(), kind: "normal".into() },
            CaptionWord { start: 0.8, end: 1.2, text: "matian".into(), kind: "normal".into() },
            CaptionWord { start: 1.2, end: 1.6, text: "anjing".into(), kind: "normal".into() },
        ];
        let dict = SlangDict {
            replacements: vec![SlangReplacement {
                from: "bocil ke matian".into(),
                to: "bocil kematian".into(),
            }],
            hype: vec!["bocil".into()],
            profanity: vec!["anjing".into()],
        };
        let res = apply_slang_dict(&words, &dict);
        assert_eq!(res.len(), 3);
        assert_eq!(res[0].text, "bocil");
        assert_eq!(res[0].kind, "hype");
        assert_eq!(res[1].text, "kematian");
        assert_eq!(res[2].kind, "censored");
        assert!(res[2].text.starts_with("a*"));
    }

    #[test]
    fn builds_ass_with_kf_tags() {
        let words = vec![
            CaptionWord { start: 10.0, end: 10.5, text: "panik".into(), kind: "hype".into() },
            CaptionWord { start: 10.5, end: 11.0, text: "bang".into(), kind: "normal".into() },
        ];
        let wm = Watermark { enabled: false, text: "".into(), position: "top".into() };
        let ass = build_ass(&words, 10.0, 20.0, "split", &wm);
        assert!(ass.contains("\\kf50"));
        assert!(ass.contains("0:00:00.00,0:00:01.00"));
        assert!(ass.contains("PANIK"));
    }
}
