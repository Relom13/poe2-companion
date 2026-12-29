import {
  AlertTriangle,
  CheckCircle2,
  Skull,
  Sparkles,
} from "lucide-react";

export interface HazardMatch {
  id: string;
  label: string;
  severity: "rip" | "caution" | "reward" | string;
  modText: string;
  reason: string;
}

export interface WaystoneSafetyReport {
  verdict: "safe" | "caution" | "rip" | string;
  ripCount: number;
  cautionCount: number;
  rewardCount: number;
  buildContext: string | null;
  matches: HazardMatch[];
}

interface WaystoneSafetyCardProps {
  report: WaystoneSafetyReport;
  compact?: boolean;
}

function getVerdictTheme(verdict: string) {
  switch (verdict.toLowerCase()) {
    case "rip":
      return {
        label: "RIP MODS DETECTED",
        container: "border-rose-500/50 bg-rose-950/30",
        badge: "border-rose-400/50 bg-rose-950/70 text-rose-200",
        dot: "bg-rose-400 shadow-[0_0_8px_rgba(251,113,133,0.85)]",
        Icon: Skull,
      };
    case "caution":
      return {
        label: "CAUTION",
        container: "border-amber-500/45 bg-amber-950/25",
        badge: "border-amber-400/50 bg-amber-950/70 text-amber-200",
        dot: "bg-amber-400 shadow-[0_0_8px_rgba(251,191,36,0.75)]",
        Icon: AlertTriangle,
      };
    default:
      return {
        label: "SAFE TO RUN",
        container: "border-emerald-500/45 bg-emerald-950/25",
        badge: "border-emerald-400/50 bg-emerald-950/70 text-emerald-200",
        dot: "bg-emerald-400 shadow-[0_0_8px_rgba(52,211,153,0.75)]",
        Icon: CheckCircle2,
      };
  }
}

function getMatchStyle(severity: string) {
  switch (severity.toLowerCase()) {
    case "rip":
      return {
        row: "border-rose-500/40 bg-rose-950/45 text-rose-100",
        pill: "bg-rose-500/25 text-rose-200 border-rose-400/40",
        tag: "RIP",
        Icon: Skull,
      };
    case "caution":
      return {
        row: "border-amber-500/35 bg-amber-950/35 text-amber-100",
        pill: "bg-amber-500/20 text-amber-200 border-amber-400/35",
        tag: "WARN",
        Icon: AlertTriangle,
      };
    default:
      return {
        row: "border-emerald-500/30 bg-emerald-950/30 text-emerald-100",
        pill: "bg-emerald-500/20 text-emerald-200 border-emerald-400/35",
        tag: "BUFF",
        Icon: Sparkles,
      };
  }
}

export function WaystoneSafetyCard({
  report,
  compact = false,
}: WaystoneSafetyCardProps) {
  const theme = getVerdictTheme(report.verdict);
  const VerdictIcon = theme.Icon;

  const sortedMatches = [...report.matches].sort((a, b) => {
    const rank = (s: string) =>
      s === "rip" ? 0 : s === "caution" ? 1 : 2;
    return rank(a.severity) - rank(b.severity);
  });

  return (
    <div
      className={`rounded-xl border ${theme.container} ${
        compact ? "p-2.5 space-y-2" : "p-3.5 space-y-2.5"
      }`}
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2 min-w-0">
          <span className={`h-2.5 w-2.5 shrink-0 rounded-full ${theme.dot}`} />
          <span
            className={`inline-flex items-center gap-1 font-extrabold uppercase tracking-wide ${
              compact ? "text-xs" : "text-sm"
            } text-stone-100`}
          >
            <VerdictIcon className="h-3.5 w-3.5 shrink-0" />
            <span>{theme.label}</span>
          </span>
        </div>

        <div className="flex flex-wrap items-center gap-1 font-mono text-[10px]">
          {report.ripCount > 0 && (
            <span className="rounded-full border border-rose-500/45 bg-rose-950/70 px-1.5 py-0.5 text-rose-200">
              {report.ripCount} RIP
            </span>
          )}
          {report.cautionCount > 0 && (
            <span className="rounded-full border border-amber-500/40 bg-amber-950/70 px-1.5 py-0.5 text-amber-200">
              {report.cautionCount} WARN
            </span>
          )}
          {report.rewardCount > 0 && (
            <span className="rounded-full border border-emerald-500/40 bg-emerald-950/70 px-1.5 py-0.5 text-emerald-200">
              {report.rewardCount} REWARD
            </span>
          )}
        </div>
      </div>

      {report.buildContext && (
        <p className="font-mono text-[10px] text-stone-300/85">
          Build context: {report.buildContext}
        </p>
      )}

      {sortedMatches.length > 0 && (
        <div className="space-y-1.5">
          {sortedMatches.map((m, idx) => {
            const style = getMatchStyle(m.severity);
            const RowIcon = style.Icon;
            return (
              <div
                key={`${m.id}-${idx}`}
                className={`rounded-lg border ${style.row} ${
                  compact ? "px-2 py-1.5" : "px-2.5 py-2"
                }`}
              >
                <div className="flex flex-wrap items-center justify-between gap-1.5">
                  <div className="flex items-center gap-1.5 min-w-0">
                    <RowIcon className="h-3 w-3 shrink-0 opacity-90" />
                    <span className="text-[11px] font-bold truncate">
                      {m.label}
                    </span>
                  </div>
                  <span
                    className={`rounded border px-1.5 py-px font-mono text-[9px] font-bold ${style.pill}`}
                  >
                    {style.tag}
                  </span>
                </div>
                <p className="mt-0.5 text-[10px] text-stone-200/90 leading-snug">
                  {m.modText}
                </p>
                {!compact && (
                  <p className="mt-0.5 text-[10px] text-stone-400 leading-snug">
                    {m.reason}
                  </p>
                )}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
