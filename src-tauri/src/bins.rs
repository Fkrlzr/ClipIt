use std::path::PathBuf;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn resolve_bin(sidecar_name: &str, dev_fallback: &str) -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join(sidecar_name);
            if candidate.exists() {
                return candidate;
            }
        }
    }
    PathBuf::from(dev_fallback)
}

pub fn ffmpeg_path() -> PathBuf {
    resolve_bin(
        "ffmpeg.exe",
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/binaries/ffmpeg-x86_64-pc-windows-msvc.exe"
        ),
    )
}

pub fn ytdlp_path() -> PathBuf {
    resolve_bin(
        "yt-dlp.exe",
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/binaries/yt-dlp-x86_64-pc-windows-msvc.exe"
        ),
    )
}

/// Ensures yt-dlp can see `ffmpeg.exe` by standard name inside `cache_root/bin/`.
pub fn ytdlp_ffmpeg_dir(cache_root: &std::path::Path) -> Result<PathBuf, String> {
    let ff = ffmpeg_path();
    if ff.file_name().and_then(|s| s.to_str()) == Some("ffmpeg.exe") {
        if let Some(parent) = ff.parent() {
            return Ok(parent.to_path_buf());
        }
    }
    let bin_dir = cache_root.join("bin");
    std::fs::create_dir_all(&bin_dir).map_err(|e| e.to_string())?;
    let target = bin_dir.join("ffmpeg.exe");
    if !target.exists() {
        std::fs::copy(&ff, &target).map_err(|e| format!("Failed to stage ffmpeg.exe: {e}"))?;
    }
    Ok(bin_dir)
}

pub fn cmd(bin: &std::path::Path) -> Command {
    let mut c = Command::new(bin);
    #[cfg(windows)]
    {
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}
