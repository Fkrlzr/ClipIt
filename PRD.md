# Product Requirements Document (PRD): ClipIt

**Document Version:** 2.0 (Lightweight Heuristic Architecture)  
**Status:** Ready for Engineering  
**Target Platform:** Windows Desktop (Windows 10/11, 64-bit)  
**Target Market:** Indonesian Content Creators, Streamers & Clipping Communities  

---

## 1. Executive Summary

### 1.1 Product Overview
**ClipIt** is an ultra-lightweight, zero-cost Windows desktop video editing application designed to automate the extraction, reframing, and subtitling of viral short-form vertical clips (TikTok, YouTube Shorts, Instagram Reels) from long-form livestreams (VODs). Built specifically for the Indonesian "Clipper Economy" (e.g., Windah Basudara bounties, TernakKlip, Konten.com), ClipIt uses a **100% Non-AI Deterministic Heuristic & Signal Processing Engine**—eliminating heavy neural networks, VRAM bottlenecks, and recurring API fees so anyone with a standard Windows laptop can clip at lightning speed.

### 1.2 Problem Statement
1. **Hardware & Cost Barriers for Clippers:** Most aspiring Indonesian clippers operate on mid-to-low-tier Windows laptops without high-VRAM GPUs and cannot afford recurring monthly SaaS fees or LLM API tokens.
2. **Speed-to-Market Bottleneck:** Downloading a 10GB, 5-hour VOD and scrubbing through it manually takes hours, causing clippers to miss the golden upload window right after a livestream ends.
3. **Platform Originality & Anti-Spam Filters:** Raw 16:9 screen recordings get suppressed by short-form algorithms. Clips require vertical 9:16 split-screen layouts, kinetic karaoke captions, and audio/visual punch to pass monetization and campaign quality standards.

### 1.3 Value Proposition
* **Featherweight Footprint:** Installer size **< 75 MB**, idle RAM usage **< 150 MB**, and **0 MB VRAM** required for analysis.
* **Instant Analysis (< 10 Seconds):** Analyzes a 5-hour YouTube VOD in seconds by parsing YouTube Heatmap data, Live Chat velocity, and audio waveforms before downloading only the exact clip segments needed.
* **100% Free & Offline-Capable Editing:** Zero API keys or cloud subscriptions required.

---

## 2. Target Audience & User Personas

### Persona 1: The Everyday Bounty Clipper ("Rizky", 20, University Student)
* **Behavior:** Joins creator clipping campaigns and RPM clipper platforms on a budget. Edits on a standard college laptop (Intel Core i3/i5, 8GB RAM, integrated graphics).
* **Goals:** Wants a free, fast tool that instantly finds the funniest moments from a 4-hour stream, formats them into vertical gameplay + facecam layouts with Indonesian captions, and exports them quickly.

### Persona 2: The High-Volume Clip Farmer ("Dimas", 24, Multi-Channel Clipper)
* **Behavior:** Runs 3–5 niche TikTok/Shorts accounts simultaneously, churning out 15–20 clips per day from top Indonesian streamers.
* **Goals:** Needs reusable channel crop presets (e.g., *"Windah Layout"*, *"MiawAug Layout"*), automated slang correction/censoring, and fast hardware-accelerated batch rendering.

---

## 3. Core Functional Requirements (100% Non-AI Architecture)

### 3.1 Smart Ingestion & Partial Segment Downloading
* **FR-1.1 Metadata-First URL Probing:** When a user pastes a YouTube VOD/Livestream URL, `yt-dlp` fetches only the lightweight metadata JSON, heatmap markers, live chat replay log, and `.json3` subtitle tracks (< 5 MB total) without downloading the video file.
* **FR-1.2 On-Demand Segment Downloading:** Once highlight timestamps are identified (or selected by the user), `yt-dlp` + `FFmpeg` (`--download-sections`) downloads **only those specific 30–90 second video segments** in 1080p—saving up to 90% bandwidth and SSD space.
* **FR-1.3 Local Video File Support:** Supports importing local `.mp4`, `.mkv`, and `.mov` files with fast audio waveform scanning.

