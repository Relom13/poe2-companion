import { Hammer, Sparkles, Lock, Wand2, Layers } from "lucide-react";
import type {
  CraftActionTier,
  CraftPotentialReport,
  CraftSignalKind,
  PolishRoiComparison,
} from "../../../core/types";

function actionTierBadge(tier: CraftActionTier): { label: string; cls: string } {
  switch (tier) {
    case "doItYourselfCheap":
      return {
        label: "DIY Cheap",
        cls: "border-emerald-500/45 bg-emerald-950/70 text-emerald-200",
      };
    case "sellAsCraftingBase":
      return {
        label: "Sell Base",
        cls: "border-amber-500/45 bg-amber-950/70 text-amber-200",
      };
    case "highBudgetOmenCraft":
      return {
        label: "High-Cost Omen · Sell Base",
        cls: "border-purple-500/45 bg-purple-950/70 text-purple-200",
      };
  }
}

interface Props {
  report: CraftPotentialReport;
  polishRoi?: PolishRoiComparison | null;
  checkingPolishRoi?: boolean;
  onComparePolishRoi?: () => void;
  onApplyPreset?: (action: string) => void;
  disabled?: boolean;
  compact?: boolean;
}

function signalIcon(kind: CraftSignalKind) {
  switch (kind) {
    case "finishBeforeSelling":
      return <Hammer className="h-3.5 w-3.5 text-emerald-400 shrink-0" />;
    case "fracturedCoreBase":
      return <Lock className="h-3.5 w-3.5 text-yellow-300 shrink-0" />;
    case "sinistralOmenTarget":
    case "dextralOmenTarget":
      return <Layers className="h-3.5 w-3.5 text-purple-300 shrink-0" />;
    case "greaterEssenceMagic":
      return <Wand2 className="h-3.5 w-3.5 text-sky-300 shrink-0" />;
    default:
      return <Sparkles className="h-3.5 w-3.5 text-amber-300 shrink-0" />;
  }
}

function presetLabel(action: string): string {
  switch (action) {
    case "finished_stats":
      return "Check Finished Price (+20% Q + Runes)";
    case "fractured_only":
      return "Check Fractured Base Price";
    case "prefixes_only":
      return "Price Strong Prefixes";
    case "suffixes_only":
      return "Price Strong Suffixes";
    default:
      return "Apply Preset";
  }
}

export function CraftPotentialCard({
  report,
  polishRoi = null,
  checkingPolishRoi = false,
  onComparePolishRoi,
  onApplyPreset,
  disabled = false,
  compact = false,
}: Props) {
  if (!report.hasHiddenPotential) return null;

  return (
    <div
      className={`rounded-xl border border-emerald-500/40 bg-gradient-to-b from-emerald-950/25 to-stone-950/70 ${
        compact ? "p-2.5 space-y-2" : "p-3.5 space-y-2.5"
      }`}
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-1.5">
          <Sparkles className="h-3.5 w-3.5 text-emerald-300 shrink-0" />
          <span className="rounded-full border border-emerald-400/45 bg-emerald-950/80 px-2 py-0.5 text-[10px] font-bold uppercase tracking-wide text-emerald-200">
            Craft / Value-Unlock Potential
          </span>
        </div>
        <span className="font-mono text-[10px] text-emerald-300/90">
          Score {report.score}/100
        </span>
      </div>

      <div className="space-y-2">
        {report.signals.map((sig, i) => (
          <div
            key={`${sig.kind}-${i}`}
            className="rounded-lg border border-white/10 bg-stone-950/60 px-2.5 py-2 space-y-1"
          >
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex min-w-0 flex-wrap items-center gap-1.5">
                {signalIcon(sig.kind)}
                <span className="text-[11px] font-bold text-stone-100">{sig.badge}</span>
                {sig.actionTier && (
                  <span
                    className={`rounded-full border px-1.5 py-px text-[9px] font-bold uppercase ${
                      actionTierBadge(sig.actionTier).cls
                    }`}
                  >
                    {actionTierBadge(sig.actionTier).label}
                  </span>
                )}
                {sig.estimatedCostLabel && (
                  <span className="rounded-full border border-stone-600/60 bg-stone-900/90 px-1.5 py-px font-mono text-[9px] font-semibold text-amber-200">
                    Cost: {sig.estimatedCostLabel}
                  </span>
                )}
              </div>
              <div className="flex flex-wrap items-center gap-1.5 shrink-0">
                {sig.kind === "finishBeforeSelling" && onComparePolishRoi && (
                  <button
                    type="button"
                    onClick={onComparePolishRoi}
                    disabled={checkingPolishRoi || disabled}
                    className="rounded border border-sky-400/45 bg-sky-500/20 px-2 py-0.5 text-[10px] font-semibold text-sky-200 hover:bg-sky-500/30 disabled:opacity-50 transition-colors cursor-pointer shrink-0"
                  >
                    {checkingPolishRoi ? "Checking ROI..." : "Check Net ROI"}
                  </button>
                )}
                {sig.presetAction && onApplyPreset && (
                  <button
                    type="button"
                    onClick={() => onApplyPreset(sig.presetAction as string)}
                    className="rounded border border-emerald-400/45 bg-emerald-500/20 px-2 py-0.5 text-[10px] font-semibold text-emerald-200 hover:bg-emerald-500/30 transition-colors cursor-pointer shrink-0"
                  >
                    {compact ? presetLabel(sig.presetAction).replace(" (+20% Q + Runes)", "") : presetLabel(sig.presetAction)}
                  </button>
                )}
              </div>
            </div>

            <div className="text-[11px] font-medium text-emerald-200">{sig.headline}</div>
            {sig.kind === "finishBeforeSelling" && polishRoi && (
              <div
                className={`rounded border px-2 py-1 font-mono text-[10px] ${
                  polishRoi.worthPolishing
                    ? "border-emerald-500/40 bg-emerald-950/50 text-emerald-200"
                    : "border-stone-700 bg-stone-900/80 text-stone-300"
                }`}
              >
                {polishRoi.worthPolishing ? "Worth polishing: " : "Skip polish: "}
                {polishRoi.baseQuickSellLabel} → {polishRoi.finishedQuickSellLabel} −{" "}
                {polishRoi.polishCostLabel} ={" "}
                <span className="font-bold">{polishRoi.netProfitLabel}</span>
              </div>
            )}
            {sig.costNote && (
              <p className="text-[10px] font-medium text-amber-200/90 leading-snug">
                {sig.costNote}
              </p>
            )}
            {!compact && (
              <p className="text-[10px] leading-snug text-stone-400">{sig.detail}</p>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}
