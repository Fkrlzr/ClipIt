# ClipIt

Ultra-lightweight, zero-cost Windows desktop video clipper that turns long-form livestreams (YouTube VODs or local `.mp4`/`.mkv`/`.mov` files) into vertical 9:16 short-form clips with kinetic karaoke captions.

Built with **Tauri v2 (Rust)**, **React 19**, **TypeScript**, **Tailwind CSS v4**, **FFmpeg**, and **yt-dlp**—using a 100% deterministic heuristic engine with zero AI/LLM APIs or VRAM requirements.

## Features

- **Metadata-First YouTube Probing:** Fetches video info, YouTube "Most Replayed" heatmaps, `.json3` word-level captions, and background live chat replay without downloading the full VOD.
- **On-Demand Segment Downloading:** Downloads only the selected 30–90s clip segments (`--download-sections`) to save bandwidth and disk space.
- **Heuristic Moment Scoring:** Ranks top 20 non-overlapping clips (`1–100`) using YouTube heatmaps, live chat velocity + Indonesian hype regex, audio RMS decibel spikes, and caption excitement fallback.
- **9:16 Vertical Layouts & Streamer Presets:** Split-screen facecam/gameplay, floating rounded facecam, and blurred-background templates with a visual drag-and-resize crop editor and reusable SQLite presets.
- **Indonesian Slang & Karaoke Captions:** Converts `.json3` or imported `.srt` tracks into `.ass` karaoke subtitles (`Montserrat Black`), with customizable slang replacements, hype highlighting, and profanity masking + `1000 Hz` bleep audio mixing.
- **Hardware-Accelerated Batch Export:** Auto-detects `h264_nvenc`, `h264_qsv`, `h264_amf`, or falls back to `libx264`, outputting 1080×1920 `.mp4` files and a `titles.txt` file with generated titles and hashtags.

## Tech Stack

- **Backend / Shell:** Tauri v2, Rust, `rusqlite` (SQLite)
- **Frontend:** React 19, TypeScript, Tailwind CSS v4, Zustand, HTML5 Canvas 2D
- **Media & Fetching:** Bundled `ffmpeg` and `yt-dlp` binaries (Windows x64)

## Prerequisites

- Windows 10/11 (64-bit)
- Node.js 20+ & npm
- Rust toolchain (`cargo` / `rustc` MSVC)
- `ffmpeg-x86_64-pc-windows-msvc.exe` and `yt-dlp-x86_64-pc-windows-msvc.exe` placed in `src-tauri/binaries/`

## Development & Build

```powershell
# Install frontend dependencies
npm install

# Run in development mode
npm run tauri dev

# Run Rust unit tests
cd src-tauri && cargo test

# Build release executable and Windows installers (.exe / .msi)
npm run tauri build
```

## Keyboard Shortcuts

- `Space` — Play / Pause
- `J` / `L` — Seek backward / forward 5s
- `K` — Pause
- `I` / `O` — Set In / Out trim point
- `↑` / `↓` — Previous / Next clip
