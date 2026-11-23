use crate::audio;
use crate::bins;
use crate::captions;
use crate::download;
use crate::encode;
use crate::models::{Clip, ExportDonePayload, ExportErrorPayload, ExportProgressPayload, Project, Rect, Settings};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tauri::{AppHandle, Emitter, Manager};

pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "clip".to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

fn even(v: f64, min_v: u32, max_v: u32) -> u32 {
    let r = (v.round() as i64).clamp(min_v as i64, max_v as i64);
    let e = (r / 2) * 2;
    (e as u32).max(min_v)
}

fn rect_px(r: &Rect, src_w: u32, src_h: u32) -> (u32, u32, u32, u32) {
    let w = even(r.w * src_w as f64, 16, src_w);
    let h = even(r.h * src_h as f64, 16, src_h);
    let x = even(r.x * src_w as f64, 0, src_w.saturating_sub(w));
    let y = even(r.y * src_h as f64, 0, src_h.saturating_sub(h));
    (w, h, x, y)
}

fn zoom_filter(zoom: &[[f64; 2]], clip_start: f64, out_w: u32, out_h: u32) -> String {
    if zoom.is_empty() {
        return String::new();
    }
    let terms: Vec<String> = zoom
        .iter()
        .filter_map(|&[a, b]| {
            let ra = (a - clip_start).max(0.0);
            let rb = (b - clip_start).max(ra + 0.2);
            Some(format!(
                "clip((it-{ra:.2})/0.15,0,1)*clip(({rb:.2}+0.4-it)/0.4,0,1)"
            ))
        })
        .collect();
    if terms.is_empty() {
        return String::new();
    }
    let sum_expr = terms.join("+");
    format!(
        ",zoompan=z='1+0.12*min(1,{sum_expr})':x='iw/2-(iw/zoom/2)':y='ih/2-(ih/zoom/2)':d=1:s={out_w}x{out_h}:fps=30"
    )
}

pub fn build_filter_graph(
    clip: &Clip,
    src_w: u32,
    src_h: u32,
    bleep: bool,
) -> (String, bool) {
    let (fw, fh, fx, fy) = rect_px(&clip.layout.face, src_w, src_h);
    let (gw, gh, gx, gy) = rect_px(&clip.layout.game, src_w, src_h);
    let dur = (clip.end - clip.start).max(0.5);

    let video_graph = match clip.layout.mode.as_str() {
        "floating" => {
            let zf = zoom_filter(&clip.zoom, clip.start, 420, 420);
            format!(
                "[0:v]split=2[a][b];\
[b]crop={gw}:{gh}:{gx}:{gy},scale=1080:1920:force_original_aspect_ratio=increase,crop=1080:1920[bg];\
[a]crop={fw}:{fh}:{fx}:{fy},scale=420:420:force_original_aspect_ratio=increase,crop=420:420{zf},format=rgba,\
geq=r='r(X,Y)':g='g(X,Y)':b='b(X,Y)':a='255*lte(hypot(max(0,max(36-X,X-383)),max(0,max(36-Y,Y-383))),36)'[face];\
[bg][face]overlay=600:140[v0];\
[v0]subtitles=clip.ass:fontsdir=.[vout]"
            )
        }
        "blur" => {
            format!(
                "[0:v]split=2[a][b];\
[a]scale=270:480:force_original_aspect_ratio=increase,crop=270:480,gblur=sigma=12,scale=1080:1920[bg];\
[b]crop={gw}:{gh}:{gx}:{gy},scale=1080:-2[fg];\
[bg][fg]overlay=0:(H-h)/2[v0];\
[v0]subtitles=clip.ass:fontsdir=.[vout]"
            )
        }
        _ => {
            let zf = zoom_filter(&clip.zoom, clip.start, 1080, 672);
            format!(
                "[0:v]split=2[a][b];\
[a]crop={fw}:{fh}:{fx}:{fy},scale=1080:672:force_original_aspect_ratio=increase,crop=1080:672{zf}[face];\
[b]crop={gw}:{gh}:{gx}:{gy},scale=1080:1248:force_original_aspect_ratio=increase,crop=1080:1248[game];\
[face][game]vstack[v0];\
[v0]subtitles=clip.ass:fontsdir=.[vout]"
            )
        }
    };

    let censored_ranges: Vec<String> = if bleep {
        clip.words
            .iter()
            .filter(|w| w.kind == "censored" && w.end > clip.start && w.start < clip.end)
            .map(|w| {
                let a = (w.start - clip.start).max(0.0);
                let b = (w.end - clip.start).min(dur).max(a + 0.05);
                format!("between(t,{a:.2},{b:.2})")
            })
            .collect()
    } else {
        Vec::new()
    };

    if censored_ranges.is_empty() {
        (video_graph, false)
    } else {
        let enable = censored_ranges.join("+");
        let audio_graph = format!(
            ";[0:a]volume=0:enable='{enable}'[am];\
sine=frequency=1000:sample_rate=48000:duration={dur:.2},volume=0.25,volume=0:enable='not({enable})'[bp];\
[am][bp]amix=inputs=2:duration=first:normalize=0[aout]"
        );
        (format!("{video_graph}{audio_graph}"), true)
    }
}

