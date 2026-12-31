import type { FilterSelection, ModifierFilterPlan, ParsedModifier } from "../../../core/types";

function tierColor(tier: number | null): string {
  if (tier === null) return "bg-stone-800 text-stone-400";
  if (tier === 1) return "bg-amber-500/20 text-amber-300 border border-amber-400/40";
  if (tier === 2) return "bg-sky-500/20 text-sky-300 border border-sky-400/40";
  if (tier === 3) return "bg-emerald-500/20 text-emerald-300 border border-emerald-400/40";
  return "bg-stone-700/60 text-stone-300";
}

function kindBadge(kind: string): { label: string; cls: string } {
  switch (kind) {
    case "prefix":
      return { label: "P", cls: "bg-blue-950 text-blue-300 border border-blue-500/40" };
    case "suffix":
      return { label: "S", cls: "bg-purple-950 text-purple-300 border border-purple-500/40" };
    case "implicit":
      return { label: "IMP", cls: "bg-amber-950 text-amber-300 border border-amber-500/40" };
    case "rune":
      return { label: "RUNE", cls: "bg-cyan-950 text-cyan-300 border border-cyan-500/40" };
    case "enchant":
      return { label: "ENC", cls: "bg-teal-950 text-teal-300 border border-teal-500/40" };
    case "fractured":
      return { label: "FRAC", cls: "bg-yellow-950 text-yellow-200 border border-yellow-500/40" };
    default:
      return { label: "MOD", cls: "bg-stone-800 text-stone-400" };
  }
}

interface Props {
  modifier: ParsedModifier;
  selection: FilterSelection;
  plan?: ModifierFilterPlan | null;
  onChange: (next: FilterSelection) => void;
  compact?: boolean;
}

export function ModifierRow({ modifier, selection, plan, onChange, compact = false }: Props) {
  const kb = kindBadge(modifier.kind);
  const canFilter = modifier.tradeStatId !== null;

  return (
    <div
      className={`group flex items-center gap-2 rounded-lg border transition-colors ${
        selection.enabled
          ? "border-amber-500/40 bg-amber-950/20"
          : "border-stone-800/80 bg-stone-900/50 hover:border-stone-700"
      } ${compact ? "px-2 py-1.5" : "px-3 py-2"}`}
    >
      <input
        type="checkbox"
        checked={selection.enabled}
        disabled={!canFilter}
        onChange={(e) => onChange({ ...selection, enabled: e.target.checked })}
        title={
          canFilter
            ? `Filter by ${modifier.tradeStatId}`
            : "No matching Trade2 stat filter found (click Sync Trade2 Data in the sidebar if stats are not synced)"
        }
        className="h-3.5 w-3.5 accent-amber-500 disabled:opacity-30 cursor-pointer disabled:cursor-not-allowed shrink-0"
      />

      <span className={`inline-flex min-w-[24px] justify-center rounded px-1 py-0.5 text-[10px] font-bold shrink-0 ${kb.cls}`}>
        {kb.label}
      </span>

      {modifier.tier !== null && (
        <span className={`rounded px-1.5 py-0.5 text-[10px] font-bold shrink-0 ${tierColor(modifier.tier)}`}>
          T{modifier.tier}
        </span>
      )}

      {modifier.isFractured &&
        (modifier.kind === "prefix" || modifier.kind === "suffix") && (
          <span className="rounded border border-yellow-500/40 bg-yellow-950/80 px-1 py-0.5 text-[10px] font-bold text-yellow-200 shrink-0">
            FRAC
          </span>
        )}

      <div className="min-w-0 flex-1">
        <div className="flex flex-wrap items-center gap-1.5">
          <p className={`truncate text-stone-100 ${compact ? "text-xs" : "text-sm"}`}>
            {modifier.text}
          </p>
          {modifier.isOverRolled && (
            <span className="rounded border border-rose-400/50 bg-rose-950/80 px-1 py-px text-[9px] font-bold uppercase text-rose-200 shrink-0">
              Over-Roll
            </span>
          )}
          {plan?.isBreakpoint && selection.enabled && (
            <span className="rounded border border-amber-400/40 bg-amber-950/70 px-1 py-px text-[9px] font-semibold uppercase text-amber-200 shrink-0">
              Breakpoint
            </span>
          )}
          {!selection.enabled && plan?.excludedReason && (
            <span className="rounded border border-stone-700 bg-stone-800/80 px-1 py-px text-[9px] text-stone-400 shrink-0">
              {plan.excludedReason}
            </span>
          )}
        </div>
        {!compact &&
          (modifier.modName ||
            modifier.rollMin !== null ||
            modifier.rollPercentile !== null ||
            modifier.tags.length > 0) && (
            <div className="mt-0.5 flex flex-wrap items-center gap-2 text-[10px] text-stone-400">
              {modifier.modName && (
                <span className="text-stone-300">&ldquo;{modifier.modName}&rdquo;</span>
              )}
              {modifier.rollMin !== null && modifier.rollMax !== null && (
                <span className="font-mono text-stone-400">
                  [{modifier.rollMin}–{modifier.rollMax}]
                </span>
              )}
              {modifier.rollPercentile !== null && (
                <span
                  className={`font-mono ${
                    modifier.isOverRolled
                      ? "text-rose-300 font-bold"
                      : modifier.rollPercentile >= 0.8
                      ? "text-emerald-300"
                      : "text-stone-400"
                  }`}
                >
                  {Math.round(modifier.rollPercentile * 100)}% roll
                </span>
              )}
              {modifier.tags.slice(0, 3).map((tag) => (
                <span key={tag} className="rounded bg-stone-800/80 px-1 py-px text-stone-400">
                  {tag}
                </span>
              ))}
            </div>
          )}
      </div>

      {canFilter && modifier.primaryValue !== null && (
        <div className="flex items-center gap-1 shrink-0">
          <span className="text-[10px] text-stone-500">min</span>
          <input
            type="number"
            step="any"
            value={selection.min}
            onChange={(e) => onChange({ ...selection, min: e.target.value })}
            className="w-14 rounded border border-stone-700 bg-stone-950 px-1.5 py-0.5 text-right font-mono text-xs text-stone-100 focus:border-amber-500 focus:outline-none"
          />
        </div>
      )}

      {canFilter && modifier.primaryValue === null && selection.enabled && (
        <span className="shrink-0 rounded border border-amber-500/35 bg-amber-950/60 px-1.5 py-0.5 font-mono text-[10px] text-amber-300/80">
          exact
        </span>
      )}
    </div>
  );
}
