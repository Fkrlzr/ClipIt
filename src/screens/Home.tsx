import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { Film, Link2, Settings as SettingsIcon, Trash2 } from "lucide-react";
import { useStore } from "@/store";
import { Badge, Button, Input } from "@/components/ui/primitives";
import { formatEncoderLabel, formatTime } from "@/utils/format";

export function Home() {
  const {
    recentProjects,
    encoder,
    loadingStage,
    loadingMessage,
    error,
    openYoutube,
    openLocal,
    openProject,
    removeProject,
    setSettingsOpen,
    clearError,
  } = useStore();

  const [url, setUrl] = useState("");
  const busy = loadingStage !== null;

  const handleSubmitUrl = (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = url.trim();
    if (!trimmed || busy) return;
    openYoutube(trimmed);
  };

  const handlePickFile = async () => {
    if (busy) return;
    const selected = await open({
      multiple: false,
      filters: [{ name: "Video", extensions: ["mp4", "mkv", "mov"] }],
    });
    if (typeof selected === "string" && selected.length > 0) {
      openLocal(selected);
    }
  };

  return (
    <div className="relative flex h-full flex-col overflow-hidden bg-paper grid-bg text-ink">
      {/* Decorative floating brutalist geometry */}
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-0 z-0 overflow-hidden"
      >
        <div className="hero-float-a absolute top-[12%] left-[5%] h-20 w-20 border-3 border-ink opacity-[0.12]" />
        <div className="hero-float-b absolute top-[62%] right-[8%] h-24 w-24 border-3 border-ink opacity-[0.09]" />
        <div className="hero-float-c absolute bottom-[14%] left-[14%] h-14 w-14 border-3 border-ink opacity-[0.11]" />
        <div className="hero-float-b absolute top-[22%] right-[14%] h-10 w-10 bg-accent opacity-[0.22]" />
        <div className="hero-float-a absolute top-[46%] left-[7%] h-9 w-9 border-3 border-accent opacity-30" />
        <div className="hero-float-c absolute bottom-[32%] right-[24%] h-12 w-12 border-3 border-ink opacity-[0.08]" />
        <div className="hero-float-b absolute top-[16%] left-[36%] h-5 w-5 bg-accent opacity-[0.22]" />
        <div className="hero-float-a absolute bottom-[22%] right-[38%] h-4 w-4 border-2 border-accent opacity-30" />
        <div className="hero-float-c absolute top-[72%] left-[42%] h-7 w-7 border-3 border-ink opacity-[0.1]" />
        <div className="hero-float-b absolute top-[34%] right-[30%] h-4 w-4 bg-ink opacity-[0.12]" />
      </div>

      <header className="relative z-10 flex h-14 shrink-0 items-center justify-between border-b-3 border-ink bg-surface px-5">
        <div className="flex items-center gap-3">
          <div className="flex items-center gap-2">
            <span className="inline-block h-2.5 w-2.5 bg-accent" />
            <span className="display text-xl text-ink">ClipIt</span>
          </div>
          <Badge tone="ink">{formatEncoderLabel(encoder)}</Badge>
        </div>
        <Button
          variant="ghost"
          size="sm"
          onClick={() => setSettingsOpen(true)}
        >
          <SettingsIcon className="h-3.5 w-3.5" />
          Settings
        </Button>
      </header>

      <main className="relative z-10 mx-auto flex w-full max-w-3xl flex-1 flex-col justify-center gap-8 px-6 py-10">
        <section className="space-y-5">
          <h1 className="display text-5xl sm:text-6xl text-ink">
            <span className="block">TURN YOUR</span>
            <span className="my-1 inline-block bg-ink px-3 py-1 text-paper">
              LIVESTREAM
            </span>
            <span className="block">INTO CLIPS</span>
          </h1>
          <p className="max-w-[60ch] text-sm text-ash">
            Scans YouTube heatmaps, live chat spikes, and audio peaks locally. No AI or cloud fees.
          </p>

          <form onSubmit={handleSubmitUrl} className="flex flex-wrap gap-2 sm:flex-nowrap">
            <div className="relative flex-1 min-w-[240px]">
              <Link2 className="pointer-events-none absolute left-3 top-3 h-4 w-4 text-mute" />
              <Input
                value={url}
                onChange={(e) => setUrl(e.target.value)}
                placeholder="Paste a YouTube VOD link"
                disabled={busy}
                className="pl-9"
              />
            </div>
            <Button
              type="submit"
              variant="primary"
              disabled={busy || !url.trim()}
            >
              Scan VOD
            </Button>
            <Button
              type="button"
              variant="secondary"
              disabled={busy}
              onClick={handlePickFile}
            >
              <Film className="h-4 w-4" />
              Open file
            </Button>
          </form>

          {busy && (
            <div className="border-3 border-ink bg-surface px-4 py-3 text-sm">
              <div className="flex items-center justify-between gap-2">
                <span className="font-mono text-xs font-bold uppercase text-ink">
                  {loadingMessage ?? "Working..."}
                </span>
                <span className="label text-accent">{loadingStage}</span>
              </div>
              <div className="mt-2 h-2 w-full border-2 border-ink bg-paper overflow-hidden">
                <div className="h-full w-1/2 bg-accent animate-pulse" />
              </div>
              <p className="mt-2 font-mono text-[11px] text-ash">
                Stages: Reading video info, captions, scoring. Live chat continues in the background.
              </p>
            </div>
          )}

          {error && (
            <div className="flex items-start justify-between gap-3 border-3 border-stop bg-stop/10 px-4 py-3 text-sm text-stop">
              <div>
                <p className="label">Could not open source</p>
                <p className="mt-1 font-mono text-xs text-ink">{error}</p>
              </div>
              <button
                type="button"
                onClick={clearError}
                className="font-mono text-xs font-bold uppercase underline cursor-pointer"
              >
                Dismiss
              </button>
            </div>
          )}
        </section>

        <section className="space-y-2.5">
          <h2 className="label text-ash">Recent projects</h2>
          {recentProjects.length === 0 ? (
            <div className="border-3 border-ink bg-surface px-4 py-6 text-center font-mono text-xs text-ash">
              No projects yet. Paste a YouTube VOD link or open a local video file to begin.
            </div>
          ) : (
            <div className="border-3 border-ink bg-surface">
              {recentProjects.map((p) => (
                <div
                  key={p.id}
                  className="group flex items-center justify-between gap-3 border-b-2 border-ink last:border-b-0 px-4 py-2.5 transition-colors hover:bg-ink hover:text-paper"
                >
                  <button
                    type="button"
                    onClick={() => openProject(p.id)}
                    className="flex min-w-0 flex-1 items-center gap-3 text-left cursor-pointer"
                  >
                    <div className="min-w-0 flex-1">
                      <p className="truncate text-sm font-semibold">
                        {p.title}
                      </p>
                      <p className="font-mono text-xs text-ash group-hover:text-paper/70 tabular-nums">
                        {p.channel} ({formatTime(p.duration)}) — {p.clipCount} clips
                      </p>
                    </div>
                  </button>
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => removeProject(p.id)}
                    aria-label={`Delete ${p.title}`}
                    className="group-hover:text-paper group-hover:hover:bg-stop"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </Button>
                </div>
              ))}
            </div>
          )}
        </section>
      </main>
    </div>
  );
}
