import { useEffect, useRef, useState } from "react";
import type { Clip, SignalsData } from "@/types";
import { formatTime } from "@/utils/format";

export function HypeTimeline({
  duration,
  signals,
  clips,
  selectedClipId,
  currentTime,
  onSelectClip,
  onTrimClip,
}: {
  duration: number;
  signals: SignalsData | null;
  clips: Clip[];
  selectedClipId: string | null;
  currentTime: number;
  onSelectClip: (id: string) => void;
  onTrimClip: (id: string, start: number, end: number) => void;
}) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const [drag, setDrag] = useState<{
    clipId: string;
    edge: "start" | "end";
  } | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    canvas.width = Math.max(1, Math.floor(rect.width * dpr));
    canvas.height = Math.max(1, Math.floor(rect.height * dpr));
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    ctx.scale(dpr, dpr);

    const w = rect.width;
    const h = rect.height;
    ctx.clearRect(0, 0, w, h);

    const drawSeries = (series: number[] | undefined, color: string, maxVal: number) => {
      if (!series || series.length === 0) return;
      ctx.beginPath();
      ctx.moveTo(0, h);
      const step = Math.max(1, Math.floor(series.length / Math.max(1, Math.floor(w))));
      for (let i = 0; i < series.length; i += step) {
        const x = (i / series.length) * w;
        const norm = Math.min(1, Math.max(0, series[i] / maxVal));
        const y = h - norm * (h - 28);
        ctx.lineTo(x, y);
      }
      ctx.lineTo(w, h);
      ctx.closePath();
      ctx.fillStyle = color;
      ctx.fill();
    };

    if (signals) {
      drawSeries(signals.heat, "rgba(234, 88, 12, 0.35)", 1);
      const chatMax = Math.max(1, ...signals.chat.slice(0, 5000));
      drawSeries(signals.chat, "rgba(75, 120, 221, 0.35)", chatMax);
      if (signals.audio.length > 0) {
        const normAudio = signals.audio.map((db) => Math.max(0, (db + 50) / 50));
        drawSeries(normAudio, "rgba(31, 157, 85, 0.30)", 1);
      }
    }

    if (duration > 0) {
      const px = (currentTime / duration) * w;
      ctx.strokeStyle = "#16161D";
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(px, 0);
      ctx.lineTo(px, h);
      ctx.stroke();
    }
  }, [signals, duration, currentTime]);

  useEffect(() => {
    if (!drag || duration <= 0) return;
    const onMove = (e: MouseEvent) => {
      const el = canvasRef.current;
      if (!el) return;
      const rect = el.getBoundingClientRect();
      const t = Math.min(
        duration,
        Math.max(0, ((e.clientX - rect.left) / rect.width) * duration)
      );
      const clip = clips.find((c) => c.id === drag.clipId);
      if (!clip) return;
      if (drag.edge === "start") {
        onTrimClip(clip.id, Math.min(t, clip.end - 5), clip.end);
      } else {
        onTrimClip(clip.id, clip.start, Math.max(t, clip.start + 5));
      }
    };
    const onUp = () => setDrag(null);
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
    return () => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
    };
  }, [drag, duration, clips, onTrimClip]);

  return (
    <div className="relative h-[148px] shrink-0 border-t-3 border-ink bg-surface grid-bg select-none">
      <div className="flex items-center justify-between border-b border-hair px-3 py-1.5">
        <div className="flex items-center gap-4">
          <span className="label text-ink">Hype timeline</span>
          <span className="label inline-flex items-center gap-1.5 text-ash">
            <span className="inline-block h-2.5 w-2.5 bg-heat" />
            Heatmap
          </span>
          <span className="label inline-flex items-center gap-1.5 text-ash">
            <span className="inline-block h-2.5 w-2.5 bg-chat" />
            Live chat
          </span>
          <span className="label inline-flex items-center gap-1.5 text-ash">
            <span className="inline-block h-2.5 w-2.5 bg-audio" />
            Audio
          </span>
        </div>
        <span className="font-mono text-xs font-bold tabular-nums text-ink">
          {formatTime(duration)}
        </span>
      </div>

      <div className="relative h-[112px] w-full">
        <canvas ref={canvasRef} className="h-full w-full block" />
        {duration > 0 &&
          clips.map((clip) => {
            const left = (clip.start / duration) * 100;
            const width = Math.max(0.6, ((clip.end - clip.start) / duration) * 100);
            const active = clip.id === selectedClipId;
            return (
              <div
                key={clip.id}
                onClick={() => onSelectClip(clip.id)}
                style={{ left: `${left}%`, width: `${width}%` }}
                className={`absolute top-2 bottom-2 cursor-pointer rounded-none border-2 transition-colors ${
                  active
                    ? "border-ink bg-accent/25 z-10"
                    : "border-ink/60 bg-accent/10 hover:border-ink"
                }`}
              >
                <span className="absolute -top-0.5 left-0.5 bg-paper px-0.5 font-mono text-[10px] font-bold text-ink tabular-nums">
                  #{clip.rank}
                </span>
                {active && (
                  <>
                    <div
                      onMouseDown={(e) => {
                        e.stopPropagation();
                        setDrag({ clipId: clip.id, edge: "start" });
                      }}
                      className="absolute inset-y-0 left-0 w-1.5 cursor-ew-resize bg-ink"
                    />
                    <div
                      onMouseDown={(e) => {
                        e.stopPropagation();
                        setDrag({ clipId: clip.id, edge: "end" });
                      }}
                      className="absolute inset-y-0 right-0 w-1.5 cursor-ew-resize bg-ink"
                    />
                  </>
                )}
              </div>
            );
          })}
      </div>
    </div>
  );
}
