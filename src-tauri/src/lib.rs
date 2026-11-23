mod audio;
mod bins;
mod captions;
mod chat;
mod db;
mod download;
mod encode;
mod export;
mod models;
mod probe;
mod score;
mod titles;

use db::DbState;
use models::{
    CaptionLine, CaptionWord, Clip, MediaInfo, Preset, Project, ProjectSummary, Settings,
    SignalsData, Weights,
};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Manager, State};
use uuid::Uuid;

fn build_clips_from_signals(
    project: &Project,
    signals: &SignalsData,
    raw_words: &[CaptionWord],
    chat_msgs: &[(f64, String)],
    weights: &Weights,
    clip_length: u32,
    default_layout: &models::Layout,
    slang: &models::SlangDict,
) -> Vec<Clip> {
    let windows = score::score_windows(signals, project.duration, weights, clip_length, 20);
    let styled_words = captions::apply_slang_dict(raw_words, slang);

    windows
        .into_iter()
        .map(|w| {
            let clip_words: Vec<CaptionWord> = styled_words
                .iter()
                .filter(|cw| cw.end > w.start && cw.start < w.end)
                .cloned()
                .collect();
            let (title, hashtags) = titles::generate_title_and_tags(
                w.rank,
                &project.channel,
                w.start,
                w.end,
                chat_msgs,
                &clip_words,
            );
            let zoom = audio::spikes(&signals.audio, w.start, w.end);
            Clip {
                id: Uuid::new_v4().to_string(),
                rank: w.rank,
                start: w.start,
                end: w.end,
                score: w.score,
                signals: w.signals,
                title,
                hashtags,
                words: clip_words,
                layout: default_layout.clone(),
                zoom,
                segment: None,
                selected: w.rank <= 5,
            }
        })
        .collect()
}

fn load_chat_messages(cache_dir: &Path) -> Vec<(f64, String)> {
    let p = cache_dir.join("chat.json");
    if let Ok(s) = std::fs::read_to_string(p) {
        if let Ok(v) = serde_json::from_str::<Vec<(f64, String)>>(&s) {
            return v;
        }
    }
    Vec::new()
}

fn load_raw_words(cache_dir: &Path) -> Vec<CaptionWord> {
    let p = cache_dir.join("words.json");
    if let Ok(s) = std::fs::read_to_string(p) {
        if let Ok(v) = serde_json::from_str::<Vec<CaptionWord>>(&s) {
            return v;
        }
    }
    Vec::new()
}

