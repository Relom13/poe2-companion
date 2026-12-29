import { CheckCircle2, Circle, FolderSearch } from "lucide-react";
import type { AppConfig, CampaignMilestone } from "../../../core/types";

function rewardBadgeClass(rewardType: string): string {
  switch (rewardType) {
    case "spirit":
      return "border-amber-500/40 bg-amber-950/50 text-amber-200";
    case "passive":
      return "border-emerald-500/40 bg-emerald-950/50 text-emerald-300";
    case "resistance":
      return "border-sky-500/40 bg-sky-950/50 text-sky-300";
    case "ascendancy":
      return "border-fuchsia-500/40 bg-fuchsia-950/50 text-fuchsia-300";
    case "life":
      return "border-rose-500/40 bg-rose-950/50 text-rose-300";
    default:
      return "border-stone-700 bg-stone-900 text-stone-300";
  }
}

interface CampaignMilestonesViewProps {
  config: AppConfig | null;
  logPathDraft: string;
  onLogPathDraftChange: (value: string) => void;
  onConfigPatch: (patch: Partial<AppConfig>) => void;
  onDetectClientLog: () => void;
  selectedActFilter: number | "all";
  onSelectActFilter: (act: number | "all") => void;
  milestones: CampaignMilestone[];
  completedSet: Set<string>;
  matchingZoneIds: Set<string>;
  onToggleMilestone: (milestoneId: string) => void;
}

export function CampaignMilestonesView({
  config,
  logPathDraft,
  onLogPathDraftChange,
  onConfigPatch,
  onDetectClientLog,
  selectedActFilter,
  onSelectActFilter,
  milestones,
  completedSet,
  matchingZoneIds,
  onToggleMilestone,
}: CampaignMilestonesViewProps) {
  return (
    <div className="space-y-4">
      {/* Passive Client.txt Config Card */}
      <div className="rounded-2xl border border-stone-800 bg-stone-900/50 p-4 space-y-3 text-xs">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h4 className="font-bold text-stone-100">
              Passive Client.txt Zone Tracker (Zero-Ban Shared Read-Only)
            </h4>
            <p className="text-[11px] text-stone-400">
              Opens <code className="text-stone-300">LatestClient.txt</code> /{" "}
              <code className="text-stone-300">Client.txt</code> with{" "}
              <code>FILE_SHARE_READ | WRITE | DELETE</code> so PoE 2 is never locked.
            </p>
          </div>
          <label className="inline-flex items-center gap-2 cursor-pointer">
            <span className="text-stone-300">Enable Tracker</span>
            <input
              type="checkbox"
              checked={Boolean(config?.clientLogEnabled)}
              onChange={(e) => onConfigPatch({ clientLogEnabled: e.target.checked })}
              className="h-4 w-4 accent-indigo-500"
            />
          </label>
        </div>

        <div className="flex flex-wrap gap-2">
          <input
            type="text"
            value={logPathDraft}
            onChange={(e) => onLogPathDraftChange(e.target.value)}
            onBlur={() => {
              const trimmed = logPathDraft.trim();
              if (trimmed !== (config?.clientLogPath ?? "")) {
                onConfigPatch({ clientLogPath: trimmed });
              }
            }}
            placeholder="C:\Program Files (x86)\Steam\steamapps\common\Path of Exile 2\logs\LatestClient.txt"
            className="min-w-[260px] flex-1 rounded-lg border border-stone-700 bg-stone-950 px-3 py-1.5 font-mono text-[11px] text-stone-200 focus:border-indigo-500 focus:outline-none"
          />
          <button
            type="button"
            onClick={onDetectClientLog}
            className="inline-flex items-center gap-1.5 rounded-lg border border-indigo-500/40 bg-indigo-950/50 px-3 py-1.5 text-xs font-medium text-indigo-200 hover:bg-indigo-900/50 cursor-pointer"
          >
            <FolderSearch className="h-3.5 w-3.5" />
            <span>Auto-Detect</span>
          </button>
        </div>
      </div>

      {/* Act Filter */}
      <div className="flex flex-wrap items-center gap-1.5">
        {(["all", 1, 2, 3] as const).map((act) => (
          <button
            key={String(act)}
            type="button"
            onClick={() => onSelectActFilter(act)}
            className={`rounded-lg border px-3 py-1 text-xs font-medium cursor-pointer ${
              selectedActFilter === act
                ? "border-amber-500/50 bg-amber-950/50 text-amber-200"
                : "border-stone-800 bg-stone-900 text-stone-400 hover:text-stone-200"
            }`}
          >
            {act === "all" ? "All Acts (1–3)" : `Act ${act}`}
          </button>
        ))}
      </div>

      {/* Milestones Checklist */}
      <div className="space-y-2">
        {milestones.map((m) => {
          const done = completedSet.has(m.id);
          const isCurrentZone = matchingZoneIds.has(m.id);
          return (
            <button
              key={m.id}
              type="button"
              onClick={() => onToggleMilestone(m.id)}
              className={`flex w-full items-start justify-between gap-3 rounded-xl border px-3.5 py-2.5 text-left transition-colors cursor-pointer ${
                isCurrentZone
                  ? "border-indigo-400/70 bg-indigo-950/40 shadow-[0_0_12px_rgba(99,102,241,0.2)]"
                  : done
                  ? "border-emerald-500/25 bg-emerald-950/15 opacity-70"
                  : "border-stone-800 bg-stone-900/50 hover:border-stone-700"
              }`}
            >
              <div className="flex items-start gap-2.5 min-w-0">
                {done ? (
                  <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
                ) : (
                  <Circle className="mt-0.5 h-4 w-4 shrink-0 text-stone-500" />
                )}
                <div className="min-w-0">
                  <div className="flex flex-wrap items-center gap-1.5 text-xs">
                    <span className="font-mono text-[10px] text-stone-500">
                      {m.actLabel}
                    </span>
                    <span className="font-semibold text-stone-100">{m.zone}</span>
                    {isCurrentZone && (
                      <span className="rounded bg-indigo-500/25 px-1.5 py-0.5 text-[9px] font-bold uppercase text-indigo-200">
                        You Are Here
                      </span>
                    )}
                  </div>
                  <p
                    className={`mt-0.5 text-[11px] ${
                      done ? "text-stone-500 line-through" : "text-stone-400"
                    }`}
                  >
                    {m.objective}
                  </p>
                </div>
              </div>
              <span
                className={`shrink-0 rounded-md border px-2 py-0.5 text-[10px] font-semibold ${rewardBadgeClass(
                  m.rewardType
                )}`}
              >
                {m.reward}
              </span>
            </button>
          );
        })}
      </div>
    </div>
  );
}
