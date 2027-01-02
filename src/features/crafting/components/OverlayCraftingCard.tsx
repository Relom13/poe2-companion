import { useEffect, useState } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  Hammer,
  PlusCircle,
  Scale,
  Trash2,
} from "lucide-react";
import { api } from "../../../core/bridge/tauriBridge";
import type { CraftingAnalysis, ParsedItem } from "../../../core/types";

interface Props {
  item: ParsedItem;
  league: string;
  onOpenDashboard: () => void;
}

export function OverlayCraftingCard({ item, league, onOpenDashboard }: Props) {
  const [analysis, setAnalysis] = useState<CraftingAnalysis | null>(null);

  useEffect(() => {
    let active = true;
    api
      .analyzeItemCrafting(item, league, "auto")
      .then((res) => {
        if (active) setAnalysis(res);
      })
      .catch(() => {
        if (active) setAnalysis(null);
      });
    return () => {
      active = false;
    };
  }, [item, league]);

  if (!analysis || !analysis.canCraft) {
    return null;
  }

  const starter = analysis.starterUpgrade;
  const topAdd = analysis.recommendations.find((r) => r.kind === "add");
  const topRemove = analysis.recommendations.find((r) => r.kind === "remove");
  const topCatalyst = analysis.polishReport.catalysts[0];
  const ilvl = analysis.ilvlReport;

  if (!starter && !topAdd && !topRemove && ilvl.verdict === "endgame_ready") {
    return null;
  }

  return (
    <div className="rounded-xl border border-amber-500/25 bg-stone-950/75 p-2.5 space-y-1.5 text-[11px]">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-1.5 font-bold uppercase tracking-wider text-[10px] text-amber-300">
          <Hammer className="h-3 w-3" />
          <span>Quick Craft</span>
          <span
            className={`inline-flex items-center gap-0.5 rounded px-1.5 py-0.5 font-mono text-[9px] ${
              ilvl.verdict === "endgame_ready"
                ? "bg-emerald-500/15 text-emerald-300"
                : ilvl.verdict === "partial_t1"
                ? "bg-amber-500/20 text-amber-300"
                : "bg-rose-500/20 text-rose-300"
            }`}
          >
            {ilvl.verdict === "endgame_ready" ? (
              <CheckCircle2 className="h-2.5 w-2.5" />
            ) : (
              <AlertTriangle className="h-2.5 w-2.5" />
            )}
            iLvl {ilvl.currentIlvl}
            {ilvl.missedT1Mods.length > 0 ? ` (−${ilvl.missedT1Mods[0].missingLevels} T1)` : " Ready"}
          </span>
        </div>

        <button
          type="button"
          onClick={onOpenDashboard}
          className="text-[10px] font-medium text-amber-300/90 hover:text-amber-200 hover:underline cursor-pointer"
        >
          Full Planner →
        </button>
      </div>

      {starter && (
        <div
          className={`flex items-center justify-between gap-2 rounded border px-2 py-1 ${
            starter.verdict === "alchemyWipe"
              ? "border-amber-500/40 bg-amber-950/35 text-amber-200"
              : starter.verdict === "rareChaosOrFreshBase" ||
                starter.verdict === "rareCleanThenSlam"
              ? "border-rose-500/40 bg-rose-950/30 text-rose-200"
              : "border-emerald-500/40 bg-emerald-950/30 text-emerald-200"
          }`}
        >
          <div className="flex items-center gap-1.5 min-w-0">
            <Scale className="h-3 w-3 shrink-0" />
            <span className="truncate font-semibold">{starter.badge}</span>
          </div>
          <span className="shrink-0 font-mono text-[10px] opacity-90">
            {starter.retentionScore}/100
          </span>
        </div>
      )}

      {topAdd && (
        <div className="flex items-center justify-between gap-2 rounded bg-emerald-950/25 px-2 py-1">
          <div className="flex items-center gap-1.5 min-w-0">
            <PlusCircle className="h-3 w-3 shrink-0 text-emerald-400" />
            <span className="truncate text-emerald-200 font-medium">
              Add: {topAdd.modLabel}
            </span>
          </div>
          {topAdd.estimatedCostLabel && (
            <span className="shrink-0 font-mono text-[10px] text-amber-300">
              ~{topAdd.estimatedCostLabel}
            </span>
          )}
        </div>
      )}

      {topRemove && (
        <div className="flex items-center justify-between gap-2 rounded bg-rose-950/25 px-2 py-1">
          <div className="flex items-center gap-1.5 min-w-0">
            <Trash2 className="h-3 w-3 shrink-0 text-rose-400" />
            <span className="truncate text-rose-200 font-medium">
              Cut: {topRemove.modLabel}
            </span>
          </div>
          {topRemove.bestRouteSummary && (
            <span className="shrink-0 truncate max-w-[130px] font-mono text-[10px] text-orange-300">
              {topRemove.bestRouteSummary.includes("Whittling")
                ? "Whittling Safe"
                : topRemove.estimatedCostLabel ?? "Annul"}
            </span>
          )}
        </div>
      )}

      {topCatalyst && (
        <div className="flex items-center justify-between gap-2 px-1 text-[10px] text-indigo-300">
          <span className="truncate">Polish: {topCatalyst.name} ({topCatalyst.matchedModsCount} mods)</span>
          <span className="shrink-0 font-mono text-stone-400">20× ≈ {topCatalyst.costFor20Label}</span>
        </div>
      )}
    </div>
  );
}
