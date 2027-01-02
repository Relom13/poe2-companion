import {
  AlertTriangle,
  CheckCircle2,
  FlaskConical,
  Scale,
  ShieldCheck,
  Sparkles,
  Wand2,
} from "lucide-react";
import type { StarterUpgradeReport, StarterUpgradeVerdict } from "../../../core/types";

interface Props {
  report: StarterUpgradeReport;
  onSimulateOption?: (actionId: string, essenceName?: string | null) => void;
}

function stageLabel(stage: string): string {
  switch (stage) {
    case "magic_0mod":
      return "0-Mod Magic";
    case "magic_1mod":
      return "1-Mod Magic";
    case "magic_2mod":
      return "2-Mod Magic";
    case "rare_2mod":
      return "2-Mod Rare";
    default:
      return "Starter Craft";
  }
}

function verdictTheme(verdict: StarterUpgradeVerdict): {
  cardBorder: string;
  badgeCls: string;
  icon: "preserve" | "wipe" | "essence" | "warn";
} {
  switch (verdict) {
    case "greaterEssenceKeep":
      return {
        cardBorder: "border-indigo-500/45 from-indigo-950/35 to-stone-950/80",
        badgeCls: "border-indigo-400/50 bg-indigo-500/20 text-indigo-200",
        icon: "essence",
      };
    case "regalKeep":
    case "upgradedRegalKeep":
    case "augmentFirst":
    case "rareExaltContinue":
      return {
        cardBorder: "border-emerald-500/45 from-emerald-950/30 to-stone-950/80",
        badgeCls: "border-emerald-400/50 bg-emerald-500/20 text-emerald-200",
        icon: "preserve",
      };
    case "alchemyWipe":
      return {
        cardBorder: "border-amber-500/45 from-amber-950/35 to-stone-950/80",
        badgeCls: "border-amber-400/50 bg-amber-500/20 text-amber-200",
        icon: "wipe",
      };
    case "rareCleanThenSlam":
    case "rareChaosOrFreshBase":
      return {
        cardBorder: "border-rose-500/45 from-rose-950/30 to-stone-950/80",
        badgeCls: "border-rose-400/50 bg-rose-500/20 text-rose-200",
        icon: "warn",
      };
  }
}

function roleBadgeCls(role: string): string {
  switch (role) {
    case "anchor":
      return "border-emerald-400/45 bg-emerald-500/20 text-emerald-200";
    case "strong":
      return "border-sky-400/45 bg-sky-500/20 text-sky-200";
    case "usable":
      return "border-stone-600 bg-stone-800 text-stone-300";
    default:
      return "border-rose-400/45 bg-rose-500/20 text-rose-200";
  }
}