### 3.2 Heuristic Highlight Detection Engine
Instead of heavy LLMs, ClipIt scores and ranks viral moments using three deterministic data signals combined into a **Hype Score (1–100)**:
* **FR-2.1 YouTube "Most Replayed" Heatmap Parser:** Extracts `heatMarkers` (`intensityScoreNormalized`) from YouTube metadata to pinpoint exact timestamps most replayed by viewers.
* **FR-2.2 Live Chat Replay Velocity & Keyword Regex:** Parses YouTube Live Chat replay JSON to calculate *Messages Per Second (MPS)*. Detects sudden spikes (e.g., >3x baseline MPS) weighted by Indonesian hype/laughter regex patterns (`WKWK+`, `PANIK`, `ANJAY`, `KOCAK`, `BOCIL`, `GG`, `\?\?\?`).
* **FR-2.3 Audio DSP Energy & Decibel Spike Scanner:** Uses FFmpeg's `astats` / `volumedetect` filters to identify sudden RMS decibel surges (screams, jumpscares, explosive laughter) and maps them onto the timeline.
* **FR-2.4 Configurable Signal Weights:** Users can adjust sliders (e.g., *50% Heatmap + 30% Chat Spike + 20% Audio Scream*) and set target clip duration (e.g., `30s`, `45s`, `60s`).

### 3.3 Automated Vertical Layouting (9:16) & Channel Presets
* **FR-3.1 Coordinate-Based Crop Templates:**
  * *Split-Screen Gaming:* Top 35% cropped to the streamer's facecam; bottom 65% centered on gameplay.
  * *Floating Facecam:* Full 9:16 gameplay background with a rounded-border facecam overlay in the upper corner.
  * *Full-Screen / Blurred Background:* 16:9 centered clip with a Gaussian-blurred vertical fill background.
* **FR-3.2 Reusable Streamer Presets:** Because streamers rarely move their facecam mid-stream, users position the facecam and gameplay crop boxes once and save them as named presets (e.g., *"Windah Basudara 1080p"*) for one-click application on future VODs.
* **FR-3.3 Audio-Triggered Punch-In Zoom:** Automatically applies a subtle smooth zoom (100% -> 112%) on the facecam layer during detected decibel spikes.

### 3.4 Heuristic Auto-Captions & Indonesian Slang Engine
* **FR-4.1 Word-Level `.json3` Caption Parser:** Parses YouTube's native auto-generated Indonesian/English `.json3` subtitle tracks—which already include exact word-by-word millisecond timestamps—and converts them into styled `.ass` (Advanced SubStation Alpha) kinetic karaoke captions.
* **FR-4.2 Local Indonesian Slang & Profanity Dictionary:** Runs a fast regex text-replacement pass using a customizable JSON dictionary to:
  * Fix common YouTube transcription errors for Indonesian gaming slang (e.g., `"bocil ke matian"` $\rightarrow$ `"bocil kematian"`).
  * Highlight emphasis/hype words in vibrant colors (yellow/green/red).
  * Auto-censor profanity (`*` masking in text + optional `bleep` SFX overlay) for campaign brand safety.
* **FR-4.3 External `.srt` Import & Windows Native Speech Fallback:** Allows importing external `.srt` files or triggering Windows' built-in `Windows.Media.SpeechRecognition` API for local `.mp4` files lacking YouTube metadata.

### 3.5 Lightweight Timeline Editor & Batch Export
* **FR-5.1 Real-Time HTML5 Canvas Preview:** Instant 60fps preview player allowing users to drag `In/Out` trim handles, edit caption text inline, adjust crop boxes, and toggle watermark overlays.
* **FR-5.2 Rule-Based Viral Title & Hashtag Generator:** Generates ready-to-paste TikTok/Shorts titles by combining high-frequency chat phrases from the clip with proven viral templates (e.g., `DETIK-DETIK {TOP_CHAT_KEYWORD}!! 😱 | {STREAMER_NAME}`).
* **FR-5.3 Multi-GPU Hardware Batch Export:** Renders queued clips using `FFmpeg` with automatic hardware encoder detection:
  1. `h264_nvenc` (NVIDIA GPUs)
  2. `h264_qsv` (Intel QuickSync iGPUs)
  3. `h264_amf` (AMD Radeon GPUs)
  4. `libx264 -preset veryfast` (Universal CPU fallback)

---

## 4. Technical Architecture & Stack (Zero-Python / Native)

By eliminating AI/LLM dependencies, ClipIt requires **no Python runtime, no PyTorch, and no CUDA libraries**, resulting in a compact, rock-solid native Windows binary.

