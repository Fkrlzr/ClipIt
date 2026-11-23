import { useEffect, useMemo, useRef } from "react";
import { api } from "@/api";
import type { CaptionLine, Clip, Project, Rect, Watermark } from "@/types";

function drawCover(
  ctx: CanvasRenderingContext2D,
  video: HTMLVideoElement,
  srcRect: Rect,
  dx: number,
  dy: number,
  dw: number,
  dh: number,
  zoom = 1
) {
  const vw = video.videoWidth;
  const vh = video.videoHeight;
  if (!vw || !vh) return;

  const sx = srcRect.x * vw;
  const sy = srcRect.y * vh;
  const sw = Math.max(2, srcRect.w * vw);
  const sh = Math.max(2, srcRect.h * vh);

  const srcAsp = sw / sh;
  const dstAsp = dw / dh;

  let cw = sw;
  let ch = sh;
  let cx = sx;
  let cy = sy;

  if (srcAsp > dstAsp) {
    cw = sh * dstAsp;
    cx = sx + (sw - cw) / 2;
  } else {
    ch = sw / dstAsp;
    cy = sy + (sh - ch) / 2;
  }

  if (zoom > 1.001) {
    const zw = cw / zoom;
    const zh = ch / zoom;
    cx += (cw - zw) / 2;
    cy += (ch - zh) / 2;
    cw = zw;
    ch = zh;
  }

  ctx.drawImage(video, cx, cy, cw, ch, dx, dy, dw, dh);
}

function computeZoom(zoomIntervals: [number, number][], absTime: number): number {
  let sum = 0;
  for (const [a, b] of zoomIntervals) {
    const attack = Math.min(1, Math.max(0, (absTime - a) / 0.15));
    const release = Math.min(1, Math.max(0, (b + 0.4 - absTime) / 0.4));
    sum += attack * release;
  }
  return 1 + 0.12 * Math.min(1, sum);
}

function groupLinesClient(words: Clip["words"]): CaptionLine[] {
  const lines: CaptionLine[] = [];
  let cur: Clip["words"] = [];
  for (const w of words) {
    const shouldBreak =
      cur.length > 0 &&
      (cur.length >= 3 ||
        w.end - cur[0].start > 1.6 ||
        w.start - cur[cur.length - 1].end > 0.6);
    if (shouldBreak) {
      lines.push({
        start: cur[0].start,
        end: cur[cur.length - 1].end,
        words: cur,
      });
      cur = [];
    }
    cur.push(w);
  }
  if (cur.length > 0) {
    lines.push({
      start: cur[0].start,
      end: cur[cur.length - 1].end,
      words: cur,
    });
  }
  return lines;
}

