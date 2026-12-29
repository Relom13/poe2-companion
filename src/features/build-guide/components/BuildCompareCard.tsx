import {
  AlertTriangle,
  ArrowDownRight,
  ArrowUpRight,
  Minus,
  ShieldAlert,
} from "lucide-react";

export interface StatDelta {
  label: string;
  current: number;
  candidate: number;
  delta: number;
  unit: string;
  isPositive: boolean;
}

export interface SlotComparison {
  slotName: string;
  equippedName: string;
  equippedBase: string;
  equippedRarity: string;
  verdict: "upgrade" | "sidegrade" | "downgrade" | string;
  deltas: StatDelta[];
  warnings: string[];
}

export interface BuildUpgradeReport {
  buildTitle: string;
  buildClass: string;
  comparisons: SlotComparison[];
  requirementWarnings: string[];
}

interface BuildCompareCardProps {
  report: BuildUpgradeReport;
  compact?: boolean;
}

function verdictStyle(verdict: string) {
  switch (verdict.toLowerCase()) {
    case "upgrade":
      return {
        label: "UPGRADE",
        badge:
          "border-emerald-500/50 bg-emerald-950/60 text-emerald-200",
        border: "border-emerald-500/35 bg-emerald-950/20",
        Icon: ArrowUpRight,
      };
    case "downgrade":
      return {
        label: "DOWNGRADE",
        badge: "border-rose-500/50 bg-rose-950/60 text-rose-200",
        border: "border-rose-500/35 bg-rose-950/20",
        Icon: ArrowDownRight,
      };
    default:
      return {
        label: "SIDEGRADE",
        badge: "border-amber-500/45 bg-amber-950/50 text-amber-200",
        border: "border-stone-700/80 bg-stone-900/70",
        Icon: Minus,
      };
  }
}

function formatDeltaValue(value: number, unit: string): string {
  const rounded = Number.isInteger(value) ? value.toString() : value.toFixed(1);
  const sign = value > 0 ? "+" : "";
  return `${sign}${rounded}${unit}`;
}

function formatStatValue(value: number, unit: string): string {
  const rounded = Number.isInteger(value) ? value.toString() : value.toFixed(1);
  return `${rounded}${unit}`;
}

export function BuildCompareCard({
  report,
  compact = false,
}: BuildCompareCardProps) {
  if (!report.comparisons.length && !report.requirementWarnings.length) {
    return null;
  }

  return (
    <div
      className={`rounded-xl border border-stone-800 bg-stone-900/80 ${
        compact ? "p-2.5 space-y-2" : "p-3.5 space-y-2.5"
      }`}
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="min-w-0">
          <p className="text-[11px] font-bold uppercase tracking-wider text-amber-300">
            Build Upgrade Check
          </p>
          <p className="truncate text-[10px] text-stone-400">
            {report.buildTitle}
            {report.buildClass ? ` · ${report.buildClass}` : ""}
          </p>
        </div>
      </div>

      {report.requirementWarnings.length > 0 && (
        <div className="space-y-1">
          {report.requirementWarnings.map((warn, idx) => (
            <div
              key={`${warn}-${idx}`}
              className="flex items-center gap-1.5 rounded-lg border border-amber-500/40 bg-amber-950/40 px-2 py-1 text-[10px] font-medium text-amber-200"
            >
              <AlertTriangle className="h-3 w-3 shrink-0 text-amber-400" />
              <span>{warn}</span>
            </div>
          ))}
        </div>
      )}

      <div className="space-y-2">
        {report.comparisons.map((cmp) => {
          const style = verdictStyle(cmp.verdict);
          const VerdictIcon = style.Icon;

          return (
            <div
              key={`${cmp.slotName}-${cmp.equippedName}`}
              className={`rounded-lg border ${style.border} ${
                compact ? "p-2 space-y-1.5" : "p-2.5 space-y-2"
              }`}
            >
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="min-w-0">
                  <span className="text-[10px] font-semibold uppercase tracking-wide text-stone-400">
                    vs {cmp.slotName}
                  </span>
                  <p className="truncate text-xs font-semibold text-stone-100">
                    {cmp.equippedName}
                    {cmp.equippedBase && cmp.equippedBase !== cmp.equippedName
                      ? ` (${cmp.equippedBase})`
                      : ""}
                  </p>
                </div>
                <span
                  className={`inline-flex shrink-0 items-center gap-1 rounded-full border px-2 py-0.5 font-mono text-[10px] font-bold ${style.badge}`}
                >
                  <VerdictIcon className="h-3 w-3" />
                  <span>{style.label}</span>
                </span>
              </div>

              {cmp.deltas.length > 0 ? (
                <div
                  className={`flex flex-wrap gap-1.5 ${
                    compact ? "text-[10px]" : "text-[11px]"
                  }`}
                >
                  {cmp.deltas.map((d) => (
                    <span
                      key={d.label}
                      title={`${formatStatValue(d.current, d.unit)} → ${formatStatValue(
                        d.candidate,
                        d.unit
                      )}`}
                      className={`inline-flex items-center gap-1 rounded-md border px-1.5 py-0.5 font-mono ${
                        d.isPositive
                          ? "border-emerald-500/35 bg-emerald-950/50 text-emerald-200"
                          : "border-rose-500/35 bg-rose-950/50 text-rose-200"
                      }`}
                    >
                      <span className="text-stone-300/90 font-sans text-[10px]">
                        {d.label}
                      </span>
                      <span className="font-bold">
                        {formatDeltaValue(d.delta, d.unit)}
                      </span>
                    </span>
                  ))}
                </div>
              ) : (
                <p className="text-[10px] text-stone-400">
                  No direct numeric deltas in tracked stats.
                </p>
              )}

              {cmp.warnings.length > 0 && (
                <div className="space-y-1 pt-0.5">
                  {cmp.warnings.map((w, idx) => (
                    <div
                      key={`${w}-${idx}`}
                      className="flex items-center gap-1.5 rounded-md border border-rose-500/40 bg-rose-950/45 px-2 py-1 text-[10px] font-medium text-rose-200"
                    >
                      <ShieldAlert className="h-3 w-3 shrink-0 text-rose-400" />
                      <span>{w}</span>
                    </div>
                  ))}
                </div>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}
