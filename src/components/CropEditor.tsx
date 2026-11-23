import { useEffect, useRef, useState } from "react";
import { Button, Dialog } from "./ui/primitives";
import type { Layout, Rect } from "@/types";

type DragTarget =
  | { box: "face" | "game"; kind: "move"; startX: number; startY: number; orig: Rect }
  | { box: "face" | "game"; kind: "resize"; startX: number; startY: number; orig: Rect };

export function CropEditor({
  open,
  onClose,
  layout,
  videoRef,
  onSave,
}: {
  open: boolean;
  onClose: () => void;
  layout: Layout;
  videoRef: React.RefObject<HTMLVideoElement | null>;
  onSave: (next: Layout) => void;
}) {
  const [draft, setDraft] = useState<Layout>(() => structuredClone(layout));
  const [drag, setDrag] = useState<DragTarget | null>(null);
  const frameCanvasRef = useRef<HTMLCanvasElement | null>(null);
  const containerRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (open) {
      setDraft(structuredClone(layout));
      const v = videoRef.current;
      const c = frameCanvasRef.current;
      if (v && c && v.readyState >= 2) {
        c.width = v.videoWidth || 1280;
        c.height = v.videoHeight || 720;
        const ctx = c.getContext("2d");
        ctx?.drawImage(v, 0, 0, c.width, c.height);
      }
    }
  }, [open, layout, videoRef]);

  const srcAsp =
    (frameCanvasRef.current?.width || 16) /
    (frameCanvasRef.current?.height || 9);

  const clampRect = (r: Rect, box: "face" | "game"): Rect => {
    let w = Math.min(1, Math.max(0.08, r.w));
    let h = Math.min(1, Math.max(0.08, r.h));

    if (draft.mode === "split") {
      const targetAsp = box === "face" ? 1080 / 672 : 1080 / 1248;
      const normRatio = targetAsp / srcAsp;
      h = w / normRatio;
      if (h > 1) {
        h = 1;
        w = h * normRatio;
      }
    }

    const x = Math.min(1 - w, Math.max(0, r.x));
    const y = Math.min(1 - h, Math.max(0, r.y));
    return { x, y, w, h };
  };

  useEffect(() => {
    if (!drag) return;
    const onMove = (e: MouseEvent) => {
      const el = containerRef.current;
      if (!el) return;
      const bounds = el.getBoundingClientRect();
      const dx = (e.clientX - drag.startX) / bounds.width;
      const dy = (e.clientY - drag.startY) / bounds.height;

      setDraft((prev) => {
        const cur = drag.orig;
        const nextRect =
          drag.kind === "move"
            ? clampRect({ ...cur, x: cur.x + dx, y: cur.y + dy }, drag.box)
            : clampRect({ ...cur, w: cur.w + dx, h: cur.h + dy }, drag.box);
        return { ...prev, [drag.box]: nextRect };
      });
    };
    const onUp = () => setDrag(null);
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
    return () => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
    };
  }, [drag]);

  const renderBox = (box: "face" | "game", color: string, label: string) => {
    const r = draft[box];
    return (
      <div
        onMouseDown={(e) => {
          e.stopPropagation();
          setDrag({
            box,
            kind: "move",
            startX: e.clientX,
            startY: e.clientY,
            orig: r,
          });
        }}
        style={{
          left: `${r.x * 100}%`,
          top: `${r.y * 100}%`,
          width: `${r.w * 100}%`,
          height: `${r.h * 100}%`,
          borderColor: color,
        }}
        className="absolute cursor-move border-3 bg-ink/20 select-none"
      >
        <span
          style={{ backgroundColor: color }}
          className="inline-block px-1.5 py-0.5 font-mono text-[11px] font-bold uppercase text-paper"
        >
          {label}
        </span>
        <div
          onMouseDown={(e) => {
            e.stopPropagation();
            setDrag({
              box,
              kind: "resize",
              startX: e.clientX,
              startY: e.clientY,
              orig: r,
            });
          }}
          style={{ backgroundColor: color }}
          className="absolute -bottom-1.5 -right-1.5 h-3.5 w-3.5 cursor-nwse-resize"
        />
      </div>
    );
  };

  return (
    <Dialog open={open} onClose={onClose} title="Edit crop" maxWidth="max-w-3xl">
      <div className="space-y-4">
        <p className="font-mono text-xs text-ash">
          Drag boxes to position facecam and gameplay. Drag bottom-right corner to resize.
        </p>

        <div
          ref={containerRef}
          className="relative aspect-video w-full overflow-hidden rounded-none border-3 border-ink bg-black"
        >
          <canvas ref={frameCanvasRef} className="h-full w-full object-contain" />
          {renderBox("game", "#4B78DD", "Gameplay")}
          {draft.mode !== "blur" && renderBox("face", "#D33A2C", "Facecam")}
        </div>

        <div className="flex justify-end gap-2">
          <Button variant="ghost" onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="primary"
            onClick={() => {
              onSave(draft);
              onClose();
            }}
          >
            Apply crop
          </Button>
        </div>
      </div>
    </Dialog>
  );
}
