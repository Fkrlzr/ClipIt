import { useCallback, useEffect, useRef, useState } from "react";
import { ArrowLeft, Settings as SettingsIcon } from "lucide-react";
import { useStore } from "@/store";
import { Badge, Button } from "@/components/ui/primitives";
import { ClipList } from "@/components/ClipList";
import { Preview } from "@/components/Preview";
import { Transport } from "@/components/Transport";
import { Inspector } from "@/components/Inspector";
import { HypeTimeline } from "@/components/HypeTimeline";
import { formatEncoderLabel, formatTime } from "@/utils/format";

export function Editor() {
  const {
    project,
    signals,
    selectedClipId,
    encoder,
    settings,
    segmentProgress,
    chatStatus,
    error,
    closeProject,
    selectClip,
    updateClip,
    setSettingsOpen,
    clearError,
  } = useStore();

  const videoRef = useRef<HTMLVideoElement | null>(null);
  const [playing, setPlaying] = useState(false);
  const [currentTime, setCurrentTime] = useState(0);

  const clip = project?.clips.find((c) => c.id === selectedClipId) ?? null;
  const offset =
    project?.sourceType === "youtube" && clip?.segment ? clip.segment.offset : 0;

  const seekAbs = useCallback(
    (absTime: number) => {
      const v = videoRef.current;
      if (!v) return;
      v.currentTime = Math.max(0, absTime - offset);
      setCurrentTime(absTime);
    },
    [offset]
  );

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
      if (!project || !clip) return;

      switch (e.code) {
        case "Space":
          e.preventDefault();
          setPlaying((p) => !p);
          break;
        case "KeyJ":
          e.preventDefault();
          seekAbs(Math.max(clip.start, currentTime - 5));
          break;
        case "KeyK":
          e.preventDefault();
          setPlaying(false);
          break;
        case "KeyL":
          e.preventDefault();
          seekAbs(Math.min(clip.end, currentTime + 5));
          break;
        case "KeyI":
          e.preventDefault();
          if (currentTime < clip.end - 2) {
            updateClip(clip.id, { start: currentTime });
          }
          break;
        case "KeyO":
          e.preventDefault();
          if (currentTime > clip.start + 2) {
            updateClip(clip.id, { end: currentTime });
          }
          break;
        case "ArrowUp": {
          e.preventDefault();
          const idx = project.clips.findIndex((c) => c.id === clip.id);
          if (idx > 0) selectClip(project.clips[idx - 1].id);
          break;
        }
        case "ArrowDown": {
          e.preventDefault();
          const idx = project.clips.findIndex((c) => c.id === clip.id);
          if (idx >= 0 && idx < project.clips.length - 1) {
            selectClip(project.clips[idx + 1].id);
          }
          break;
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [project, clip, currentTime, seekAbs, updateClip, selectClip]);

  if (!project) return null;

  return (
    <div className="flex h-full flex-col bg-paper text-ink">
      <header className="flex h-14 shrink-0 items-center justify-between border-b-3 border-ink bg-surface px-4 gap-3">
        <div className="flex min-w-0 items-center gap-3">
          <Button variant="ghost" size="sm" onClick={closeProject}>
            <ArrowLeft className="h-3.5 w-3.5" />
            Projects
          </Button>
          <div className="flex items-center gap-1.5 shrink-0">
            <span className="inline-block h-2.5 w-2.5 bg-accent" />
            <span className="display text-lg text-ink">ClipIt</span>
          </div>
          <span className="truncate text-sm font-semibold">{project.title}</span>
          <span className="shrink-0 font-mono text-xs text-ash tabular-nums">
            {project.channel} · {formatTime(project.duration)}
          </span>
        </div>

        <div className="flex shrink-0 items-center gap-2">
          <Badge tone={project.hasHeat ? "ok" : "off"}>Heatmap</Badge>
          <Badge
            tone={
              project.hasChat
                ? "ok"
                : chatStatus === "fetching"
                ? "accent"
                : "off"
            }
          >
            {project.hasChat
              ? "Chat"
              : chatStatus === "fetching"
              ? "Chat..."
              : "Chat"}
          </Badge>
          <Badge tone={project.hasAudio ? "ok" : "off"}>Audio</Badge>
          <Badge tone={project.hasCaptions ? "ok" : "off"}>Captions</Badge>
          <Badge tone="ink">{formatEncoderLabel(encoder)}</Badge>
          <Button
            variant="ghost"
            size="sm"
            onClick={() => setSettingsOpen(true)}
          >
            <SettingsIcon className="h-3.5 w-3.5" />
            Settings
          </Button>
        </div>
      </header>

      {error && (
        <div className="flex items-center justify-between border-b-3 border-stop bg-stop/10 px-4 py-1.5 font-mono text-xs text-stop">
          <span>{error}</span>
          <button
            type="button"
            onClick={clearError}
            className="font-bold uppercase underline cursor-pointer"
          >
            Dismiss
          </button>
        </div>
      )}

      <div className="flex min-h-0 flex-1">
        <ClipList />

        <div className="flex min-w-0 flex-1 flex-col">
          {clip ? (
            <>
              <Preview
                project={project}
                clip={clip}
                videoRef={videoRef}
                playing={playing}
                segmentPct={segmentProgress[clip.id]}
                watermark={settings?.watermark}
                onTimeUpdate={setCurrentTime}
              />
              <Transport
                clip={clip}
                currentTime={currentTime}
                playing={playing}
                onTogglePlay={() => setPlaying((p) => !p)}
                onSeek={seekAbs}
                onSetIn={() => {
                  if (currentTime < clip.end - 2) {
                    updateClip(clip.id, { start: currentTime });
                  }
                }}
                onSetOut={() => {
                  if (currentTime > clip.start + 2) {
                    updateClip(clip.id, { end: currentTime });
                  }
                }}
              />
            </>
          ) : (
            <div className="flex flex-1 items-center justify-center bg-ink grid-bg-dark font-mono text-xs text-paper/70">
              Select a clip from the left list to preview.
            </div>
          )}
        </div>

        {clip && <Inspector clip={clip} videoRef={videoRef} />}
      </div>

      <HypeTimeline
        duration={project.duration}
        signals={signals}
        clips={project.clips}
        selectedClipId={selectedClipId}
        currentTime={currentTime}
        onSelectClip={selectClip}
        onTrimClip={(id, start, end) => updateClip(id, { start, end })}
      />
    </div>
  );
}
