import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { Check, Copy, Crop, FileText } from "lucide-react";
import { useStore } from "@/store";
import { Button, Checkbox, Input, Select } from "./ui/primitives";
import { CropEditor } from "./CropEditor";
import type { CaptionWord, Clip, Layout } from "@/types";

export function Inspector({
  clip,
  videoRef,
}: {
  clip: Clip;
  videoRef: React.RefObject<HTMLVideoElement | null>;
}) {
  const {
    presets,
    settings,
    updateClip,
    applyLayoutToSelected,
    savePreset,
    importSrt,
    saveSettings,
  } = useStore();

  const [tab, setTab] = useState<"layout" | "captions" | "publish">("layout");
  const [cropOpen, setCropOpen] = useState(false);
  const [presetName, setPresetName] = useState("");
  const [copied, setCopied] = useState(false);

  const setMode = (mode: Layout["mode"]) => {
    updateClip(clip.id, { layout: { ...clip.layout, mode } });
  };

  const handleSavePreset = async () => {
    const name = presetName.trim();
    if (!name) return;
    await savePreset({
      id: `preset-${Date.now()}`,
      name,
      layout: structuredClone(clip.layout),
    });
    setPresetName("");
  };

  const handleImportSrt = async () => {
    const selected = await open({
      multiple: false,
      filters: [{ name: "Subtitles", extensions: ["srt"] }],
    });
    if (typeof selected === "string" && selected.length > 0) {
      await importSrt(selected);
    }
  };

  const updateWord = (idx: number, patch: Partial<CaptionWord>) => {
    const next = clip.words.map((w, i) => (i === idx ? { ...w, ...patch } : w));
    updateClip(clip.id, { words: next });
  };

  const handleCopy = async () => {
    const text = `${clip.title}\n\n${clip.hashtags.join(" ")}`;
    await navigator.clipboard.writeText(text);
    setCopied(true);
    setTimeout(() => setCopied(false), 1500);
  };

  return (
    <aside className="flex h-full w-[340px] shrink-0 flex-col border-l-3 border-ink bg-surface">
      <div className="grid grid-cols-3 border-b-3 border-ink">
        {(["layout", "captions", "publish"] as const).map((t) => (
          <button
            key={t}
            type="button"
            onClick={() => setTab(t)}
            className={`label py-3 border-r-3 border-ink last:border-r-0 transition-colors cursor-pointer ${
              tab === t
                ? "bg-ink text-paper"
                : "bg-surface text-ink hover:bg-paper"
            }`}
          >
            {t}
          </button>
        ))}
      </div>

      <div className="flex-1 overflow-y-auto p-4 text-sm">
        {tab === "layout" && (
          <div className="space-y-4">
            <div className="space-y-1.5">
              <span className="label block text-ash">Streamer preset</span>
              <Select
                value=""
                onChange={(e) => {
                  const p = presets.find((x) => x.id === e.target.value);
                  if (p) updateClip(clip.id, { layout: structuredClone(p.layout) });
                }}
              >
                <option value="" disabled>
                  Apply a preset...
                </option>
                {presets.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.name}
                  </option>
                ))}
              </Select>
            </div>

            <div className="space-y-1.5">
              <span className="label block text-ash">Vertical template</span>
              <div className="grid grid-cols-3 gap-1.5">
                {(["split", "floating", "blur"] as const).map((m) => (
                  <Button
                    key={m}
                    size="sm"
                    variant={clip.layout.mode === m ? "primary" : "secondary"}
                    onClick={() => setMode(m)}
                  >
                    {m}
                  </Button>
                ))}
              </div>
            </div>

            <div className="space-y-2 pt-1">
              <Button
                variant="secondary"
                className="w-full"
                onClick={() => setCropOpen(true)}
              >
                <Crop className="h-4 w-4" />
                Edit crop
              </Button>
              <Button
                variant="ghost"
                size="sm"
                className="w-full"
                onClick={() => applyLayoutToSelected(clip.layout)}
              >
                Apply layout to selected
              </Button>
            </div>

            <div className="space-y-2 border-t-3 border-ink pt-4">
              <span className="label block text-ash">
                Save current layout as preset
              </span>
              <div className="flex gap-2">
                <Input
                  value={presetName}
                  onChange={(e) => setPresetName(e.target.value)}
                  placeholder="e.g. Windah 1080p"
                />
                <Button
                  size="sm"
                  variant="secondary"
                  disabled={!presetName.trim()}
                  onClick={handleSavePreset}
                >
                  Save
                </Button>
              </div>
            </div>
          </div>
        )}

        {tab === "captions" && (
          <div className="space-y-3">
            <div className="flex items-center justify-between">
              <span className="label text-ash">{clip.words.length} words</span>
              <Button size="sm" variant="secondary" onClick={handleImportSrt}>
                <FileText className="h-3.5 w-3.5" />
                Import .srt
              </Button>
            </div>

            {clip.words.length === 0 ? (
              <p className="border-2 border-dashed border-ink bg-paper p-3 font-mono text-xs text-ash">
                No captions for this segment. Import an .srt file or pick a YouTube VOD with captions.
              </p>
            ) : (
              <div className="space-y-1.5">
                {clip.words.map((w, idx) => (
                  <div key={`${w.start}-${idx}`} className="flex items-center gap-1.5">
                    <Input
                      value={w.text}
                      onChange={(e) => updateWord(idx, { text: e.target.value })}
                      className="h-8 border-2 text-xs"
                    />
                    <button
                      type="button"
                      onClick={() => {
                        const order: CaptionWord["kind"][] = [
                          "normal",
                          "hype",
                          "censored",
                        ];
                        const next =
                          order[(order.indexOf(w.kind) + 1) % order.length];
                        updateWord(idx, { kind: next });
                      }}
                      className={`h-8 shrink-0 rounded-none border-2 px-2 font-mono text-[10px] font-bold uppercase cursor-pointer ${
                        w.kind === "hype"
                          ? "border-accent text-accent bg-accent/10"
                          : w.kind === "censored"
                          ? "border-stop text-stop bg-stop/10"
                          : "border-hair text-mute bg-paper"
                      }`}
                    >
                      {w.kind}
                    </button>
                  </div>
                ))}
              </div>
            )}
          </div>
        )}

        {tab === "publish" && (
          <div className="space-y-4">
            <label className="block space-y-1.5">
              <span className="label block text-ash">Clip title</span>
              <textarea
                rows={3}
                value={clip.title}
                onChange={(e) => updateClip(clip.id, { title: e.target.value })}
                className="w-full rounded-none border-3 border-ink bg-paper p-2.5 font-mono text-sm text-ink focus:border-accent focus:shadow-[0_0_0_3px_rgba(75,120,221,.25)] outline-none"
              />
            </label>

            <label className="block space-y-1.5">
              <span className="label block text-ash">Hashtags</span>
              <Input
                value={clip.hashtags.join(" ")}
                onChange={(e) =>
                  updateClip(clip.id, {
                    hashtags: e.target.value.split(/\s+/).filter(Boolean),
                  })
                }
              />
            </label>

            <Button variant="secondary" className="w-full" onClick={handleCopy}>
              {copied ? (
                <>
                  <Check className="h-4 w-4 text-ok" />
                  Copied
                </>
              ) : (
                <>
                  <Copy className="h-4 w-4" />
                  Copy title and hashtags
                </>
              )}
            </Button>

            {settings && (
              <div className="space-y-2.5 border-t-3 border-ink pt-4">
                <Checkbox
                  checked={settings.watermark.enabled}
                  onChange={(enabled) =>
                    saveSettings({
                      ...settings,
                      watermark: { ...settings.watermark, enabled },
                    })
                  }
                  label="Campaign watermark"
                />
                {settings.watermark.enabled && (
                  <Input
                    value={settings.watermark.text}
                    onChange={(e) =>
                      saveSettings({
                        ...settings,
                        watermark: { ...settings.watermark, text: e.target.value },
                      })
                    }
                    placeholder="@channelname"
                  />
                )}
              </div>
            )}
          </div>
        )}
      </div>

      <CropEditor
        open={cropOpen}
        onClose={() => setCropOpen(false)}
        layout={clip.layout}
        videoRef={videoRef}
        onSave={(layout) => updateClip(clip.id, { layout })}
      />
    </aside>
  );
}
