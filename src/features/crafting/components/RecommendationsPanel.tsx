import { ArrowRight, PlusCircle, ShieldCheck, Trash2 } from "lucide-react";
import type { CraftingRecommendation } from "../../../core/types";

interface Props {
  recommendations: CraftingRecommendation[];
  onPlanAdd: (groupId: string) => void;
  onPlanRemove: (existingModId: string) => void;
}

export function RecommendationsPanel({
  recommendations,
  onPlanAdd,
  onPlanRemove,
}: Props) {
  const toAdd = recommendations.filter((r) => r.kind === "add");
  const toRemove = recommendations.filter((r) => r.kind === "remove");
  const toKeep = recommendations.filter((r) => r.kind === "keep");

  if (recommendations.length === 0) {
    return (
      <div className="rounded-xl border border-stone-800 bg-stone-900/40 p-4 text-xs text-stone-400">
        No specific crafting recommendations for this item state. Explore the modifier pool on the
        right to plan custom routes.
      </div>
    );
  }

  return (
    <div className="space-y-3">
      {/* Recommended to Add */}
      {toAdd.length > 0 && (
        <div className="rounded-xl border border-emerald-500/25 bg-emerald-950/15 p-3.5 space-y-2.5">
          <div className="flex items-center justify-between">
            <h3 className="flex items-center gap-1.5 text-xs font-bold uppercase tracking-wider text-emerald-300">
              <PlusCircle className="h-3.5 w-3.5" />
              Recommended to Add
            </h3>
            <span className="text-[10px] text-stone-400">{toAdd.length} top targets</span>
          </div>

          <div className="space-y-2">
            {toAdd.map((rec, idx) => (
              <div
                key={`add-${rec.modGroupId ?? idx}`}
                className="rounded-lg border border-stone-800/90 bg-stone-950/70 p-2.5"
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-1.5">
                      <PriorityBadge priority={rec.priority} />
                      {rec.side && (
                        <span
                          className={`rounded px-1.5 py-0.5 text-[9px] font-semibold uppercase ${
                            rec.side === "prefix"
                              ? "bg-sky-500/15 text-sky-300"
                              : "bg-violet-500/15 text-violet-300"
                          }`}
                        >
                          {rec.side}
                        </span>
                      )}
                      <span className="text-xs font-semibold text-stone-100">{rec.modLabel}</span>
                    </div>
                    <p className="mt-1 text-[11px] leading-relaxed text-stone-400">{rec.reason}</p>
                    {rec.bestRouteSummary && (
                      <div className="mt-1.5 flex flex-wrap items-center gap-2 text-[10px] text-stone-400">
                        <span className="text-stone-300">{rec.bestRouteSummary}</span>
                        {rec.estimatedChancePct !== undefined && (
                          <span className="font-mono text-emerald-300">
                            {rec.estimatedChancePct.toFixed(1)}%
                          </span>
                        )}
                        {rec.estimatedCostLabel && (
                          <span className="font-mono text-amber-300">
                            ~{rec.estimatedCostLabel} avg
                          </span>
                        )}
                      </div>
                    )}
                  </div>

                  {rec.modGroupId && (
                    <button
                      onClick={() => onPlanAdd(rec.modGroupId!)}
                      className="shrink-0 inline-flex items-center gap-1 rounded-md border border-emerald-500/40 bg-emerald-950/50 px-2 py-1 text-[11px] font-medium text-emerald-200 hover:bg-emerald-900/60 transition-colors cursor-pointer"
                    >
                      <span>Routes</span>
                      <ArrowRight className="h-3 w-3" />
                    </button>
                  )}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Recommended to Remove */}
      {toRemove.length > 0 && (
        <div className="rounded-xl border border-rose-500/25 bg-rose-950/15 p-3.5 space-y-2.5">
          <div className="flex items-center justify-between">
            <h3 className="flex items-center gap-1.5 text-xs font-bold uppercase tracking-wider text-rose-300">
              <Trash2 className="h-3.5 w-3.5" />
              Recommended to Remove / Replace
            </h3>
            <span className="text-[10px] text-stone-400">{toRemove.length} weak mods</span>
          </div>

          <div className="space-y-2">
            {toRemove.map((rec, idx) => (
              <div
                key={`rem-${rec.existingModId ?? idx}`}
                className="rounded-lg border border-stone-800/90 bg-stone-950/70 p-2.5"
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-1.5">
                      <PriorityBadge priority={rec.priority} />
                      {rec.side && (
                        <span
                          className={`rounded px-1.5 py-0.5 text-[9px] font-semibold uppercase ${
                            rec.side === "prefix"
                              ? "bg-sky-500/15 text-sky-300"
                              : "bg-violet-500/15 text-violet-300"
                          }`}
                        >
                          {rec.side}
                        </span>
                      )}
                      <span className="text-xs font-medium text-rose-200">{rec.modLabel}</span>
                    </div>
                    <p className="mt-1 text-[11px] leading-relaxed text-stone-400">{rec.reason}</p>
                    {rec.bestRouteSummary && (
                      <div className="mt-1.5 flex flex-wrap items-center gap-2 text-[10px] text-stone-400">
                        <span className="text-stone-300">{rec.bestRouteSummary}</span>
                        {rec.estimatedChancePct !== undefined && (
                          <span className="font-mono text-emerald-300">
                            {rec.estimatedChancePct.toFixed(0)}% hit
                          </span>
                        )}
                        {rec.estimatedCostLabel && (
                          <span className="font-mono text-amber-300">
                            ~{rec.estimatedCostLabel} avg
                          </span>
                        )}
                      </div>
                    )}
                  </div>

                  {rec.existingModId && (
                    <button
                      onClick={() => onPlanRemove(rec.existingModId!)}
                      className="shrink-0 inline-flex items-center gap-1 rounded-md border border-rose-500/40 bg-rose-950/50 px-2 py-1 text-[11px] font-medium text-rose-200 hover:bg-rose-900/60 transition-colors cursor-pointer"
                    >
                      <span>Remove</span>
                      <ArrowRight className="h-3 w-3" />
                    </button>
                  )}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Protect / Keep */}
      {toKeep.length > 0 && (
        <div className="rounded-xl border border-amber-500/20 bg-amber-950/10 p-3 space-y-2">
          <h3 className="flex items-center gap-1.5 text-xs font-bold uppercase tracking-wider text-amber-300">
            <ShieldCheck className="h-3.5 w-3.5" />
            Keep &amp; Protect
          </h3>
          <div className="space-y-1.5">
            {toKeep.map((rec, idx) => (
              <div
                key={`keep-${rec.existingModId ?? idx}`}
                className="flex items-start justify-between gap-2 rounded-lg border border-stone-800/70 bg-stone-950/50 px-2.5 py-1.5"
              >
                <div className="min-w-0">
                  <div className="flex items-center gap-1.5">
                    {rec.isFractured && (
                      <span className="rounded bg-amber-500/20 px-1.5 py-0.5 text-[9px] font-bold uppercase text-amber-300">
                        Fractured
                      </span>
                    )}
                    <span className="text-xs font-medium text-stone-200">{rec.modLabel}</span>
                  </div>
                  <p className="text-[10px] text-stone-400">{rec.reason}</p>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}

function PriorityBadge({ priority }: { priority: "high" | "medium" | "low" }) {
  const styles =
    priority === "high"
      ? "border-amber-500/40 bg-amber-500/15 text-amber-300"
      : priority === "medium"
      ? "border-stone-600 bg-stone-800 text-stone-300"
      : "border-stone-700 bg-stone-900 text-stone-400";
  return (
    <span className={`rounded border px-1.5 py-0.5 text-[9px] font-bold uppercase ${styles}`}>
      {priority}
    </span>
  );
}
