use crate::models::{
    Layout, Preset, Project, ProjectSummary, Rect, Settings, SlangDict, SlangReplacement, Watermark,
    Weights,
};
use rusqlite::{params, Connection};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct DbState(pub Mutex<Connection>);

pub fn default_presets() -> Vec<Preset> {
    vec![
        Preset {
            id: "preset-split".to_string(),
            name: "Split · facecam top-right".to_string(),
            layout: Layout {
                mode: "split".to_string(),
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
        },
        Preset {
            id: "preset-floating".to_string(),
            name: "Floating facecam".to_string(),
            layout: Layout {
                mode: "floating".to_string(),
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
        },
        Preset {
            id: "preset-blur".to_string(),
            name: "Blur fill".to_string(),
            layout: Layout {
                mode: "blur".to_string(),
                face: Rect {
                    x: 0.72,
                    y: 0.03,
                    w: 0.26,
                    h: 0.30,
                },
                game: Rect {
                    x: 0.0,
                    y: 0.0,
                    w: 1.0,
                    h: 1.0,
                },
            },
        },
    ]
}

pub fn default_settings(output_dir: String) -> Settings {
    Settings {
        weights: Weights {
            heat: 0.5,
            chat: 0.3,
            audio: 0.2,
        },
        clip_length: 45,
        slang: SlangDict {
            replacements: vec![
                SlangReplacement {
                    from: "bocil ke matian".into(),
                    to: "bocil kematian".into(),
                },
                SlangReplacement {
                    from: "wkwk land".into(),
                    to: "wkwkland".into(),
                },
                SlangReplacement {
                    from: "an jay".into(),
                    to: "anjay".into(),
                },
                SlangReplacement {
                    from: "gimana sih".into(),
                    to: "gimana sih".into(),
                },
            ],
            hype: vec![
                "wkwk", "panik", "anjay", "kocak", "gg", "gila", "parah", "bocil", "mantap",
                "detsokripi", "detsit", "wow", "kematian", "dengki", "alomani", "skem", "noo",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            profanity: vec![
                "anjing", "bangsat", "kontol", "memek", "babi", "goblok", "tolol",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        },
        bleep: true,
        watermark: Watermark {
            enabled: false,
            text: "".into(),
            position: "top".into(),
        },
        output_dir,
    }
}

pub fn init_db(db_path: PathBuf, default_out: String) -> Result<Connection, String> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let conn = Connection::open(db_path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS projects (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            source_type TEXT NOT NULL,
            source TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            data TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS presets (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            data TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );",
    )
    .map_err(|e| e.to_string())?;

    let preset_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM presets", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if preset_count == 0 {
        for p in default_presets() {
            let json = serde_json::to_string(&p).map_err(|e| e.to_string())?;
            conn.execute(
                "INSERT INTO presets (id, name, data) VALUES (?1, ?2, ?3)",
                params![p.id, p.name, json],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    let settings_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM settings WHERE key = 'main'",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if settings_count == 0 {
        let s = default_settings(default_out);
        let json = serde_json::to_string(&s).map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('main', ?1)",
            params![json],
        )
        .map_err(|e| e.to_string())?;
    }

    Ok(conn)
}

pub fn get_settings(conn: &Connection) -> Result<Settings, String> {
    let val: String = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'main'",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    serde_json::from_str(&val).map_err(|e| e.to_string())
}

pub fn save_settings(conn: &Connection, settings: &Settings) -> Result<(), String> {
    let json = serde_json::to_string(settings).map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('main', ?1)",
        params![json],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_presets(conn: &Connection) -> Result<Vec<Preset>, String> {
    let mut stmt = conn
        .prepare("SELECT data FROM presets ORDER BY rowid ASC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            let s: String = r.get(0)?;
            Ok(s)
        })
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for row in rows {
        let s = row.map_err(|e| e.to_string())?;
        out.push(serde_json::from_str(&s).map_err(|e| e.to_string())?);
    }
    Ok(out)
}

pub fn save_preset(conn: &Connection, preset: &Preset) -> Result<(), String> {
    let json = serde_json::to_string(preset).map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR REPLACE INTO presets (id, name, data) VALUES (?1, ?2, ?3)",
        params![preset.id, preset.name, json],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_preset(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM presets WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn save_project(conn: &Connection, project: &Project) -> Result<(), String> {
    let json = serde_json::to_string(project).map_err(|e| e.to_string())?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    conn.execute(
        "INSERT INTO projects (id, title, source_type, source, created_at, data)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(id) DO UPDATE SET title=excluded.title, data=excluded.data",
        params![
            project.id,
            project.title,
            project.source_type,
            project.source,
            now,
            json
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn get_project(conn: &Connection, id: &str) -> Result<Project, String> {
    let data: String = conn
        .query_row("SELECT data FROM projects WHERE id = ?1", params![id], |r| {
            r.get(0)
        })
        .map_err(|e| format!("Project not found: {e}"))?;
    serde_json::from_str(&data).map_err(|e| e.to_string())
}

pub fn list_projects(conn: &Connection) -> Result<Vec<ProjectSummary>, String> {
    let mut stmt = conn
        .prepare("SELECT created_at, data FROM projects ORDER BY created_at DESC LIMIT 30")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            let created_at: i64 = r.get(0)?;
            let data: String = r.get(1)?;
            Ok((created_at, data))
        })
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for row in rows {
        let (created_at, data) = row.map_err(|e| e.to_string())?;
        if let Ok(p) = serde_json::from_str::<Project>(&data) {
            out.push(ProjectSummary {
                id: p.id,
                title: p.title,
                channel: p.channel,
                source_type: p.source_type,
                duration: p.duration,
                thumbnail: p.thumbnail,
                clip_count: p.clips.len(),
                created_at,
            });
        }
    }
    Ok(out)
}

pub fn delete_project(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM projects WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}
