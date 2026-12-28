import { AlertTriangle, CheckCircle2, Info, ShieldAlert } from "lucide-react";
import type { IlvlBreakpointReport } from "../../../core/types";

interface Props {
  report: IlvlBreakpointReport;
}

export function IlvlBreakpointsCard({ report }: Props) {
  const isReady = report.verdict === "endgame_ready";
  const isPartial = report.verdict === "partial_t1";
  const isUnsupported = report.verdict === "unsupported_pool";

  const containerStyle = isUnsupported
    ? "border-stone-700/70 bg-stone-900/50"
    : isReady
    ? "border-emerald-500/30 bg-emerald-950/20"
    : isPartial
    ? "border-amber-500/35 bg-amber-950/20"
    : "border-rose-500/40 bg-rose-950/25";

  const titleStyle = isUnsupported
    ? "text-stone-200"
    : isReady
    ? "text-emerald-300"
    : isPartial
    ? "text-amber-300"
    : "text-rose-300";

  return (
    <div className={`rounded-xl border p-3.5 space-y-2 ${containerStyle}`}>
      <div className="flex items-start justify-between gap-2">
        <div className="flex items-start gap-2">
          {isUnsupported ? (
            <Info className="mt-0.5 h-4 w-4 shrink-0 text-stone-400" />
          ) : isReady ? (
            <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
          ) : isPartial ? (
            <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0 text-amber-400" />
          ) : (
            <ShieldAlert className="mt-0.5 h-4 w-4 shrink-0 text-rose-400" />
          )}
          <div>
            <h3 className={`text-xs font-bold ${titleStyle}`}>{report.headline}</h3>
            <p className="mt-0.5 text-[11px] leading-relaxed text-stone-300">{report.detail}</p>
          </div>
        </div>
        {!isUnsupported && (
          <span className="shrink-0 rounded bg-stone-950/70 px-2 py-0.5 font-mono text-[10px] font-semibold text-stone-300">
            {report.unlockedT1Count}/{report.totalT1Count} T1s
          </span>
        )}
      </div>

      {report.missedT1Mods.length > 0 && (
        <div className="space-y-1 border-t border-stone-800/70 pt-2">
          <div className="text-[10px] font-bold uppercase tracking-wider text-stone-400">
            Locked T1 Breakpoints (Needs iLvl {report.recommendedEndgameIlvl}+)
          </div>
          <div className="grid grid-cols-1 gap-1">
            {report.missedT1Mods.map((m) => (
              <div
                key={m.modGroupId}
                className="flex items-center justify-between gap-2 rounded-md bg-stone-950/60 px-2 py-1 text-[11px]"
              >
                <div className="flex items-center gap-1.5 min-w-0">
                  <span
                    className={`rounded px-1 py-0.5 text-[9px] font-bold uppercase ${
                      m.side === "prefix"
                        ? "bg-sky-500/15 text-sky-300"
                        : "bg-violet-500/15 text-violet-300"
                    }`}
                  >
                    {m.side === "prefix" ? "P" : "S"}
                  </span>
                  <span className="truncate font-medium text-stone-200">{m.modLabel}</span>
                  <span className="hidden sm:inline font-mono text-[10px] text-amber-200/80">
                    ({m.rollRange})
                  </span>
                </div>
                <span className="shrink-0 font-mono text-[10px] text-rose-300">
                  iLvl {m.requiredIlvl} (+{m.missingLevels})
                </span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