#[tauri::command]
async fn create_project_youtube(
    app: AppHandle,
    db: State<'_, DbState>,
    url: String,
) -> Result<Project, String> {
    let project_id = Uuid::new_v4().to_string();
    let cache_dir = app
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join(&project_id);

    let (settings, default_layout) = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        let s = db::get_settings(&conn)?;
        let presets = db::list_presets(&conn)?;
        let layout = presets
            .into_iter()
            .next()
            .map(|p| p.layout)
            .unwrap_or_else(|| db::default_presets()[0].layout.clone());
        (s, layout)
    };

    let app_clone = app.clone();
    let pid_clone = project_id.clone();
    let url_clone = url.clone();
    let cdir_clone = cache_dir.clone();

    let probe_res = tauri::async_runtime::spawn_blocking(move || {
        probe::probe_youtube(&app_clone, &pid_clone, &url_clone, &cdir_clone)
    })
    .await
    .map_err(|e| e.to_string())??;

    probe::emit_progress(&app, &project_id, "scoring", "Scoring viral moments...");

    let has_heat = !probe_res.heat.is_empty();
    let has_captions = !probe_res.words.is_empty();
    let styled_for_sig = captions::apply_slang_dict(&probe_res.words, &settings.slang);
    let caption_sig = captions::caption_signal_series(&styled_for_sig, probe_res.duration);

    let signals = SignalsData {
        heat: probe_res.heat,
        chat: Vec::new(),
        chat_hype: Vec::new(),
        audio: Vec::new(),
        caption: caption_sig,
    };
    probe::save_signals(&cache_dir, &signals)?;
    std::fs::write(
        cache_dir.join("words.json"),
        serde_json::to_string(&probe_res.words).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    let mut project = Project {
        id: project_id.clone(),
        title: probe_res.title,
        channel: probe_res.channel,
        source_type: "youtube".to_string(),
        source: url.clone(),
        duration: probe_res.duration,
        width: None,
        height: None,
        video_id: Some(probe_res.video_id),
        thumbnail: probe_res.thumbnail,
        cache_dir: cache_dir.to_string_lossy().to_string(),
        has_heat,
        has_chat: false,
        has_audio: false,
        has_captions,
        clips: Vec::new(),
    };

    project.clips = build_clips_from_signals(
        &project,
        &signals,
        &probe_res.words,
        &[],
        &settings.weights,
        settings.clip_length,
        &default_layout,
        &settings.slang,
    );

    {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        db::save_project(&conn, &project)?;
    }

    // Background live chat fetch
    let app_bg = app.clone();
    let pid_bg = project_id.clone();
    let dur_bg = project.duration;
    let cdir_bg = cache_dir.clone();
    std::thread::spawn(move || {
        let _ = app_bg.emit("chat-status", serde_json::json!({ "projectId": pid_bg, "status": "fetching" }));
        match probe::fetch_live_chat_background(url, cdir_bg.clone(), dur_bg) {
            Ok((per_sec, hype_per_sec, msgs)) => {
                let mut sig = probe::load_signals(&cdir_bg);
                sig.chat = per_sec;
                sig.chat_hype = hype_per_sec;
                let _ = probe::save_signals(&cdir_bg, &sig);
                if let Ok(json) = serde_json::to_string(&msgs) {
                    let _ = std::fs::write(cdir_bg.join("chat.json"), json);
                }
                let _ = app_bg.emit("chat-status", serde_json::json!({ "projectId": pid_bg, "status": "ready" }));
                let _ = app_bg.emit("chat-ready", pid_bg);
            }
            Err(_) => {
                let _ = app_bg.emit("chat-status", serde_json::json!({ "projectId": pid_bg, "status": "none" }));
            }
        }
    });

    Ok(project)
}

#[tauri::command]
async fn create_project_local(
    app: AppHandle,
    db: State<'_, DbState>,
    path: String,
) -> Result<Project, String> {
    let project_id = Uuid::new_v4().to_string();
    let cache_dir = app
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join(&project_id);
    std::fs::create_dir_all(&cache_dir).map_err(|e| e.to_string())?;

    let (settings, default_layout) = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        let s = db::get_settings(&conn)?;
        let presets = db::list_presets(&conn)?;
        let layout = presets
            .into_iter()
            .next()
            .map(|p| p.layout)
            .unwrap_or_else(|| db::default_presets()[0].layout.clone());
        (s, layout)
    };

    let app_clone = app.clone();
    let pid_clone = project_id.clone();
    let path_clone = path.clone();

    let (info, audio_db) = tauri::async_runtime::spawn_blocking(move || {
        probe::emit_progress(&app_clone, &pid_clone, "info", "Reading video info...");
        let p = Path::new(&path_clone);
        let info = audio::probe_media_info(p)?;
        probe::emit_progress(&app_clone, &pid_clone, "audio", "Scanning audio waveform...");
        let db_series = audio::scan_audio_db(p, info.duration, |pct| {
            probe::emit_progress(
                &app_clone,
                &pid_clone,
                "audio",
                &format!("Scanning audio waveform... {pct:.0}%"),
            );
        })?;
        Ok::<(MediaInfo, Vec<f32>), String>((info, db_series))
    })
    .await
    .map_err(|e| e.to_string())??;

    let signals = SignalsData {
        heat: Vec::new(),
        chat: Vec::new(),
        chat_hype: Vec::new(),
        audio: audio_db,
        caption: Vec::new(),
    };
    probe::save_signals(&cache_dir, &signals)?;

    let title = Path::new(&path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Local Video")
        .to_string();

    let mut project = Project {
        id: project_id,
        title,
        channel: "Local".to_string(),
        source_type: "local".to_string(),
        source: path,
        duration: info.duration,
        width: Some(info.width),
        height: Some(info.height),
        video_id: None,
        thumbnail: None,
        cache_dir: cache_dir.to_string_lossy().to_string(),
        has_heat: false,
        has_chat: false,
        has_audio: !signals.audio.is_empty(),
        has_captions: false,
        clips: Vec::new(),
    };

    project.clips = build_clips_from_signals(
        &project,
        &signals,
        &[],
        &[],
        &settings.weights,
        settings.clip_length,
        &default_layout,
        &settings.slang,
    );

    {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        db::save_project(&conn, &project)?;
    }

    Ok(project)
}

