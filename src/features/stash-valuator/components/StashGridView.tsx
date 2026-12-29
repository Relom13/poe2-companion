import { Search, Zap } from "lucide-react";
import { ItemModsList } from "./ItemModsList";
import type {
  ParsedItem,
  PriceEstimate,
  RateLimitSnapshot,
  StashValuedItem,
} from "../../../core/types";

interface Props {
  items: StashValuedItem[];
  gridSize: number;
  selectedTab: string;
  selectedGridItem: StashValuedItem | null;
  onSelectGridItem: (item: StashValuedItem) => void;
  livePrices: Record<string, PriceEstimate>;
  manualPriceIds: Record<string, boolean>;
  priceBasis: "quick" | "fair";
  queueRunning: boolean;
  singlePricingId: string | null;
  rateLimit: RateLimitSnapshot | null;
  onQuickPrice: (entry: StashValuedItem) => void;
  onInspect: (item: ParsedItem) => void;
}

export function StashGridView({
  items,
  gridSize,
  selectedTab,
  selectedGridItem,
  onSelectGridItem,
  livePrices,
  manualPriceIds,
  priceBasis,
  queueRunning,
  singlePricingId,
  rateLimit,
  onQuickPrice,
  onInspect,
}: Props) {
  return (
    <div className="grid grid-cols-1 gap-4 lg:grid-cols-3 items-start">
      <div className="lg:col-span-2 rounded-xl border border-stone-800 bg-stone-950 p-3">
        <div className="mb-2 flex items-center justify-between text-[10px] text-stone-400">
          <span>
            Visual Stash Map ({gridSize}×{gridSize}) —{" "}
            {selectedTab === "__ALL__"
              ? "Select a single tab for exact layout"
              : selectedTab}
          </span>
          <div className="flex items-center gap-2">
            <span className="text-rose-300">■ Alert</span>
            <span className="text-amber-300">■ Instant Priced</span>
            <span className="text-sky-300">■ Top Rare</span>
          </div>
        </div>
        <div
          className="relative aspect-square w-full max-w-[540px] mx-auto rounded-none border border-outline-variant bg-surface-container-lowest"
          style={{
            backgroundImage:
              "linear-gradient(to right, rgba(255,255,255,0.04) 1px, transparent 1px), linear-gradient(to bottom, rgba(255,255,255,0.04) 1px, transparent 1px)",
            backgroundSize: `${100 / gridSize}% ${100 / gridSize}%`,
          }}
        >
          {items.map((it) => {
            const cellCls =
              it.status === "highValueAlert"
                ? "border-rose-400/80 bg-rose-950/75"
                : it.status === "instantPriced"
                ? "border-amber-400/70 bg-amber-950/65"
                : it.status === "needsTradeCheck"
                ? "border-sky-400/70 bg-sky-950/65"
                : "border-stone-700/70 bg-stone-900/70";
            return (
              <button
                key={it.listingId}
                type="button"
                onClick={() => onSelectGridItem(it)}
                title={`${it.parsedItem.name} (${it.x}, ${it.y}) — ${it.valuationNote}`}
                style={{
                  left: `${(it.x / gridSize) * 100}%`,
                  top: `${(it.y / gridSize) * 100}%`,
                  width: `${(it.w / gridSize) * 100}%`,
                  height: `${(it.h / gridSize) * 100}%`,
                }}
                className={`absolute flex items-center justify-center overflow-hidden rounded border p-0.5 transition-transform hover:z-20 hover:scale-105 cursor-pointer ${cellCls} ${
                  selectedGridItem?.listingId === it.listingId
                    ? "ring-2 ring-white z-20"
                    : ""
                }`}
              >
                {it.icon ? (
                  <img
                    src={it.icon}
                    alt={it.parsedItem.name}
                    referrerPolicy="no-referrer"
                    className="max-h-full max-w-full object-contain"
                  />
                ) : (
                  <span className="text-[8px] font-bold text-stone-200 truncate">
                    {it.parsedItem.name.slice(0, 4)}
                  </span>
                )}
              </button>
            );
          })}
        </div>
      </div>

      <div className="rounded-xl border border-stone-800 bg-stone-900/50 p-3.5 text-xs">
        {selectedGridItem ? (
          <div className="space-y-3">
            <div>
              <div className="text-[10px] text-stone-400">
                Tab: <strong className="text-stone-200">{selectedGridItem.stashName}</strong> ·
                Pos ({selectedGridItem.x}, {selectedGridItem.y})
              </div>
              <h3 className="mt-1 text-sm font-bold text-amber-200">
                {selectedGridItem.parsedItem.name}
              </h3>
              {selectedGridItem.parsedItem.baseType !==
                selectedGridItem.parsedItem.name && (
                <div className="text-[11px] text-stone-400">
                  {selectedGridItem.parsedItem.baseType}
                </div>
              )}
            </div>

            {livePrices[selectedGridItem.listingId] ? (
              <div className="rounded-lg border border-emerald-500/40 bg-emerald-950/25 px-2.5 py-1.5 flex items-center justify-between gap-2">
                <div>
                  <div
                    className={`font-mono font-bold ${
                      priceBasis === "quick" ? "text-emerald-300" : "text-amber-300"
                    }`}
                  >
                    {priceBasis === "quick"
                      ? livePrices[selectedGridItem.listingId].quickSellLabel
                      : livePrices[selectedGridItem.listingId].recommendedLabel}
                  </div>
                  <div className="text-[9px] text-stone-400">
                    {priceBasis === "quick"
                      ? `Fair ${livePrices[selectedGridItem.listingId].recommendedLabel}`
                      : `QS ${livePrices[selectedGridItem.listingId].quickSellLabel}`}
                  </div>
                </div>
                <span className="rounded bg-emerald-950 border border-emerald-500/40 px-1.5 py-px text-[9px] font-bold uppercase text-emerald-300">
                  {manualPriceIds[selectedGridItem.listingId] ? "Manual" : "Live"}
                </span>
              </div>
            ) : selectedGridItem.estimatedTotalLabel ? (
              <div className="rounded-lg border border-amber-500/35 bg-amber-950/30 px-2.5 py-1.5 font-mono font-bold text-amber-300">
                Est. {selectedGridItem.estimatedTotalLabel}
              </div>
            ) : null}

            <p className="text-[11px] text-stone-300">{selectedGridItem.valuationNote}</p>

            {selectedGridItem.parsedItem.modifiers.length > 0 && (
              <div className="max-h-56 overflow-y-auto rounded-lg border border-stone-800/80 bg-stone-950/60 p-2">
                <ItemModsList item={selectedGridItem.parsedItem} compact />
              </div>
            )}

            <div className="flex gap-2">
              <button
                type="button"
                onClick={() => onQuickPrice(selectedGridItem)}
                disabled={
                  queueRunning ||
                  singlePricingId !== null ||
                  rateLimit?.status === "circuit_open"
                }
                className="inline-flex items-center justify-center gap-1 rounded-lg border border-amber-500/40 bg-amber-950/40 px-2.5 py-2 text-xs font-semibold text-amber-200 hover:bg-amber-900/50 disabled:opacity-50 cursor-pointer"
                title="Auto-Price this item inline without leaving Stash Valuator"
              >
                <Zap className="h-3.5 w-3.5" />
                <span>
                  {singlePricingId === selectedGridItem.listingId ? "Pricing..." : "Auto"}
                </span>
              </button>
              <button
                type="button"
                onClick={() => onInspect(selectedGridItem.parsedItem)}
                className="flex flex-1 items-center justify-center gap-1.5 rounded-lg bg-amber-500 px-3 py-2 text-xs font-bold text-stone-950 hover:bg-amber-400 cursor-pointer"
              >
                <Search className="h-3.5 w-3.5" />
                <span>Open in Price Checker</span>
              </button>
            </div>
          </div>
        ) : (
          <p className="py-8 text-center text-stone-500">
            Click any highlighted item on the stash grid to inspect it or send it to the Smart
            Price Checker.
          </p>
        )}
      </div>
    </div>
  );
}
