import { useState } from "react";
import {
  AlertTriangle,
  ChevronDown,
  ChevronRight,
  Clock,
  Loader2,
  Search,
  Sparkles,
  Trash2,
  Zap,
} from "lucide-react";
import {
  formatRelativeAge,
  isTimestampStale,
  ItemModsList,
} from "./ItemModsList";
import type { PriceEstimate, StashValuedItem } from "../../../core/types";

interface Props {
  entry: StashValuedItem;
  liveEstimate: PriceEstimate | null;
  priceTimestamp: string | null;
  staleWarningHours: number;
  nowMs: number;
  isManual: boolean;
  queueError: string | null;
  isPricing: boolean;
  quickPriceDisabled: boolean;
  belowMinThreshold: boolean;
  minSellValueExalted: number;
  priceBasis: "quick" | "fair";
  onQuickPrice: () => void;
  onInspect: () => void;
}

export function StashRow({
  entry,
  liveEstimate,
  priceTimestamp,
  staleWarningHours,
  nowMs,
  isManual,
  queueError,
  isPricing,
  quickPriceDisabled,
  belowMinThreshold,
  minSellValueExalted,
  priceBasis,
  onQuickPrice,
  onInspect,
}: Props) {
  const [expanded, setExpanded] = useState(false);

  const modCount = entry.parsedItem.modifiers.length;
  const hasDetails =
    modCount > 0 ||
    entry.parsedItem.flags.corrupted ||
    entry.parsedItem.socketsCount > 0 ||
    (entry.parsedItem.quality !== null && entry.parsedItem.quality > 0);
  const priceAge = formatRelativeAge(priceTimestamp, nowMs);
  const priceStale = isTimestampStale(priceTimestamp, staleWarningHours, nowMs);

  const borderCls = isPricing
    ? "border-amber-400 bg-amber-950/30"
    : belowMinThreshold
    ? "border-stone-800/70 bg-stone-950/40 opacity-60"
    : liveEstimate
    ? priceStale
      ? "border-amber-500/45 bg-amber-950/10"
      : "border-emerald-500/40 bg-emerald-950/10"
    : entry.status === "highValueAlert"
    ? "border-rose-500/45 bg-rose-950/15"
    : entry.status === "needsTradeCheck"
    ? "border-sky-500/35 bg-sky-950/15"
    : "border-stone-800 bg-stone-950/70";

  const toggleExpand = () => {
    if (hasDetails) setExpanded((prev) => !prev);
  };

  return (
    <div className={`rounded-xl border transition-colors ${borderCls}`}>
      <div
        role={hasDetails ? "button" : undefined}
        tabIndex={hasDetails ? 0 : undefined}
        onClick={toggleExpand}
        onKeyDown={(e) => {
          if (hasDetails && (e.key === "Enter" || e.key === " ")) {
            e.preventDefault();
            toggleExpand();
          }
        }}
        aria-expanded={hasDetails ? expanded : undefined}
        className={`flex flex-wrap items-center justify-between gap-3 px-3.5 py-2.5 ${
          hasDetails ? "cursor-pointer hover:bg-stone-900/30 rounded-xl" : ""
        }`}
      >
        <div className="flex min-w-0 flex-1 items-center gap-3">
          {hasDetails ? (
            <span
              className="shrink-0 text-stone-500 transition-colors"
              title={expanded ? "Hide item mods" : "Click to show item mods"}
            >
              {expanded ? (
                <ChevronDown className="h-4 w-4 text-amber-300" />
              ) : (
                <ChevronRight className="h-4 w-4" />
              )}
            </span>
          ) : (
            <span className="h-4 w-4 shrink-0" />
          )}

          {entry.icon && (
            <div className="flex h-11 w-11 shrink-0 items-center justify-center rounded-lg border border-stone-800 bg-stone-900 p-1">
              <img
                src={entry.icon}
                alt={entry.parsedItem.name}
                loading="lazy"
                referrerPolicy="no-referrer"
                className="max-h-full max-w-full object-contain"
              />
            </div>
          )}

          <div className="min-w-0 flex-1">
            <div className="flex flex-wrap items-center gap-1.5">
              <span className="truncate text-xs font-bold text-stone-100">
                {entry.stackSize > 1 ? `${entry.stackSize}× ` : ""}
                {entry.parsedItem.name}
              </span>
              {entry.parsedItem.baseType !== entry.parsedItem.name && (
                <span className="text-[11px] text-stone-400">{entry.parsedItem.baseType}</span>
              )}
              {belowMinThreshold && (
                <span
                  title={`Below your ${minSellValueExalted} Exalted minimum threshold (excluded from stash total)`}
                  className="inline-flex items-center gap-1 rounded-full border border-stone-700 bg-stone-900 px-1.5 py-px text-[9px] font-bold uppercase text-stone-400"
                >
                  <Trash2 className="h-2.5 w-2.5" />
                  Skip / Vendor
                </span>
              )}
              {entry.badge && (
                <span
                  className={`inline-flex items-center gap-1 rounded-full border px-1.5 py-px text-[9px] font-bold uppercase ${
                    entry.status === "highValueAlert"
                      ? "border-rose-400/50 bg-rose-950 text-rose-200"
                      : "border-sky-400/40 bg-sky-950 text-sky-200"
                  }`}
                >
                  {entry.status === "highValueAlert" ? (
                    <AlertTriangle className="h-2.5 w-2.5" />
                  ) : (
                    <Sparkles className="h-2.5 w-2.5" />
                  )}
                  {entry.badge}
                </span>
              )}
            </div>

            <div className="mt-0.5 flex flex-wrap items-center gap-2 text-[10px] text-stone-400">
              <span className="rounded bg-stone-900 px-1.5 py-px font-mono text-stone-300">
                {entry.stashName} ({entry.x},{entry.y})
              </span>
              {entry.parsedItem.itemLevel !== null && (
                <span className="font-mono">iLvl {entry.parsedItem.itemLevel}</span>
              )}
              {modCount > 0 && (
                <span className="rounded border border-stone-700/70 bg-stone-900/80 px-1.5 py-px font-mono text-stone-300">
                  {modCount} mod{modCount === 1 ? "" : "s"}
                </span>
              )}
              <span className="truncate text-stone-300">{entry.valuationNote}</span>
            </div>
          </div>
        </div>

        <div className="flex items-center gap-2.5 shrink-0">
          {isPricing ? (
            <div className="inline-flex items-center gap-1.5 text-[11px] font-medium text-amber-300">
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
              <span>Pricing...</span>
            </div>
          ) : liveEstimate ? (
            <div className="text-right">
              <div className="flex items-center justify-end gap-1">
                {priceStale && priceAge && (
                  <span
                    title={`Price is older than ${staleWarningHours}h (${priceAge}). Click Auto-Price to refresh.`}
                    className="inline-flex items-center gap-0.5 rounded border border-amber-500/40 bg-amber-950/70 px-1 py-px text-[8px] font-bold uppercase text-amber-300"
                  >
                    <Clock className="h-2.5 w-2.5" />
                    {priceAge}
                  </span>
                )}
                <span
                  className={`rounded border px-1 py-px text-[8px] font-bold uppercase ${
                    isManual
                      ? "bg-amber-950 border-amber-400/50 text-amber-200"
                      : "bg-emerald-950 border-emerald-500/40 text-emerald-300"
                  }`}
                >
                  {isManual ? "Manual" : "Live"}
                </span>
                <span
                  className={`font-mono text-xs font-bold ${
                    priceBasis === "quick" ? "text-emerald-300" : "text-amber-300"
                  }`}
                >
                  {priceBasis === "quick"
                    ? liveEstimate.quickSellLabel
                    : liveEstimate.recommendedLabel}
                </span>
              </div>
              <div className="text-[9px] text-stone-400">
                {priceBasis === "quick"
                  ? `Fair ${liveEstimate.recommendedLabel} · P ${liveEstimate.patientSellLabel}`
                  : `QS ${liveEstimate.quickSellLabel} · P ${liveEstimate.patientSellLabel}`}
                {!priceStale && priceAge ? ` · ${priceAge}` : ""}
              </div>
            </div>
          ) : queueError ? (
            <span
              title={queueError}
              className="max-w-[130px] truncate text-[10px] text-rose-400"
            >
              {queueError}
            </span>
          ) : entry.estimatedTotalLabel ? (
            <div className="text-right">
              <div className="font-mono text-xs font-bold text-amber-300">
                {entry.estimatedTotalLabel}
              </div>
              <div className="text-[9px] text-stone-500">Est. total</div>
            </div>
          ) : (
            <span className="font-mono text-[10px] text-stone-500">
              Score {entry.potentialScore}/100
            </span>
          )}

          <div
            className="flex items-center gap-1.5"
            onClick={(e) => e.stopPropagation()}
          >
            <button
              type="button"
              onClick={onQuickPrice}
              disabled={quickPriceDisabled}
              title="Auto-Price this single item inline (updates Stash Valuator immediately)"
              className="inline-flex items-center justify-center rounded-lg border border-stone-700 bg-stone-900 p-1.5 text-amber-300 hover:border-amber-500/50 hover:bg-amber-950/50 disabled:opacity-40 transition-colors cursor-pointer"
            >
              <Zap className="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              onClick={onInspect}
              title="Open in Price Checker to customize filters (manual valuations sync back automatically)"
              className="inline-flex items-center gap-1 rounded-lg border border-amber-500/40 bg-amber-950/40 px-2.5 py-1.5 text-[11px] font-semibold text-amber-200 hover:bg-amber-900/50 transition-colors cursor-pointer"
            >
              <Search className="h-3 w-3" />
              <span>Price Check</span>
            </button>
          </div>
        </div>
      </div>

      {expanded && hasDetails && (
        <div className="border-t border-stone-800/80 bg-stone-950/80 px-4 py-3 rounded-b-xl">
          <ItemModsList item={entry.parsedItem} />
        </div>
      )}
    </div>
  );
}