#[tauri::command]
fn list_projects(db: State<'_, DbState>) -> Result<Vec<ProjectSummary>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    db::list_projects(&conn)
}

#[tauri::command]
fn get_project(db: State<'_, DbState>, id: String) -> Result<Project, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    db::get_project(&conn, &id)
}

#[tauri::command]
fn save_project(db: State<'_, DbState>, project: Project) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    db::save_project(&conn, &project)
}

#[tauri::command]
fn delete_project(db: State<'_, DbState>, id: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    if let Ok(p) = db::get_project(&conn, &id) {
        let _ = std::fs::remove_dir_all(p.cache_dir);
    }
    db::delete_project(&conn, &id)
}

#[tauri::command]
fn analyze(
    db: State<'_, DbState>,
    project_id: String,
    weights: Weights,
    clip_length: u32,
) -> Result<Project, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let mut project = db::get_project(&conn, &project_id)?;
    let settings = db::get_settings(&conn)?;
    let presets = db::list_presets(&conn)?;
    let default_layout = project
        .clips
        .first()
        .map(|c| c.layout.clone())
        .or_else(|| presets.into_iter().next().map(|p| p.layout))
        .unwrap_or_else(|| db::default_presets()[0].layout.clone());

    let cdir = Path::new(&project.cache_dir);
    let signals = probe::load_signals(cdir);
    let raw_words = load_raw_words(cdir);
    let chat_msgs = load_chat_messages(cdir);

    project.has_heat = !signals.heat.is_empty();
    project.has_chat = !signals.chat.is_empty();
    project.has_audio = !signals.audio.is_empty();
    project.has_captions = !raw_words.is_empty();

    project.clips = build_clips_from_signals(
        &project,
        &signals,
        &raw_words,
        &chat_msgs,
        &weights,
        clip_length,
        &default_layout,
        &settings.slang,
    );

    db::save_project(&conn, &project)?;
    Ok(project)
}

#[tauri::command]
async fn fetch_segment(
    app: AppHandle,
    db: State<'_, DbState>,
    project_id: String,
    clip_id: String,
) -> Result<Clip, String> {
    let (project, clip) = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        let p = db::get_project(&conn, &project_id)?;
        let c = p
            .clips
            .iter()
            .find(|c| c.id == clip_id)
            .cloned()
            .ok_or_else(|| "Clip not found".to_string())?;
        (p, c)
    };

    if project.source_type != "youtube" {
        return Ok(clip);
    }

    let cdir = PathBuf::from(&project.cache_dir);
    let url = project.source.clone();
    let pid = project.id.clone();
    let cid = clip.id.clone();
    let start = clip.start;
    let end = clip.end;

    let (seg, zoom) = tauri::async_runtime::spawn_blocking(move || {
        let seg = download::download_segment(&app, &pid, &cid, &url, &cdir, start, end)?;
        let audio_db = audio::scan_audio_db(Path::new(&seg.path), end - start + 10.0, |_| {})
            .unwrap_or_default();
        let rel_spikes = audio::spikes(&audio_db, start - seg.offset, end - seg.offset);
        let abs_zoom: Vec<[f64; 2]> = rel_spikes
            .into_iter()
            .map(|[a, b]| [a + seg.offset, b + seg.offset])
            .collect();
        Ok::<_, String>((seg, abs_zoom))
    })
    .await
    .map_err(|e| e.to_string())??;

    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let mut updated_proj = db::get_project(&conn, &project_id)?;
    let mut updated_clip = clip;
    if let Some(c) = updated_proj.clips.iter_mut().find(|c| c.id == clip_id) {
        c.segment = Some(seg);
        if c.zoom.is_empty() {
            c.zoom = zoom;
        }
        updated_clip = c.clone();
    }
    db::save_project(&conn, &updated_proj)?;
    Ok(updated_clip)
}