fn find_font_path(app: &AppHandle) -> Option<PathBuf> {
    if let Ok(res_dir) = app.path().resource_dir() {
        let p = res_dir.join("resources/fonts/Montserrat-Black.ttf");
        if p.exists() {
            return Some(p);
        }
        let p2 = res_dir.join("Montserrat-Black.ttf");
        if p2.exists() {
            return Some(p2);
        }
    }
    let dev = PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/resources/fonts/Montserrat-Black.ttf"
    ));
    if dev.exists() {
        Some(dev)
    } else {
        None
    }
}

fn run_ffmpeg_export(
    app: &AppHandle,
    clip_id: &str,
    job_dir: &Path,
    input_path: &Path,
    ss: f64,
    dur: f64,
    has_audio_out: bool,
    encoder: &str,
    out_path: &Path,
) -> Result<(), String> {
    let ff = bins::ffmpeg_path();
    let enc_args = encode::encoder_args(encoder);

    let mut cmd = bins::cmd(&ff);
    cmd.current_dir(job_dir)
        .args(["-hide_banner", "-y", "-ss", &format!("{ss:.3}"), "-t", &format!("{dur:.3}"), "-i"])
        .arg(input_path)
        .args(["-/filter_complex", "graph.txt", "-map", "[vout]"]);

    if has_audio_out {
        cmd.args(["-map", "[aout]"]);
    } else {
        cmd.args(["-map", "0:a?"]);
    }

    cmd.args(enc_args)
        .args([
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "160k",
            "-movflags",
            "+faststart",
            "-progress",
            "pipe:1",
            "-nostats",
        ])
        .arg(out_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| format!("Failed to start ffmpeg: {e}"))?;
    let dur_us = (dur * 1_000_000.0).max(1.0);

    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            if let Some(val) = line.strip_prefix("out_time_us=") {
                if let Ok(us) = val.trim().parse::<f64>() {
                    let pct = ((us / dur_us) * 100.0).clamp(0.0, 99.0);
                    let _ = app.emit(
                        "export-progress",
                        ExportProgressPayload {
                            clip_id: clip_id.to_string(),
                            pct,
                            status: format!("Encoding ({encoder})"),
                        },
                    );
                }
            }
        }
    }

    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let tail: Vec<&str> = err.lines().rev().take(6).collect();
        let msg = tail.into_iter().rev().collect::<Vec<_>>().join(" | ");
        return Err(format!("FFmpeg failed: {msg}"));
    }
    Ok(())
}

