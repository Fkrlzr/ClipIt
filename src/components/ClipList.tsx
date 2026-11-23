import { useStore } from "@/store";
import { Badge, Button, Checkbox } from "./ui/primitives";
import { formatTime } from "@/utils/format";

export function ClipList() {
  const {
    project,
    selectedClipId,
    selectClip,
    updateClip,
    exportJobs,
    startBatchExport,
  } = useStore();

  if (!project) return null;

  const selectedCount = project.clips.filter((c) => c.selected).length;
  const isExporting = Object.values(exportJobs).some(
    (j) => j.status !== "Done" && j.status !== "Failed"
  );

  return (
    <aside className="flex h-full w-[300px] shrink-0 flex-col border-r-3 border-ink bg-surface">
      <div className="flex items-center justify-between border-b-3 border-ink px-3 py-2.5">
        <span className="label text-ink">
          Ranked clips ({project.clips.length})
        </span>
        <Button
          variant="ghost"
          size="sm"
          onClick={() => {
            const allSelected = selectedCount === project.clips.length;
            project.clips.forEach((c) =>
              updateClip(c.id, { selected: !allSelected })
            );
          }}
        >
          {selectedCount === project.clips.length ? "Clear" : "Select all"}
        </Button>
      </div>

      <div className="flex-1 overflow-y-auto divide-y divide-hair">
        {project.clips.length === 0 ? (
          <div className="p-4 font-mono text-xs text-ash">
            No moments found. Lower clip length or enable more signals in Settings.
          </div>
        ) : (
          project.clips.map((clip) => {
            const active = clip.id === selectedClipId;
            const job = exportJobs[clip.id];
            return (
              <div
                key={clip.id}
                onClick={() => selectClip(clip.id)}
                className={`flex cursor-pointer items-start gap-2.5 px-3 py-2.5 transition-colors ${
                  active
                    ? "bg-ink text-paper"
                    : "bg-surface text-ink hover:bg-paper"
                }`}
              >
                <div
                  className="pt-0.5"
                  onClick={(e) => e.stopPropagation()}
                >
                  <Checkbox
                    checked={clip.selected}
                    onChange={(selected) => updateClip(clip.id, { selected })}
                  />
                </div>
                <div className="min-w-0 flex-1">
                  <div className="flex items-center justify-between gap-2">
                    <div className="flex items-center gap-1.5">
                      <Badge
                        tone="accent"
                        className={
                          active
                            ? "!border-paper !text-paper !bg-transparent"
                            : ""
                        }
                      >
                        #{clip.rank}
                      </Badge>
                      <span className="font-mono text-xs font-bold tabular-nums">
                        {clip.score}
                      </span>
                    </div>
                    <span
                      className={`font-mono text-[11px] tabular-nums ${
                        active ? "text-paper/70" : "text-ash"
                      }`}
                    >
                      {formatTime(clip.start)}–{formatTime(clip.end)}
                    </span>
                  </div>
                  <p className="mt-1 truncate text-xs font-semibold">
                    {clip.title}
                  </p>
                  {job && (
                    <div className="mt-1.5">
                      <div className="flex justify-between font-mono text-[11px] tabular-nums">
                        <span
                          className={
                            job.error
                              ? "text-stop"
                              : job.status === "Done"
                              ? "text-ok"
                              : active
                              ? "text-accent-light"
                              : "text-accent"
                          }
                        >
                          {job.error ? job.error : job.status}
                        </span>
                        <span>{Math.round(job.pct)}%</span>
                      </div>
                      <div className="mt-0.5 h-1.5 w-full overflow-hidden bg-hair">
                        <div
                          className={`h-full ${
                            job.error
                              ? "bg-stop"
                              : job.status === "Done"
                              ? "bg-ok"
                              : "bg-accent"
                          }`}
                          style={{ width: `${job.pct}%` }}
                        />
                      </div>
                    </div>
                  )}
                </div>
              </div>
            );
          })
        )}
      </div>

      <div className="border-t-3 border-ink p-3">
        <Button
          variant="primary"
          className="w-full"
          disabled={selectedCount === 0 || isExporting}
          onClick={startBatchExport}
        >
          Export selected ({selectedCount})
        </Button>
      </div>
    </aside>
  );
}
