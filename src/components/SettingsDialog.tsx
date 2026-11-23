import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { useStore } from "@/store";
import { Button, Checkbox, Dialog, Input, Select, Slider } from "./ui/primitives";
import type { Settings, SlangDict } from "@/types";

export function SettingsDialog() {
  const {
    settings,
    settingsOpen,
    setSettingsOpen,
    saveSettings,
    project,
    reanalyze,
  } = useStore();

  const [draft, setDraft] = useState<Settings | null>(null);
  const [slangText, setSlangText] = useState("");
  const [slangError, setSlangError] = useState<string | null>(null);

  useEffect(() => {
    if (settings && settingsOpen) {
      setDraft(structuredClone(settings));
      setSlangText(JSON.stringify(settings.slang, null, 2));
      setSlangError(null);
    }
  }, [settings, settingsOpen]);

  if (!draft) return null;

  const wSum =
    draft.weights.heat + draft.weights.chat + draft.weights.audio || 1;
  const pctHeat = Math.round((draft.weights.heat / wSum) * 100);
  const pctChat = Math.round((draft.weights.chat / wSum) * 100);
  const pctAudio = Math.max(0, 100 - pctHeat - pctChat);

  const handleBrowseOutput = async () => {
    const dir = await open({ directory: true, multiple: false });
    if (typeof dir === "string" && dir.length > 0) {
      setDraft((d) => (d ? { ...d, outputDir: dir } : d));
    }
  };

  const handleSave = async (andReanalyze: boolean) => {
    let parsedSlang: SlangDict;
    try {
      parsedSlang = JSON.parse(slangText) as SlangDict;
      if (
        !Array.isArray(parsedSlang.replacements) ||
        !Array.isArray(parsedSlang.hype) ||
        !Array.isArray(parsedSlang.profanity)
      ) {
        throw new Error("Dictionary must have replacements, hype, and profanity arrays.");
      }
    } catch (e) {
      setSlangError(String(e));
      return;
    }

    const next: Settings = { ...draft, slang: parsedSlang };
    await saveSettings(next);
    setSettingsOpen(false);
    if (andReanalyze && project) {
      await reanalyze();
    }
  };

  return (
    <Dialog
      open={settingsOpen}
      onClose={() => setSettingsOpen(false)}
      title="Settings"
      maxWidth="max-w-2xl"
    >
      <div className="space-y-5 text-sm">
        <section className="space-y-2.5">
          <div className="flex items-center justify-between">
            <h3 className="label text-ink">Signal weights</h3>
            <span className="font-mono text-xs text-ash tabular-nums">
              {pctHeat}% heatmap / {pctChat}% chat / {pctAudio}% audio
            </span>
          </div>
          <div className="grid grid-cols-[120px_1fr_44px] items-center gap-3">
            <span className="font-mono text-xs font-bold uppercase text-heat">
              Heatmap
            </span>
            <Slider
              min={0}
              max={100}
              value={Math.round(draft.weights.heat * 100)}
              onChange={(v) =>
                setDraft({
                  ...draft,
                  weights: { ...draft.weights, heat: v / 100 },
                })
              }
            />
            <span className="text-right font-mono text-xs text-ash tabular-nums">
              {pctHeat}%
            </span>

            <span className="font-mono text-xs font-bold uppercase text-chat">
              Live chat
            </span>
            <Slider
              min={0}
              max={100}
              value={Math.round(draft.weights.chat * 100)}
              onChange={(v) =>
                setDraft({
                  ...draft,
                  weights: { ...draft.weights, chat: v / 100 },
                })
              }
            />
            <span className="text-right font-mono text-xs text-ash tabular-nums">
              {pctChat}%
            </span>

            <span className="font-mono text-xs font-bold uppercase text-audio">
              Audio peaks
            </span>
            <Slider
              min={0}
              max={100}
              value={Math.round(draft.weights.audio * 100)}
              onChange={(v) =>
                setDraft({
                  ...draft,
                  weights: { ...draft.weights, audio: v / 100 },
                })
              }
            />
            <span className="text-right font-mono text-xs text-ash tabular-nums">
              {pctAudio}%
            </span>
          </div>
        </section>

        <section className="grid grid-cols-2 gap-4">
          <label className="space-y-1.5">
            <span className="label block text-ash">Target clip length</span>
            <Select
              value={draft.clipLength}
              onChange={(e) =>
                setDraft({ ...draft, clipLength: Number(e.target.value) })
              }
            >
              <option value={30}>30 seconds</option>
              <option value={45}>45 seconds</option>
              <option value={60}>60 seconds</option>
              <option value={90}>90 seconds</option>
            </Select>
          </label>

          <div className="flex items-end pb-2">
            <Checkbox
              checked={draft.bleep}
              onChange={(bleep) => setDraft({ ...draft, bleep })}
              label="Bleep censored words"
            />
          </div>
        </section>

        <section className="space-y-1.5">
          <span className="label block text-ash">Output folder</span>
          <div className="flex gap-2">
            <Input
              value={draft.outputDir}
              onChange={(e) =>
                setDraft({ ...draft, outputDir: e.target.value })
              }
            />
            <Button type="button" onClick={handleBrowseOutput}>
              Browse
            </Button>
          </div>
        </section>

        <section className="space-y-1.5">
          <span className="label block text-ash">
            Indonesian slang and profanity dictionary (JSON)
          </span>
          <textarea
            value={slangText}
            onChange={(e) => {
              setSlangText(e.target.value);
              setSlangError(null);
            }}
            rows={8}
            spellCheck={false}
            className="w-full rounded-none border-3 border-ink bg-paper p-2.5 font-mono text-xs text-ink focus:border-accent focus:shadow-[0_0_0_3px_rgba(75,120,221,.25)] outline-none"
          />
          {slangError && (
            <p className="font-mono text-xs text-stop">{slangError}</p>
          )}
        </section>

        <div className="flex justify-end gap-2 border-t-3 border-ink pt-3">
          <Button variant="ghost" onClick={() => setSettingsOpen(false)}>
            Cancel
          </Button>
          {project && (
            <Button variant="secondary" onClick={() => handleSave(true)}>
              Save and rescore
            </Button>
          )}
          <Button variant="primary" onClick={() => handleSave(false)}>
            Save changes
          </Button>
        </div>
      </div>
    </Dialog>
  );
}