pub fn export_clip(
    app: &AppHandle,
    project: &Project,
    clip: &Clip,
    settings: &Settings,
    font_path: Option<&Path>,
) -> Result<PathBuf, String> {
    let _ = app.emit(
        "export-progress",
        ExportProgressPayload {
            clip_id: clip.id.clone(),
            pct: 2.0,
            status: "Preparing...".to_string(),
        },
    );

    let (input_path, ss) = if project.source_type == "youtube" {
        let needs_dl = match &clip.segment {
            Some(seg) => {
                !Path::new(&seg.path).exists() || clip.start < seg.start || clip.end > seg.end
            }
            None => true,
        };
        if needs_dl {
            let _ = app.emit(
                "export-progress",
                ExportProgressPayload {
                    clip_id: clip.id.clone(),
                    pct: 5.0,
                    status: "Downloading segment...".to_string(),
                },
            );
            let seg = download::download_segment(
                app,
                &project.id,
                &clip.id,
                &project.source,
                Path::new(&project.cache_dir),
                clip.start,
                clip.end,
            )?;
            (PathBuf::from(&seg.path), (clip.start - seg.offset).max(0.0))
        } else {
            let seg = clip.segment.as_ref().unwrap();
            (PathBuf::from(&seg.path), (clip.start - seg.offset).max(0.0))
        }
    } else {
        (PathBuf::from(&project.source), clip.start.max(0.0))
    };

    let info = audio::probe_media_info(&input_path)?;
    let (src_w, src_h) = (info.width, info.height);
    let dur = (clip.end - clip.start).max(0.5);

    let proj_slug = slugify(&project.title);
    let clip_slug = slugify(&clip.title);
    let out_dir = PathBuf::from(&settings.output_dir).join(&proj_slug);
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let out_path = out_dir.join(format!("{:02}-{clip_slug}.mp4", clip.rank));

    let job_dir = PathBuf::from(&project.cache_dir).join(format!("job-{}", clip.id));
    std::fs::create_dir_all(&job_dir).map_err(|e| e.to_string())?;

    if let Some(fp) = font_path {
        let _ = std::fs::copy(fp, job_dir.join("Montserrat-Black.ttf"));
    }

    let ass_content = captions::build_ass(
        &clip.words,
        clip.start,
        clip.end,
        &clip.layout.mode,
        &settings.watermark,
    );
    std::fs::write(job_dir.join("clip.ass"), ass_content).map_err(|e| e.to_string())?;

    let (graph, has_audio_out) = build_filter_graph(clip, src_w, src_h, settings.bleep);
    std::fs::write(job_dir.join("graph.txt"), &graph).map_err(|e| e.to_string())?;

    let enc = encode::detect_encoder();
    let res = run_ffmpeg_export(
        app,
        &clip.id,
        &job_dir,
        &input_path,
        ss,
        dur,
        has_audio_out,
        &enc,
        &out_path,
    );

    if let Err(first_err) = res {
        if enc != "libx264" {
            let _ = app.emit(
                "export-progress",
                ExportProgressPayload {
                    clip_id: clip.id.clone(),
                    pct: 10.0,
                    status: "Retrying on CPU (libx264)...".to_string(),
                },
            );
            run_ffmpeg_export(
                app,
                &clip.id,
                &job_dir,
                &input_path,
                ss,
                dur,
                has_audio_out,
                "libx264",
                &out_path,
            )
            .map_err(|e| format!("{first_err} | Fallback failed: {e}"))?;
        } else {
            return Err(first_err);
        }
    }

    // Append to titles.txt
    let titles_file = out_dir.join("titles.txt");
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&titles_file)
    {
        let _ = writeln!(
            f,
            "=== #{:02} {} ===\n{}\n{}\n",
            clip.rank,
            out_path.file_name().unwrap_or_default().to_string_lossy(),
            clip.title,
            clip.hashtags.join(" ")
        );
    }

    let _ = std::fs::remove_dir_all(&job_dir);
    Ok(out_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{CaptionWord, ClipSignals, Layout, Rect, Watermark};

    #[test]
    #[ignore]
    fn smoke_test_ffmpeg_export_graphs() {
        let scratch = std::env::temp_dir().join("clipit_smoke_test");
        let _ = std::fs::remove_dir_all(&scratch);
        std::fs::create_dir_all(&scratch).unwrap();

        let ff = bins::ffmpeg_path();
        let test_mp4 = scratch.join("test.mp4");
        let gen = bins::cmd(&ff)
            .args([
                "-hide_banner",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=s=1920x1080:r=30:d=6",
                "-f",
                "lavfi",
                "-i",
                "sine=f=440:d=6",
                "-shortest",
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-c:a",
                "aac",
            ])
            .arg(&test_mp4)
            .output()
            .unwrap();
        assert!(
            gen.status.success(),
            "testsrc2 gen failed: {}",
            String::from_utf8_lossy(&gen.stderr)
        );

        let font_dev = PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/resources/fonts/Montserrat-Black.ttf"
        ));
        if font_dev.exists() {
            std::fs::copy(&font_dev, scratch.join("Montserrat-Black.ttf")).unwrap();
        }

        let words = vec![
            CaptionWord {
                start: 1.0,
                end: 1.6,
                text: "panik".into(),
                kind: "hype".into(),
            },
            CaptionWord {
                start: 1.6,
                end: 2.2,
                text: "a****g".into(),
                kind: "censored".into(),
            },
        ];
        let wm = Watermark {
            enabled: true,
            text: "@clipit".into(),
            position: "top".into(),
        };

        for mode in ["split", "floating", "blur"] {
            let clip = Clip {
                id: format!("smoke-{mode}"),
                rank: 1,
                start: 0.5,
                end: 4.5,
                score: 99,
                signals: ClipSignals {
                    heat: 1.0,
                    chat: 0.5,
                    audio: 0.5,
                },
                title: "Smoke Test".into(),
                hashtags: vec!["#fyp".into()],
                words: words.clone(),
                layout: Layout {
                    mode: mode.into(),
                    face: Rect {
                        x: 0.72,
                        y: 0.03,
                        w: 0.26,
                        h: 0.30,
                    },
                    game: Rect {
                        x: 0.125,
                        y: 0.0,
                        w: 0.75,
                        h: 1.0,
                    },
                },
                zoom: vec![[1.0, 2.0]],
                segment: None,
                selected: true,
            };

            let ass = captions::build_ass(&clip.words, clip.start, clip.end, mode, &wm);
            std::fs::write(scratch.join("clip.ass"), ass).unwrap();
            let (graph, has_aout) = build_filter_graph(&clip, 1920, 1080, true);
            std::fs::write(scratch.join("graph.txt"), &graph).unwrap();

            let out_mp4 = scratch.join(format!("out_{mode}.mp4"));
            let mut cmd = bins::cmd(&ff);
            cmd.current_dir(&scratch)
                .args(["-hide_banner", "-y", "-ss", "0.5", "-t", "4.0", "-i"])
                .arg(&test_mp4)
                .args(["-/filter_complex", "graph.txt", "-map", "[vout]"]);
            if has_aout {
                cmd.args(["-map", "[aout]"]);
            } else {
                cmd.args(["-map", "0:a?"]);
            }
            cmd.args([
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
            ])
            .arg(&out_mp4);

            let res = cmd.output().unwrap();
            assert!(
                res.status.success(),
                "mode {mode} ffmpeg failed:\n{}",
                String::from_utf8_lossy(&res.stderr)
            );
            let info = audio::probe_media_info(&out_mp4).unwrap();
            assert_eq!((info.width, info.height), (1080, 1920));
        }

        let _ = std::fs::remove_dir_all(&scratch);
    }
}

pub fn spawn_batch_export(
    app: AppHandle,
    project: Project,
    clip_ids: Vec<String>,
    settings: Settings,
) {
    std::thread::spawn(move || {
        let font_path = find_font_path(&app);
        for cid in clip_ids {
            let Some(clip) = project.clips.iter().find(|c| c.id == cid) else {
                continue;
            };
            match export_clip(&app, &project, clip, &settings, font_path.as_deref()) {
                Ok(path) => {
                    let _ = app.emit(
                        "export-progress",
                        ExportProgressPayload {
                            clip_id: cid.clone(),
                            pct: 100.0,
                            status: "Done".to_string(),
                        },
                    );
                    let _ = app.emit(
                        "export-done",
                        ExportDonePayload {
                            clip_id: cid,
                            path: path.to_string_lossy().to_string(),
                        },
                    );
                }
                Err(msg) => {
                    let _ = app.emit(
                        "export-error",
                        ExportErrorPayload {
                            clip_id: cid,
                            message: msg,
                        },
                    );
                }
            }
        }
    });
}
