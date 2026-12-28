import { Gem, AlertTriangle, Sparkles } from "lucide-react";
import type { BasePotentialReport } from "../../../core/types";

interface Props {
  report: BasePotentialReport;
  compact?: boolean;
}

export function BasePotentialCard({ report, compact = false }: Props) {
  const isWarning = report.tier === "corruptedBaseWarning";
  const isChase = report.tier === "chaseChanceBase" || report.tier === "exceptionalBase";

  const borderCls = isWarning
    ? "border-rose-500/40 bg-rose-950/25"
    : isChase
    ? "border-amber-400/50 bg-amber-950/25"
    : "border-sky-500/35 bg-sky-950/20";

  const badgeCls = isWarning
    ? "bg-rose-950 text-rose-300 border-rose-500/40"
    : isChase
    ? "bg-amber-500/20 text-amber-200 border-amber-400/40"
    : "bg-sky-950 text-sky-200 border-sky-500/40";

  return (
    <div className={`rounded-xl border ${borderCls} ${compact ? "p-2.5" : "p-3.5"} space-y-2`}>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-1.5">
          {isWarning ? (
            <AlertTriangle className="h-3.5 w-3.5 text-rose-400 shrink-0" />
          ) : isChase ? (
            <Sparkles className="h-3.5 w-3.5 text-amber-400 shrink-0" />
          ) : (
            <Gem className="h-3.5 w-3.5 text-sky-400 shrink-0" />
          )}
          <span className={`rounded-full border px-2 py-0.5 text-[10px] font-bold uppercase tracking-wide ${badgeCls}`}>
            {report.badge}
          </span>
        </div>

        <span className="font-mono text-[10px] text-stone-400">
          Base Score {report.score}/100
        </span>
      </div>

      {report.highlights.length > 0 && (
        <ul className="space-y-1 text-[11px] text-stone-200">
          {report.highlights.map((h, i) => (
            <li key={i} className="flex items-start gap-1.5">
              <span className="mt-1 h-1 w-1 rounded-full bg-amber-400 shrink-0" />
              <span>{h}</span>
            </li>
          ))}
        </ul>
      )}

      {!compact && report.craftingTips.length > 0 && (
        <div className="border-t border-white/10 pt-2 space-y-1 text-[10px] text-stone-400">
          {report.craftingTips.map((tip, i) => (
            <p key={i}>{tip}</p>
          ))}
        </div>
      )}
    </div>
  );
}