export function TwoModDecisionCard({ report, onSimulateOption }: Props) {
  const theme = verdictTheme(report.verdict);

  return (
    <div
      className={`rounded-xl border bg-gradient-to-b p-3.5 space-y-3 ${theme.cardBorder}`}
    >
      {/* Top Header & Verdict Pill */}
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-1.5">
          <Scale className="h-3.5 w-3.5 text-amber-300 shrink-0" />
          <span className="text-[10px] font-bold uppercase tracking-wider text-stone-300">
            Regal vs. Alchemy · 2-Mod Evaluator
          </span>
          <span className="rounded border border-stone-700 bg-stone-900/90 px-1.5 py-0.5 font-mono text-[9px] font-bold uppercase text-stone-200">
            {stageLabel(report.itemStage)}
          </span>
        </div>

        <span className="rounded-full border border-stone-700/80 bg-stone-950/90 px-2 py-0.5 font-mono text-[10px] text-stone-300">
          Retention{" "}
          <strong
            className={
              report.retentionScore >= 70
                ? "text-emerald-300"
                : report.retentionScore >= 48
                ? "text-amber-300"
                : "text-rose-300"
            }
          >
            {report.retentionScore}/100
          </strong>
        </span>
      </div>

      {/* Primary Decision Banner */}
      <div className="rounded-lg border border-white/10 bg-stone-950/75 p-2.5 space-y-1.5">
        <div className="flex flex-wrap items-center gap-1.5">
          {theme.icon === "preserve" && (
            <ShieldCheck className="h-4 w-4 text-emerald-400 shrink-0" />
          )}
          {theme.icon === "essence" && (
            <Wand2 className="h-4 w-4 text-indigo-300 shrink-0" />
          )}
          {theme.icon === "wipe" && (
            <Sparkles className="h-4 w-4 text-amber-300 shrink-0" />
          )}
          {theme.icon === "warn" && (
            <AlertTriangle className="h-4 w-4 text-rose-400 shrink-0" />
          )}
          <span
            className={`rounded-full border px-2 py-0.5 text-[10px] font-bold uppercase tracking-wide ${theme.badgeCls}`}
          >
            {report.badge}
          </span>
        </div>

        <div className="text-xs font-bold text-stone-100">{report.headline}</div>
        <p className="text-[11px] leading-relaxed text-stone-300">{report.rationale}</p>

        {/* Quick Probability & 4-Mod Cost Metrics */}
        <div className="flex flex-wrap items-center gap-2 pt-1 text-[10px]">
          <span className="rounded border border-stone-800 bg-stone-900/90 px-2 py-0.5 font-mono text-stone-300">
            Next Slam T1–T3 Hit:{" "}
            <strong className="text-emerald-300">{report.slamGoodModPct.toFixed(1)}%</strong>
          </span>
          {report.alchemyMatchOrBeatPct != null && (
            <span className="rounded border border-stone-800 bg-stone-900/90 px-2 py-0.5 font-mono text-stone-300">
              Alchemy Match/Beat Odds:{" "}
              <strong
                className={
                  report.alchemyMatchOrBeatPct >= 35
                    ? "text-amber-300"
                    : "text-rose-300"
                }
              >
                {report.alchemyMatchOrBeatPct.toFixed(1)}%
              </strong>
            </span>
          )}
        </div>

        {report.fourModCostComparison && (
          <div className="text-[10px] font-mono text-amber-200/90 pt-0.5">
            {report.fourModCostComparison}
          </div>
        )}
      </div>

      {/* Evaluated Current Modifiers */}
      {report.evaluatedMods.length > 0 && (
        <div className="space-y-1">
          <div className="text-[10px] font-bold uppercase tracking-wider text-stone-400">
            Evaluated Lines ({report.evaluatedMods.length})
          </div>
          <div className="space-y-1">
            {report.evaluatedMods.map((m) => (
              <div
                key={m.modId}
                title={m.note}
                className="flex items-center justify-between gap-2 rounded-lg border border-stone-800/80 bg-stone-950/60 px-2.5 py-1.5 text-[11px]"
              >
                <div className="flex min-w-0 items-center gap-1.5">
                  {m.side && (
                    <span
                      className={`rounded px-1 py-0.5 text-[9px] font-bold uppercase shrink-0 ${
                        m.side === "prefix"
                          ? "bg-sky-500/15 text-sky-300"
                          : "bg-violet-500/15 text-violet-300"
                      }`}
                    >
                      {m.side === "prefix" ? "P" : "S"}
                    </span>
                  )}
                  {m.tier != null && (
                    <span className="rounded bg-stone-800 px-1 py-0.5 font-mono text-[9px] font-bold text-stone-200 shrink-0">
                      T{m.tier}
                    </span>
                  )}
                  <span className="truncate text-stone-200">{m.text}</span>
                </div>
                <div className="flex items-center gap-1.5 shrink-0">
                  <span
                    className={`rounded border px-1.5 py-0.5 text-[9px] font-bold uppercase ${roleBadgeCls(
                      m.role
                    )}`}
                  >
                    {m.role}
                  </span>
                  <span className="font-mono text-[10px] text-stone-400">
                    {m.qualityScore}
                  </span>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Ranked Upgrade Options Comparison */}
      <div className="space-y-1.5">
        <div className="text-[10px] font-bold uppercase tracking-wider text-stone-400">
          Option Comparison
        </div>
        <div className="space-y-1.5">
          {report.options.map((opt) => (
            <div
              key={opt.id}
              className={`rounded-lg border px-2.5 py-2 space-y-1 ${
                opt.recommended
                  ? "border-amber-400/50 bg-amber-950/25"
                  : "border-stone-800/90 bg-stone-950/55"
              }`}
            >
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex min-w-0 flex-wrap items-center gap-1.5">
                  {opt.recommended && (
                    <span className="inline-flex items-center gap-0.5 rounded bg-amber-500/25 px-1.5 py-0.5 text-[9px] font-bold uppercase text-amber-200">
                      <CheckCircle2 className="h-2.5 w-2.5" />
                      Best
                    </span>
                  )}
                  <span className="text-[11px] font-bold text-stone-100">
                    {opt.label}
                  </span>
                </div>

                <div className="flex items-center gap-1.5 shrink-0">
                  <span className="rounded bg-stone-900 px-1.5 py-0.5 font-mono text-[10px] font-semibold text-amber-300">
                    {opt.costLabel}
                  </span>
                  <span
                    title="Strong outcome / T1–T3 hit probability"
                    className="rounded bg-stone-900 px-1.5 py-0.5 font-mono text-[10px] text-emerald-300"
                  >
                    {opt.goodOutcomeChancePct.toFixed(1)}%
                  </span>
                  {opt.simActionId && onSimulateOption && (
                    <button
                      type="button"
                      onClick={() =>
                        onSimulateOption(opt.simActionId!, opt.simEssenceName)
                      }
                      title="Test this step on a virtual copy in the Simulator"
                      className="inline-flex items-center gap-1 rounded border border-indigo-400/45 bg-indigo-500/20 px-1.5 py-0.5 text-[10px] font-semibold text-indigo-200 hover:bg-indigo-500/30 transition-colors cursor-pointer"
                    >
                      <FlaskConical className="h-2.5 w-2.5" />
                      <span>Test</span>
                    </button>
                  )}
                </div>
              </div>

              <div className="text-[10px] font-medium text-sky-200/90">
                → {opt.resultingState}
              </div>
              <div className="text-[10px] leading-snug text-stone-400">
                <span className="text-emerald-300/90">+ {opt.pros}</span>{" "}
                <span className="text-stone-500">·</span>{" "}
                <span className="text-amber-200/80">! {opt.riskOrTradeoff}</span>
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