export function Preview({
  project,
  clip,
  videoRef,
  playing,
  segmentPct,
  watermark,
  onTimeUpdate,
}: {
  project: Project;
  clip: Clip;
  videoRef: React.RefObject<HTMLVideoElement | null>;
  playing: boolean;
  segmentPct?: number;
  watermark?: Watermark;
  onTimeUpdate: (absTime: number) => void;
}) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  const srcPath =
    project.sourceType === "local"
      ? project.source
      : clip.segment?.path ?? null;

  const offset =
    project.sourceType === "youtube" && clip.segment ? clip.segment.offset : 0;

  const lines = useMemo(() => groupLinesClient(clip.words), [clip.words]);

  // Keep video seeked within clip bounds on clip change
  useEffect(() => {
    const v = videoRef.current;
    if (!v || !srcPath) return;
    const target = Math.max(0, clip.start - offset);
    if (Math.abs(v.currentTime - target) > 0.2) {
      v.currentTime = target;
    }
    onTimeUpdate(clip.start);
  }, [clip.id, srcPath, offset]);

  useEffect(() => {
    const v = videoRef.current;
    if (!v) return;
    if (playing) {
      v.play().catch(() => {});
    } else {
      v.pause();
    }
  }, [playing, srcPath]);

  const lastTimeRef = useRef(-1);

  useEffect(() => {
    let raf = 0;
    const drawFrame = () => {
      const canvas = canvasRef.current;
      const video = videoRef.current;
      if (canvas && video && video.readyState >= 2) {
        const ctx = canvas.getContext("2d");
        if (ctx) {
          const absTime = video.currentTime + offset;
          if (absTime >= clip.end) {
            video.currentTime = Math.max(0, clip.start - offset);
          } else if (absTime < clip.start - 0.1) {
            video.currentTime = Math.max(0, clip.start - offset);
          }
          if (Math.abs(absTime - lastTimeRef.current) > 0.04) {
            lastTimeRef.current = absTime;
            onTimeUpdate(absTime);
          }

          ctx.fillStyle = "#000000";
          ctx.fillRect(0, 0, 1080, 1920);

          const zoom = computeZoom(clip.zoom, absTime);
          const { mode, face, game } = clip.layout;

          if (mode === "split") {
            drawCover(ctx, video, face, 0, 0, 1080, 672, zoom);
            drawCover(ctx, video, game, 0, 672, 1080, 1248, 1);
          } else if (mode === "floating") {
            drawCover(ctx, video, game, 0, 0, 1080, 1920, 1);
            ctx.save();
            ctx.beginPath();
            ctx.roundRect(600, 140, 420, 420, 36);
            ctx.clip();
            drawCover(ctx, video, face, 600, 140, 420, 420, zoom);
            ctx.restore();
          } else {
            ctx.save();
            ctx.filter = "blur(24px)";
            drawCover(
              ctx,
              video,
              { x: 0, y: 0, w: 1, h: 1 },
              -40,
              -40,
              1160,
              2000,
              1
            );
            ctx.restore();
            const vw = video.videoWidth || 1920;
            const vh = video.videoHeight || 1080;
            const gw = game.w * vw;
            const gh = game.h * vh;
            const drawH = (1080 * gh) / Math.max(1, gw);
            const drawY = (1920 - drawH) / 2;
            ctx.drawImage(
              video,
              game.x * vw,
              game.y * vh,
              gw,
              gh,
              0,
              drawY,
              1080,
              drawH
            );
          }

          // Karaoke captions
          const activeLine = lines.find(
            (l) => absTime >= l.start && absTime <= l.end + 0.15
          );
          if (activeLine) {
            ctx.font = '900 84px "Montserrat Black", "Arial Black", sans-serif';
            ctx.textAlign = "center";
            ctx.textBaseline = "middle";
            const y = mode === "split" ? 1920 - 540 : 1920 - 440;
            const wordsText = activeLine.words.map((w) => w.text.toUpperCase());
            const spaceW = ctx.measureText(" ").width;
            const widths = wordsText.map((t) => ctx.measureText(t).width);
            const totalW =
              widths.reduce((a, b) => a + b, 0) +
              spaceW * Math.max(0, widths.length - 1);
            let curX = 540 - totalW / 2;

            activeLine.words.forEach((w, idx) => {
              const txt = wordsText[idx];
              const ww = widths[idx];
              const cx = curX + ww / 2;

              ctx.lineWidth = 14;
              ctx.strokeStyle = "#000000";
              ctx.lineJoin = "round";
              ctx.strokeText(txt, cx, y);

              let fill = "#FFFFFF";
              if (w.kind === "censored") {
                fill = "#FF6B5B";
              } else if (w.kind === "hype" || absTime >= w.start) {
                fill = "#FFE14D";
              }
              ctx.fillStyle = fill;
              ctx.fillText(txt, cx, y);

              curX += ww + spaceW;
            });
          }

          // Watermark
          if (watermark?.enabled && watermark.text.trim()) {
            ctx.font = '900 40px "Montserrat Black", "Arial Black", sans-serif';
            ctx.textAlign = "center";
            ctx.fillStyle = "rgba(255,255,255,0.55)";
            ctx.strokeStyle = "rgba(0,0,0,0.55)";
            ctx.lineWidth = 6;
            const wy = watermark.position === "bottom" ? 1850 : 72;
            ctx.strokeText(watermark.text.trim(), 540, wy);
            ctx.fillText(watermark.text.trim(), 540, wy);
          }
        }
      }
    };

    drawFrame();
    const v = videoRef.current;
    v?.addEventListener("seeked", drawFrame);
    v?.addEventListener("loadeddata", drawFrame);

    if (playing) {
      const loop = () => {
        drawFrame();
        raf = requestAnimationFrame(loop);
      };
      raf = requestAnimationFrame(loop);
    }

    return () => {
      cancelAnimationFrame(raf);
      v?.removeEventListener("seeked", drawFrame);
      v?.removeEventListener("loadeddata", drawFrame);
    };
  }, [clip, offset, lines, watermark, playing]);

  return (
    <div className="relative flex flex-1 items-center justify-center overflow-hidden bg-ink grid-bg-dark p-4">
      {srcPath && (
        <video
          ref={videoRef}
          src={api.assetUrl(srcPath)}
          className="hidden"
          playsInline
          preload="auto"
        />
      )}

      <div className="relative flex h-full max-h-full aspect-[9/16] items-center justify-center overflow-hidden rounded-none border-2 border-paper/30 bg-black">
        {srcPath ? (
          <canvas
            ref={canvasRef}
            width={1080}
            height={1920}
            className="h-full w-full object-contain"
          />
        ) : (
          <div className="flex flex-col items-center justify-center gap-3 p-6 text-center">
            {project.thumbnail && (
              <img
                src={project.thumbnail}
                alt={project.title}
                className="w-48 rounded-none border-2 border-paper/30 opacity-60"
              />
            )}
            <p className="label text-paper tabular-nums">
              {segmentPct !== undefined
                ? `Fetching clip... ${Math.round(segmentPct)}%`
                : "Preparing clip segment..."}
            </p>
          </div>
        )}
      </div>
    </div>
  );
}
