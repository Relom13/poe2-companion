import { Hammer, Sparkles, Trash2, Zap } from "lucide-react";
import type {
  EconomyPriceHint,
  ParsedItem,
  PolishRoiComparison,
  TradeSearchResponse,
} from "../../../core/types";

interface QuickVerdictBannerProps {
  item: ParsedItem;
  tradeResult: TradeSearchResponse | null;
  economyHint: EconomyPriceHint | null;
  minSellValueExalted: number;
  searching: boolean;
  rateLimitOpen?: boolean;
  polishRoi?: PolishRoiComparison | null;
  checkingPolishRoi?: boolean;
  onAutoPrice: () => void;
  onApplyCraftPreset?: (action: string) => void;
  onComparePolishRoi?: () => void;
  compact?: boolean;
}

export function QuickVerdictBanner({
  item,
  tradeResult,
  economyHint,
  minSellValueExalted,
  searching,
  rateLimitOpen = false,
  polishRoi = null,
  checkingPolishRoi = false,
  onAutoPrice,
  onApplyCraftPreset,
  onComparePolishRoi,
  compact = false,
}: QuickVerdictBannerProps) {
  const threshold = Math.max(0, minSellValueExalted || 0);
  const padCls = compact ? "px-2.5 py-2" : "px-3.5 py-2.5";

  // Priority 0: Computed Net Polish Profit ROI comparison (highest priority)
  if (polishRoi) {
    if (polishRoi.worthPolishing) {
      return (
        <div
          className={`rounded-xl border border-emerald-400/60 bg-emerald-950/40 ${padCls} space-y-1`}
        >
          <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
            <div className="flex items-center gap-2 min-w-0">
              <span className="h-2.5 w-2.5 shrink-0 rounded-full bg-emerald-400 shadow-[0_0_8px_rgba(52,211,153,0.9)]" />
              <span
                className={`font-extrabold uppercase tracking-tight text-emerald-200 ${
                  compact ? "text-xs" : "text-sm"
                }`}
              >
                POLISH &amp; LIST @ {polishRoi.finishedQuickSellLabel} (+
                {polishRoi.netProfitLabel.replace(/^\+/, "")} NET)
              </span>
            </div>
          </div>
          <p className="font-mono text-[10px] text-emerald-100/80">
            As-is Quick Sell: {polishRoi.baseQuickSellLabel} · Live Polish Cost:{" "}
            {polishRoi.polishCostLabel}
          </p>
        </div>
      );
    }

    return (
      <div
        className={`rounded-xl border border-amber-500/35 bg-stone-900/80 ${padCls} space-y-1`}
      >
        <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
          <div className="flex items-center gap-2 min-w-0">
            <span className="h-2.5 w-2.5 shrink-0 rounded-full bg-stone-300 shadow-[0_0_6px_rgba(214,211,209,0.5)]" />
            <span
              className={`font-bold uppercase tracking-tight text-stone-100 ${
                compact ? "text-xs" : "text-sm"
              }`}
            >
              SKIP POLISH → LIST AS-IS @ {polishRoi.baseQuickSellLabel}
            </span>
          </div>
        </div>
        <p className="font-mono text-[10px] text-stone-400">
          Finished: {polishRoi.finishedQuickSellLabel} · Cost:{" "}
          {polishRoi.polishCostLabel} (Net gain {polishRoi.netProfitLabel} not
          worth effort)
        </p>
      </div>
    );
  }

  // Priority 1: Live Trade2 price estimate is available
  if (tradeResult?.priceEstimate) {
    const est = tradeResult.priceEstimate;
    const qs = est.quickSellExalted;
    const hasFinishReminder = Boolean(
      item.valuation?.craftPotential?.signals.some(
        (s) => s.kind === "finishBeforeSelling"
      )
    );

    if (threshold > 0 && qs < threshold && est.recommendedExalted < threshold) {
      return (
        <div
          className={`rounded-xl border border-rose-500/40 bg-rose-950/30 ${padCls} space-y-1`}
        >
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-1.5 min-w-0">
              <span className="h-2.5 w-2.5 shrink-0 rounded-full bg-rose-400 shadow-[0_0_8px_rgba(251,113,133,0.75)]" />
              <span
                className={`font-bold uppercase tracking-wide text-rose-200 ${
                  compact ? "text-xs" : "text-sm"
                }`}
              >
                BELOW MIN ({threshold} Ex) → VENDOR / SKIP
              </span>
            </div>
            <span className="font-mono text-[11px] text-stone-300">
              Quick Sell: {est.quickSellLabel} · Fair: {est.recommendedLabel}
            </span>
          </div>
          {hasFinishReminder && (
            <div className="inline-flex items-center gap-1 rounded-full border border-amber-500/35 bg-amber-950/40 px-2 py-0.5 text-[10px] font-medium text-amber-200">
              <Hammer className="h-2.5 w-2.5" />
              <span>Tip: Polish +20% Q + Runes before listing</span>
            </div>
          )}
        </div>
      );
    }

    return (
      <div
        className={`rounded-xl border border-emerald-500/50 bg-emerald-950/35 ${padCls} space-y-1`}
      >
        <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
          <div className="flex items-center gap-2 min-w-0">
            <span className="h-2.5 w-2.5 shrink-0 rounded-full bg-emerald-400 shadow-[0_0_8px_rgba(52,211,153,0.85)]" />
            <span
              className={`font-mono font-extrabold tracking-tight text-emerald-200 ${
                compact ? "text-base" : "text-xl"
              }`}
            >
              QUICK SELL: {est.quickSellLabel}
            </span>
          </div>
          <span className="font-mono text-[11px] font-semibold text-stone-200">
            Fair Market: {est.recommendedLabel} · {est.confidence.toUpperCase()}
          </span>
        </div>
        {hasFinishReminder && (
          <div className="inline-flex items-center gap-1 rounded-full border border-amber-500/35 bg-amber-950/40 px-2 py-0.5 text-[10px] font-medium text-amber-200">
            <Hammer className="h-2.5 w-2.5" />
            <span>Tip: Polish +20% Q + Runes before listing</span>
          </div>
        )}
      </div>
    );
  }

  // Priority 2: Instant 0-query economy snapshot price
  if (economyHint) {
    const stackCount = item.stackSize
      ? Math.max(1, Number.parseInt(item.stackSize, 10) || 1)
      : 1;
    const totalEx = economyHint.unitExalted * stackCount;
    const hasUniqueJackpot =
      item.rarity === "unique" &&
      Boolean(item.valuation?.corruptionPotential?.alreadyHitJackpots?.length);
    const isVariantUnique = item.valuation?.archetype === "uniqueVariant";

    if (hasUniqueJackpot) {
      return (
        <div
          className={`flex flex-wrap items-center justify-between gap-2 rounded-xl border border-purple-500/50 bg-purple-950/35 ${padCls}`}
        >
          <div className="min-w-0">
            <div className="flex items-center gap-1.5">
              <span className="h-2.5 w-2.5 shrink-0 rounded-full bg-purple-400 shadow-[0_0_8px_rgba(192,132,252,0.85)]" />
              <span
                className={`font-bold uppercase tracking-wide text-purple-200 ${
                  compact ? "text-xs" : "text-sm"
                }`}
              >
                VAAL JACKPOT UNIQUE — CLICK AUTO-PRICE
              </span>
            </div>
            <p className="mt-0.5 text-[10px] text-purple-200/80">
              Snapshot floor ({economyHint.unitLabel}) is only for clean copies.
            </p>
          </div>
          <button
            type="button"
            onClick={onAutoPrice}
            disabled={searching || rateLimitOpen}
            className="inline-flex shrink-0 items-center gap-1 rounded-lg bg-purple-500 px-2.5 py-1.5 text-[11px] font-bold text-stone-950 hover:bg-purple-400 disabled:opacity-50 transition-colors cursor-pointer"
          >
            <Zap className="h-3 w-3" />
            <span>{searching ? "Pricing..." : "Auto-Price"}</span>
          </button>
        </div>
      );
    }

    if (isVariantUnique) {
      return (
        <div
          className={`flex flex-wrap items-center justify-between gap-2 rounded-xl border border-purple-500/50 bg-purple-950/35 ${padCls}`}
        >
          <div className="min-w-0">
            <div className="flex items-center gap-1.5">
              <span className="h-2.5 w-2.5 shrink-0 rounded-full bg-purple-400 shadow-[0_0_8px_rgba(192,132,252,0.85)]" />
              <span
                className={`font-bold uppercase tracking-wide text-purple-200 ${
                  compact ? "text-xs" : "text-sm"
                }`}
              >
                BOSS VARIANT UNIQUE — CLICK AUTO-PRICE
              </span>
            </div>
            <p className="mt-0.5 text-[10px] text-purple-200/80">
              Value swings 10×–100× by rolled variant mods (snapshot floor {economyHint.unitLabel} reflects worst roll only).
            </p>
          </div>
          <button
            type="button"
            onClick={onAutoPrice}
            disabled={searching || rateLimitOpen}
            className="inline-flex shrink-0 items-center gap-1 rounded-lg bg-purple-500 px-2.5 py-1.5 text-[11px] font-bold text-stone-950 hover:bg-purple-400 disabled:opacity-50 transition-colors cursor-pointer"
          >
            <Zap className="h-3 w-3" />
            <span>{searching ? "Pricing..." : "Auto-Price"}</span>
          </button>
        </div>
      );
    }

    if (
      threshold > 0 &&
      totalEx < threshold &&
      item.rarity !== "currency"
    ) {
      return (
        <div
          className={`flex flex-wrap items-center justify-between gap-2 rounded-xl border border-rose-500/40 bg-rose-950/30 ${padCls}`}
        >
          <div className="flex items-center gap-1.5 min-w-0">
            <span className="h-2.5 w-2.5 shrink-0 rounded-full bg-rose-400" />
            <span
              className={`font-bold uppercase tracking-wide text-rose-200 ${
                compact ? "text-xs" : "text-sm"
              }`}
            >
              LOW FLOOR ({economyHint.unitLabel}) → VENDOR / CHANCE SHARD
            </span>
          </div>
          <span className="rounded-full border border-stone-700 bg-stone-900 px-2 py-0.5 font-mono text-[10px] text-stone-400">
            {economyHint.source}
          </span>
        </div>
      );
    }

    return (
      <div
        className={`flex flex-wrap items-center justify-between gap-2 rounded-xl border border-emerald-500/45 bg-emerald-950/30 ${padCls}`}
      >
        <div className="flex flex-wrap items-center gap-2 min-w-0">
          <span className="h-2.5 w-2.5 shrink-0 rounded-full bg-emerald-400 shadow-[0_0_8px_rgba(52,211,153,0.8)]" />
          <span
            className={`font-mono font-extrabold text-emerald-200 ${
              compact ? "text-sm" : "text-lg"
            }`}
          >
            INSTANT PRICE: {economyHint.unitLabel}
          </span>
          {stackCount > 1 && (
            <span className="font-mono text-[11px] font-semibold text-emerald-300/90">
              Stack ({stackCount}×): ~{totalEx.toFixed(1)} Ex
            </span>
          )}
        </div>
        <span className="shrink-0 rounded-full border border-emerald-500/35 bg-emerald-950/70 px-2 py-0.5 font-mono text-[10px] text-emerald-300">
          {economyHint.source} · 0 queries
        </span>
      </div>
    );
  }

  // Priority 3: 0ms Offline Triage immediately on Ctrl+C / Ctrl+Alt+C
  const verdict = item.valuation?.triageVerdict;
  const score = item.valuation?.offlineScore;
  const label = item.valuation?.triageLabel;
  const detail = item.valuation?.triageDetail;

  if (verdict === "vendorOrSkip") {
    return (
      <div
        className={`rounded-xl border border-rose-500/30 bg-rose-950/20 ${padCls}`}
      >
        <div className="flex items-center gap-2">
          <span className="h-2.5 w-2.5 shrink-0 rounded-full bg-rose-400" />
          <span
            className={`font-bold uppercase tracking-wide text-rose-200/90 ${
              compact ? "text-xs" : "text-sm"
            }`}
          >
            VENDOR / SKIP
          </span>
          <span className="text-[11px] text-stone-300 truncate">
            {label ?? "Low Market Demand"}
          </span>
          <Trash2 className="ml-auto h-3.5 w-3.5 shrink-0 text-stone-500" />
        </div>
        {detail && (
          <p className="mt-0.5 text-[10px] text-stone-400 leading-snug">{detail}</p>
        )}
      </div>
    );
  }

  if (verdict === "cheapCraftFirst") {
    const firstCheapSignal = item.valuation?.craftPotential?.signals.find(
      (s) => s.presetAction
    );
    const presetAction = firstCheapSignal?.presetAction ?? null;
    const isFinishBeforeSelling =
      firstCheapSignal?.kind === "finishBeforeSelling" &&
      Boolean(onComparePolishRoi);

    return (
      <div
        className={`flex flex-wrap items-center justify-between gap-2 rounded-xl border border-amber-500/45 bg-amber-950/30 ${padCls}`}
      >
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-1.5">
            <span className="h-2.5 w-2.5 shrink-0 rounded-full bg-amber-400 shadow-[0_0_8px_rgba(251,191,36,0.75)]" />
            <span
              className={`font-bold uppercase tracking-wide text-amber-200 ${
                compact ? "text-xs" : "text-sm"
              }`}
            >
              POLISH / CHEAP CRAFT FIRST
            </span>
            {firstCheapSignal?.estimatedCostLabel && (
              <span className="rounded-full border border-amber-400/40 bg-amber-950/70 px-1.5 py-px font-mono text-[10px] font-semibold text-amber-200">
                Cost: {firstCheapSignal.estimatedCostLabel}
              </span>
            )}
            {label && (
              <span className="text-[11px] font-medium text-amber-100/85 truncate">
                {label}
              </span>
            )}
          </div>
          {detail && (
            <p className="mt-0.5 text-[10px] text-stone-300/90 leading-snug">
              {detail}
            </p>
          )}
        </div>
        {isFinishBeforeSelling ? (
          <button
            type="button"
            onClick={onComparePolishRoi}
            disabled={checkingPolishRoi || searching || rateLimitOpen}
            className="inline-flex shrink-0 items-center gap-1 rounded-lg border border-emerald-400/50 bg-emerald-500/20 px-2.5 py-1.5 text-[11px] font-bold text-emerald-200 hover:bg-emerald-500/30 disabled:opacity-50 transition-colors cursor-pointer"
          >
            <Hammer className="h-3 w-3" />
            <span>{checkingPolishRoi ? "Checking ROI..." : "Check Net Profit"}</span>
          </button>
        ) : (
          presetAction && (
            <button
              type="button"
              onClick={() =>
                onApplyCraftPreset
                  ? onApplyCraftPreset(presetAction)
                  : onAutoPrice()
              }
              disabled={searching || rateLimitOpen}
              className="inline-flex shrink-0 items-center gap-1 rounded-lg border border-amber-400/50 bg-amber-500/20 px-2.5 py-1.5 text-[11px] font-bold text-amber-200 hover:bg-amber-500/30 disabled:opacity-50 transition-colors cursor-pointer"
            >
              <Hammer className="h-3 w-3" />
              <span>Price Finished</span>
            </button>
          )
        )}
      </div>
    );
  }

  if (verdict === "sellAsCraftBase") {
    const baseSignal = item.valuation?.craftPotential?.signals.find(
      (s) => s.presetAction
    );
    const presetAction = baseSignal?.presetAction ?? null;

    return (
      <div
        className={`flex flex-wrap items-center justify-between gap-2 rounded-xl border border-purple-500/45 bg-purple-950/30 ${padCls}`}
      >
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-1.5">
            <span className="h-2.5 w-2.5 shrink-0 rounded-full bg-purple-400 shadow-[0_0_8px_rgba(192,132,252,0.75)]" />
            <span
              className={`font-bold uppercase tracking-wide text-purple-200 ${
                compact ? "text-xs" : "text-sm"
              }`}
            >
              SELL AS CRAFT BASE
            </span>
            {label && (
              <span className="text-[11px] font-medium text-purple-100/85 truncate">
                {label}
              </span>
            )}
          </div>
          {detail && (
            <p className="mt-0.5 text-[10px] text-stone-300/90 leading-snug">
              {detail}
            </p>
          )}
        </div>
        <div className="flex shrink-0 items-center gap-1.5">
          {presetAction && onApplyCraftPreset && (
            <button
              type="button"
              onClick={() => onApplyCraftPreset(presetAction)}
              className="inline-flex items-center gap-1 rounded-lg border border-purple-400/45 bg-purple-500/20 px-2 py-1.5 text-[10px] font-semibold text-purple-200 hover:bg-purple-500/30 transition-colors cursor-pointer"
            >
              <Sparkles className="h-3 w-3" />
              <span>Base Preset</span>
            </button>
          )}
          <button
            type="button"
            onClick={onAutoPrice}
            disabled={searching || rateLimitOpen}
            className="inline-flex items-center gap-1 rounded-lg bg-purple-500 px-2.5 py-1.5 text-[11px] font-bold text-stone-950 hover:bg-purple-400 disabled:opacity-50 transition-colors cursor-pointer"
          >
            <Zap className="h-3 w-3" />
            <span>{searching ? "Pricing..." : "Auto-Price"}</span>
          </button>
        </div>
      </div>
    );
  }

  // Default / "priceCheckRecommended"
  return (
    <div
      className={`flex flex-wrap items-center justify-between gap-2 rounded-xl border border-sky-500/45 bg-sky-950/30 ${padCls}`}
    >
      <div className="min-w-0 flex-1">
        <div className="flex flex-wrap items-center gap-1.5">
          <span className="h-2.5 w-2.5 shrink-0 rounded-full bg-sky-400 shadow-[0_0_8px_rgba(56,189,248,0.8)]" />
          <span
            className={`font-bold uppercase tracking-wide text-sky-200 ${
              compact ? "text-xs" : "text-sm"
            }`}
          >
            WORTH PRICING{score != null ? ` · ${score}/100` : ""}
          </span>
          <span className="text-[11px] font-medium text-sky-100/85 truncate">
            {label ?? "Solid Market Potential"}
          </span>
        </div>
        {detail && (
          <p className="mt-0.5 text-[10px] text-stone-300/90 leading-snug">
            {detail}
          </p>
        )}
      </div>
      <button
        type="button"
        onClick={onAutoPrice}
        disabled={searching || rateLimitOpen}
        className="inline-flex shrink-0 items-center gap-1 rounded-lg bg-amber-500 px-2.5 py-1.5 text-[11px] font-bold text-stone-950 hover:bg-amber-400 disabled:opacity-50 transition-colors cursor-pointer"
      >
        <Zap className="h-3 w-3" />
        <span>{searching ? "Pricing..." : "Auto-Price"}</span>
      </button>
    </div>
  );
}