| Layer | Technology | Rationale |
| :--- | :--- | :--- |
| **Desktop Shell & Backend** | **Tauri v2 (Rust)** | Ultra-low memory footprint (~60MB RAM), native multithreading for fast JSON/chat parsing, and direct child-process management for `FFmpeg` and `yt-dlp`. |
| **Frontend UI** | **React 19 + TypeScript + Tailwind CSS + shadcn/ui** | Clean, dark-mode NLE-inspired interface with Zustand state management and keyboard shortcuts (`Space`, `J/K/L`, `I/O`). |
| **Video Preview Engine** | **HTML5 Video + Canvas 2D Overlay** | Renders real-time crop previews, dynamic zoom keyframes, and animated karaoke captions at 60fps without intermediate disk writes. |
| **Media & DSP Engine** | **FFmpeg (Static Windows Build)** | Handles segment trimming, audio decibel analysis (`astats`), `.ass` subtitle burn-in, and hardware-accelerated video encoding. |
| **Metadata & VOD Fetcher** | **yt-dlp (Bundled Binary)** | Extracts YouTube heatmaps, live chat replay JSON, word-level `.json3` captions, and partial video streams. |
| **Local Storage** | **SQLite (via Rust `rusqlite`)** | Embedded zero-config database storing projects, streamer crop presets, slang dictionaries, and clip timestamps. |

---

## 5. User Flow (End-to-End)

1. **Paste Link:** User opens ClipIt, clicks **"New Project"**, and pastes a YouTube VOD link (e.g., a 4-hour Windah Basudara stream).
2. **Instant Heuristic Scan (3–8 Seconds):** ClipIt fetches the video's heatmap, live chat log, and `.json3` captions in Rust, scoring and ranking the top 20 viral moments.
3. **Select Layout & Preview:** User selects the *"Windah Split-Screen"* crop preset. Clicking any ranked clip on the list immediately streams/fetches that 45-second segment into the 9:16 preview player with synced karaoke captions.
4. **Quick Polish:** User tweaks the `In/Out` trim by 2 seconds, fixes one slang word inline, and enables their campaign watermark.
5. **Batch Export:** User selects 10 clips and clicks **Export All**. FFmpeg (via NVENC or Intel QuickSync) renders all 10 vertical 1080p 60fps `.mp4` files in under 30 seconds, complete with generated TikTok/Shorts titles.

---

## 6. Non-Functional Requirements

* **System Requirements (Minimum):** Windows 10/11 (64-bit), Intel Core i3 (8th Gen+) or AMD Ryzen 3, **8GB RAM**, integrated graphics (Intel UHD/Iris Xe or Radeon), 2GB free storage.
* **Performance:**
  * Heuristic analysis of a 5-hour YouTube VOD must complete in **< 10 seconds**.
  * Exporting a 60-second 1080p 60fps vertical clip must complete in **< 6 seconds** on GTX 1650 / RTX 3060 (`nvenc`) or **< 12 seconds** on Intel Core i5/i7 iGPU (`qsv`).
* **Installer Footprint:** Total packaged `.msi` / `.exe` installer size must remain **under 80 MB** (including bundled `FFmpeg` and `yt-dlp`).
* **Reliability:** Automatic fallback to CPU rendering (`libx264`) if GPU drivers are outdated or unavailable.

---

## 7. Phased Roadmap

### Phase 1: Core Heuristic MVP (Weeks 1–4)
* Tauri v2 + React desktop shell with bundled `yt-dlp` and `FFmpeg`.
* YouTube URL metadata probing + partial segment downloader (`--download-sections`).
* Heuristic Highlight Engine (YouTube Heatmap + Live Chat MPS + Audio dB peak combiner).
* `.json3` word-level parser converted to animated `.ass` karaoke subtitles.
* Split-screen & Full-screen 9:16 templates + hardware-accelerated batch export.

### Phase 2: Clipper Workflow & Localization Polish (Weeks 5–7)
* Reusable Streamer Crop Preset manager & visual drag-and-drop crop editor.
* Indonesian Slang & Profanity Regex Dictionary editor + `bleep` SFX insertion.
* Audio-spike triggered punch-in zoom keyframes & campaign watermark overlay manager.
* Local `.mp4` file import with audio peak detection and `.srt` caption support.

### Phase 3: Optional Modular AI Add-Ons (Week 8+)
* *Optional Downloadable Plugin:* Local `Faster-Whisper` (`INT8`) module for users who want offline transcription of raw local recordings without YouTube captions.
* *Optional BYOK (Bring Your Own Key):* Connect Gemini Flash / OpenAI API keys for narrative context scoring on non-gaming/podcast VODs.

---

## 8. Success Metrics (KPIs)
* **Time-to-First-Clip:** Average time from pasting a 4-hour VOD link to exporting the first edited clip is **< 2 minutes**.
* **Hardware Accessibility:** **100% functional** on non-GPU Windows laptops with 8GB RAM without crashes or thermal throttling.
* **Installer Size:** **< 80 MB** total download size.
* **User Retention:** **> 70%** of beta testers successfully export at least 5 campaign-ready clips in their first session.