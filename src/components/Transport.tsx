import { Pause, Play, RotateCcw, RotateCw } from "lucide-react";
import { Button } from "./ui/primitives";
import { formatTime } from "@/utils/format";
import type { Clip } from "@/types";

export function Transport({
  clip,
  currentTime,
  playing,
  onTogglePlay,
  onSeek,
  onSetIn,
  onSetOut,
}: {
  clip: Clip;
  currentTime: number;
  playing: boolean;
  onTogglePlay: () => void;
  onSeek: (absTime: number) => void;
  onSetIn: () => void;
  onSetOut: () => void;
}) {
  const rel = Math.max(0, currentTime - clip.start);
  const dur = Math.max(0.1, clip.end - clip.start);

  return (
    <div className="flex items-center gap-3 border-t-3 border-ink bg-surface px-4 py-2">
      <div className="flex items-center gap-1">
        <Button
          variant="ghost"
          size="sm"
          onClick={() => onSeek(Math.max(clip.start, currentTime - 5))}
          title="Back 5s (J)"
        >
          <RotateCcw className="h-3.5 w-3.5" />
        </Button>
        <Button
          variant="primary"
          size="sm"
          onClick={onTogglePlay}
          title="Play / Pause (Space)"
        >
          {playing ? (
            <Pause className="h-3.5 w-3.5" />
          ) : (
            <Play className="h-3.5 w-3.5" />
          )}
        </Button>
        <Button
          variant="ghost"
          size="sm"
          onClick={() => onSeek(Math.min(clip.end, currentTime + 5))}
          title="Forward 5s (L)"
        >
          <RotateCw className="h-3.5 w-3.5" />
        </Button>
      </div>

      <input
        type="range"
        min={clip.start}
        max={clip.end}
        step={0.05}
        value={Math.min(Math.max(currentTime, clip.start), clip.end)}
        onChange={(e) => onSeek(Number(e.target.value))}
        className="flex-1 accent-[#4B78DD] cursor-pointer"
      />

      <span className="font-mono text-xs font-bold tabular-nums text-ink">
        {formatTime(rel)} / {formatTime(dur)}
      </span>

      <div className="flex items-center gap-1">
        <Button
          variant="secondary"
          size="sm"
          onClick={onSetIn}
          title="Set In point (I)"
        >
          In
        </Button>
        <Button
          variant="secondary"
          size="sm"
          onClick={onSetOut}
          title="Set Out point (O)"
        >
          Out
        </Button>
      </div>
    </div>
  );
}