#[tauri::command]
fn import_srt(
    db: State<'_, DbState>,
    project_id: String,
    path: String,
) -> Result<Project, String> {
    let content = std::fs::read_to_string(&path).map_err(|e| format!("Failed to read SRT: {e}"))?;
    let raw_words = captions::parse_srt(&content)?;

    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let mut project = db::get_project(&conn, &project_id)?;
    let settings = db::get_settings(&conn)?;

    let cdir = Path::new(&project.cache_dir);
    std::fs::write(
        cdir.join("words.json"),
        serde_json::to_string(&raw_words).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    let styled = captions::apply_slang_dict(&raw_words, &settings.slang);
    project.has_captions = !styled.is_empty();
    for clip in &mut project.clips {
        clip.words = styled
            .iter()
            .filter(|w| w.end > clip.start && w.start < clip.end)
            .cloned()
            .collect();
    }
    db::save_project(&conn, &project)?;
    Ok(project)
}

#[tauri::command]
fn caption_lines(words: Vec<CaptionWord>) -> Vec<CaptionLine> {
    captions::group_caption_lines(&words)
}

#[tauri::command]
fn get_signals(db: State<'_, DbState>, project_id: String) -> Result<SignalsData, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let p = db::get_project(&conn, &project_id)?;
    Ok(probe::load_signals(Path::new(&p.cache_dir)))
}

#[tauri::command]
fn list_presets(db: State<'_, DbState>) -> Result<Vec<Preset>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    db::list_presets(&conn)
}

#[tauri::command]
fn save_preset(db: State<'_, DbState>, preset: Preset) -> Result<Vec<Preset>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    db::save_preset(&conn, &preset)?;
    db::list_presets(&conn)
}

#[tauri::command]
fn delete_preset(db: State<'_, DbState>, id: String) -> Result<Vec<Preset>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    db::delete_preset(&conn, &id)?;
    db::list_presets(&conn)
}

#[tauri::command]
fn get_settings(db: State<'_, DbState>) -> Result<Settings, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    db::get_settings(&conn)
}

#[tauri::command]
fn save_settings(db: State<'_, DbState>, settings: Settings) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    db::save_settings(&conn, &settings)
}

#[tauri::command]
fn get_encoder() -> String {
    encode::detect_encoder()
}

#[tauri::command]
fn export_clips(
    app: AppHandle,
    db: State<'_, DbState>,
    project_id: String,
    clip_ids: Vec<String>,
) -> Result<(), String> {
    let (project, settings) = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        (db::get_project(&conn, &project_id)?, db::get_settings(&conn)?)
    };
    export::spawn_batch_export(app, project, clip_ids, settings);
    Ok(())
}

#[tauri::command]
fn media_info(path: String) -> Result<MediaInfo, String> {
    audio::probe_media_info(Path::new(&path))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let db_path = data_dir.join("clipit.db");
            let video_dir = app
                .path()
                .video_dir()
                .unwrap_or_else(|_| data_dir.clone())
                .join("ClipIt");
            let conn = db::init_db(db_path, video_dir.to_string_lossy().to_string())
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            app.manage(DbState(std::sync::Mutex::new(conn)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            create_project_youtube,
            create_project_local,
            list_projects,
            get_project,
            save_project,
            delete_project,
            analyze,
            fetch_segment,
            import_srt,
            caption_lines,
            get_signals,
            list_presets,
            save_preset,
            delete_preset,
            get_settings,
            save_settings,
            get_encoder,
            export_clips,
            media_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
