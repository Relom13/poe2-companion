import { useEffect, useMemo, useState } from "react";
import {
  AlertTriangle,
  Archive,
  CheckCircle2,
  Clock,
  Database,
  Grid,
  Layers,
  List,
  Loader2,
  Play,
  Search,
  ShieldCheck,
  Sparkles,
  Square,
  Trash2,
} from "lucide-react";
import { api, emitStashPickList } from "../../core/bridge/tauriBridge";
import { useStashQueue } from "./hooks/useStashQueue";
import { StashTableView } from "./components/StashTableView";
import { StashGridView } from "./components/StashGridView";
import { formatRelativeAge, isTimestampStale } from "./components/ItemModsList";
import type {
  OverlayPickListItem,
  ParsedItem,
  PriceEstimate,
  RateLimitSnapshot,
  StashValuationResponse,
  StashValuedItem,
} from "../../core/types";

interface Props {
  league: string;
  accountName: string;
  minSellValueExalted: number;
  staleWarningHours: number;
  onMinSellValueChange: (val: number) => void;
  rateLimit: RateLimitSnapshot | null;
  onRateLimitUpdate?: (rl: RateLimitSnapshot) => void;
  scanning: boolean;
  result: StashValuationResponse | null;
  scannedAt: string | null;
  livePrices: Record<string, PriceEstimate>;
  manualPriceIds: Record<string, boolean>;
  priceTimestamps: Record<string, string>;
  onUpdateLivePrice: (listingId: string, estimate: PriceEstimate, isManual: boolean) => void;
  onScan: (accountName: string, maxItems: number) => void;
  onClearSaved: () => void;
  onInspectInPriceChecker: (item: ParsedItem) => void;
}

type ViewMode = "table" | "grid";
type FilterMode = "all" | "keep" | "vendor" | "action" | "instant" | "alerts";

export function StashValuatorTab({
  league,
  accountName,
  minSellValueExalted,
  staleWarningHours,
  onMinSellValueChange,
  rateLimit,
  onRateLimitUpdate,
  scanning,
  result,
  scannedAt,
  livePrices,
  manualPriceIds,
  priceTimestamps,
  onUpdateLivePrice,
  onScan,
  onClearSaved,
  onInspectInPriceChecker,
}: Props) {
  const [accountInput, setAccountInput] = useState(accountName);
  const [minInput, setMinInput] = useState(String(minSellValueExalted));
  const [priceBasis, setPriceBasis] = useState<"quick" | "fair">("quick");
  const [maxItems, setMaxItems] = useState<number>(60);
  const [selectedTab, setSelectedTab] = useState<string>("__ALL__");
  const [filterMode, setFilterMode] = useState<FilterMode>("all");
  const [viewMode, setViewMode] = useState<ViewMode>("table");
  const [selectedGridItem, setSelectedGridItem] = useState<StashValuedItem | null>(null);
  const [nowMs, setNowMs] = useState(() => Date.now());

  useEffect(() => {
    const id = window.setInterval(() => setNowMs(Date.now()), 60_000);
    return () => window.clearInterval(id);
  }, []);

  useEffect(() => {
    if (accountName && !accountInput) {
      setAccountInput(accountName);
    }
  }, [accountName, accountInput]);

  useEffect(() => {
    setMinInput(String(minSellValueExalted));
  }, [minSellValueExalted]);

  const effectiveStaleHours = Math.max(1, Number(staleWarningHours) || 6);
  const scanIsStale = isTimestampStale(scannedAt, effectiveStaleHours, nowMs);
  const scanAgeLabel = formatRelativeAge(scannedAt, nowMs);
  const staleLivePriceCount = useMemo(() => {
    let count = 0;
    for (const listingId of Object.keys(livePrices)) {
      if (isTimestampStale(priceTimestamps[listingId] ?? scannedAt, effectiveStaleHours, nowMs)) {
        count += 1;
      }
    }
    return count;
  }, [livePrices, priceTimestamps, scannedAt, effectiveStaleHours, nowMs]);

  const activeThreshold = Math.max(0, Number(minSellValueExalted) || 0);

  const getItemValueExalted = (it: StashValuedItem): number | null => {
    const live = livePrices[it.listingId];
    if (live) return priceBasis === "quick" ? live.quickSellExalted : live.recommendedExalted;
    return it.estimatedTotalExalted;
  };

  const isBelowThreshold = (it: StashValuedItem): boolean => {
    if (activeThreshold <= 0) return false;
    const val = getItemValueExalted(it);
    return val !== null && val < activeThreshold;
  };

  const {
    queueRunning,
    queueProgress,
    queueErrors,
    singlePricingId,
    handleQuickPriceSingle,
    handleRunQueue,
    handleStopQueue,
  } = useStashQueue({
    league,
    result,
    selectedTab,
    livePrices,
    onRateLimitUpdate,
    onUpdateLivePrice,
  });

  const filteredItems = useMemo(() => {
    if (!result) return [];
    return result.items.filter((it) => {
      if (selectedTab !== "__ALL__" && it.stashName !== selectedTab) return false;
      const below = isBelowThreshold(it);
      if (filterMode === "vendor") return below;
      if (filterMode === "keep") return !below;
      if (filterMode === "alerts") return it.status === "highValueAlert" && !below;
      if (filterMode === "action") {
        return (
          (it.status === "highValueAlert" || it.status === "needsTradeCheck") && !below
        );
      }
      if (filterMode === "instant") return it.status === "instantPriced";
      return true;
    });
  }, [result, selectedTab, filterMode, livePrices, activeThreshold, priceBasis]);

  const { tabTotalExalted, skippedVendorCount } = useMemo(() => {
    let total = 0;
    let skipped = 0;
    const scope = result?.items ?? [];
    for (const it of scope) {
      if (selectedTab !== "__ALL__" && it.stashName !== selectedTab) continue;
      const val = getItemValueExalted(it);
      if (val === null) continue;
      if (activeThreshold > 0 && val < activeThreshold) {
        skipped += 1;
        continue;
      }
      total += val;
    }
    return { tabTotalExalted: total, skippedVendorCount: skipped };
  }, [result, selectedTab, livePrices, activeThreshold, priceBasis]);

  const queueCounts = useMemo(() => {
    if (!result) return { all: 0, flagged: 0 };
    let all = 0;
    let flagged = 0;
    for (const it of result.items) {
      if (selectedTab !== "__ALL__" && it.stashName !== selectedTab) continue;
      if (livePrices[it.listingId]) continue;
      if (!(it.parsedItem.rarity === "currency" && it.status === "instantPriced")) all += 1;
      if (it.status === "highValueAlert" || it.status === "needsTradeCheck") flagged += 1;
    }
    return { all, flagged };
  }, [result, selectedTab, livePrices]);

  const livePricedCount = Object.keys(livePrices).length;

  const gridSize = useMemo(() => {
    let maxCoord = 11;
    for (const it of filteredItems) {
      maxCoord = Math.max(maxCoord, it.x + it.w - 1, it.y + it.h - 1);
    }
    return maxCoord > 11 ? 24 : 12;
  }, [filteredItems]);

  const handleSendToOverlay = async () => {
    if (!result) return;
    const scope = result.items.filter(
      (it) => selectedTab === "__ALL__" || it.stashName === selectedTab
    );
    const picks: OverlayPickListItem[] = [];
    for (const it of scope) {
      const live = livePrices[it.listingId];
      const val = live
        ? priceBasis === "quick"
          ? live.quickSellExalted
          : live.recommendedExalted
        : it.estimatedTotalExalted;
      const isAlert = it.status === "highValueAlert";
      const passesMin = val !== null ? val >= activeThreshold : isAlert;
      if (!passesMin) continue;
      picks.push({
        listingId: it.listingId,
        name: it.parsedItem.name,
        baseType: it.parsedItem.baseType,
        stashName: it.stashName,
        x: it.x,
        y: it.y,
        w: it.w,
        h: it.h,
        icon: it.icon,
        valueExalted: val ?? 0,
        valueLabel: live
          ? priceBasis === "quick"
            ? live.quickSellLabel
            : live.recommendedLabel
          : it.estimatedTotalLabel ?? (isAlert ? "Alert!" : "Check"),
        badge: it.badge,
        isAlert,
      });
    }
    picks.sort((a, b) => {
      if (a.isAlert !== b.isAlert) return a.isAlert ? -1 : 1;
      return b.valueExalted - a.valueExalted;
    });

    await emitStashPickList({
      tabName: selectedTab === "__ALL__" ? "All Public Tabs" : selectedTab,
      minSellExalted: activeThreshold,
      gridSize,
      items: picks,
    });
    await api.toggleOverlayWindow().catch(() => {});
  };

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const cleaned = accountInput.trim();
    if (!cleaned) return;
    setSelectedTab("__ALL__");
    setSelectedGridItem(null);
    onScan(cleaned, maxItems);
  };

  return (
    <div className="mx-auto max-w-6xl space-y-4">
      {/* Header & Controls */}
      <div className="rounded-xl border border-stone-800 bg-stone-900/50 p-4 space-y-3">
        <div className="flex flex-wrap items-start justify-between gap-2">
          <div>
            <div className="flex items-center gap-2">
              <Archive className="h-4 w-4 text-amber-400" />
              <h2 className="text-base font-bold text-stone-100">
                Public Stash Valuator (Dump Tab Scanner)
              </h2>
              <span className="inline-flex items-center gap-1 rounded-full border border-emerald-500/30 bg-emerald-950/60 px-2 py-0.5 text-[10px] font-semibold text-emerald-300">
                <ShieldCheck className="h-2.5 w-2.5" /> Zero-Ban Public API
              </span>
            </div>
            <p className="mt-1 text-xs text-stone-400">
              Put loot in a <strong>Public</strong> stash tab (e.g. set tab price to{" "}
              <code className="text-amber-300">999 Divine</code> so nobody buys it), wait ~1 min for
              GGG to index it, then scan your account. Currency &amp; Uniques price in 0 extra
              queries; Chance bases, Exceptional bases, Vaal Jackpots, and Top Rares are flagged
              automatically.
            </p>
          </div>
        </div>

        <form onSubmit={handleSubmit} className="flex flex-wrap items-end gap-2.5">
          <div className="min-w-[220px] flex-1">
            <label className="block text-[10px] font-semibold uppercase tracking-wider text-stone-400">
              PoE 2 Account Name (with #tag)
            </label>
            <input
              type="text"
              value={accountInput}
              onChange={(e) => setAccountInput(e.target.value)}
              placeholder="e.g. ExileName#1234"
              className="mt-1 w-full rounded-lg border border-stone-700 bg-stone-950 px-3 py-2 font-mono text-xs text-stone-100 focus:border-amber-500 focus:outline-none"
            />
          </div>

          <div>
            <label className="block text-[10px] font-semibold uppercase tracking-wider text-stone-400">
              Batch Limit
            </label>
            <select
              value={maxItems}
              onChange={(e) => setMaxItems(Number(e.target.value))}
              className="mt-1 rounded-lg border border-stone-700 bg-stone-950 px-2.5 py-2 text-xs text-stone-200 focus:border-amber-500 focus:outline-none"
            >
              <option value={20}>Up to 20 items (2 fetches)</option>
              <option value={40}>Up to 40 items (4 fetches)</option>
              <option value={60}>Up to 60 items (6 fetches)</option>
              <option value={90}>Up to 90 items (9 fetches)</option>
              <option value={120}>Up to 120 items (Quad Tab · 12 fetches)</option>
            </select>
          </div>

          <div>
            <label className="block text-[10px] font-semibold uppercase tracking-wider text-stone-400">
              Min Sell (Ex)
            </label>
            <input
              type="number"
              min={0}
              step="any"
              value={minInput}
              onChange={(e) => setMinInput(e.target.value)}
              onBlur={() => {
                const n = Number(minInput);
                if (Number.isFinite(n) && n >= 0) {
                  onMinSellValueChange(n);
                } else {
                  setMinInput(String(minSellValueExalted));
                }
              }}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  const n = Number(minInput);
                  if (Number.isFinite(n) && n >= 0) {
                    onMinSellValueChange(n);
                  }
                }
              }}
              title="Items valued below this Exalted threshold are marked Skip / Vendor and excluded from the stash total."
              className="mt-1 w-24 rounded-lg border border-stone-700 bg-stone-950 px-2.5 py-2 font-mono text-xs text-amber-200 focus:border-amber-500 focus:outline-none"
            />
          </div>

          <div>
            <label className="block text-[10px] font-semibold uppercase tracking-wider text-stone-400">
              Price Basis
            </label>
            <div
              title="Use Quick Sell (~10-15% below floor for fast Instant Buyout sales) or Fair Market (P25) for totals, vendor filtering, and Overlay Pick List"
              className="mt-1 inline-flex rounded-lg border border-stone-700 bg-stone-950 p-0.5 text-[11px]"
            >
              <button
                type="button"
                onClick={() => setPriceBasis("quick")}
                className={`rounded-md px-2.5 py-1.5 font-semibold transition-colors cursor-pointer ${
                  priceBasis === "quick"
                    ? "bg-emerald-500/25 text-emerald-200 border border-emerald-500/40"
                    : "text-stone-400 hover:text-stone-200 border border-transparent"
                }`}
              >
                ⚡ Quick Sell
              </button>
              <button
                type="button"
                onClick={() => setPriceBasis("fair")}
                className={`rounded-md px-2.5 py-1.5 font-semibold transition-colors cursor-pointer ${
                  priceBasis === "fair"
                    ? "bg-amber-500/20 text-amber-200 border border-amber-500/40"
                    : "text-stone-400 hover:text-stone-200 border border-transparent"
                }`}
              >
                Fair Market
              </button>
            </div>
          </div>

          <button
            type="submit"
            disabled={scanning || !accountInput.trim() || rateLimit?.status === "circuit_open"}
            className="inline-flex items-center gap-2 rounded-lg bg-amber-500 px-4 py-2 text-xs font-bold text-stone-950 hover:bg-amber-400 disabled:opacity-50 transition-colors cursor-pointer"
          >
            {scanning ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
            ) : (
              <Search className="h-3.5 w-3.5" />
            )}
            <span>{scanning ? `Scanning ${league}...` : `Scan Public Stash (${league})`}</span>
          </button>
        </form>
      </div>

      {result && (
        <>
          {/* Persisted Snapshot / Stale Valuation Banner */}
          {(scanIsStale || staleLivePriceCount > 0) ? (
            <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-amber-500/50 bg-amber-950/30 px-3.5 py-2.5 text-xs text-amber-100">
              <div className="flex items-start gap-2">
                <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0 text-amber-400" />
                <div>
                  <span className="font-bold text-amber-300">Old valuation values detected:</span>{" "}
                  {scanIsStale && scanAgeLabel
                    ? `This stash snapshot was scanned ${scanAgeLabel} (older than ${effectiveStaleHours}h).`
                    : `${staleLivePriceCount} live-priced item${staleLivePriceCount === 1 ? " is" : "s are"} older than ${effectiveStaleHours}h.`}{" "}
                  Market prices may have changed — re-scan or re-price items to update.
                </div>
              </div>
              <button
                type="button"
                onClick={onClearSaved}
                className="inline-flex items-center gap-1 rounded-lg border border-amber-500/40 bg-stone-950/60 px-2.5 py-1 text-[11px] font-medium text-amber-200 hover:bg-stone-900 cursor-pointer"
              >
                <Trash2 className="h-3 w-3" />
                <span>Clear Saved</span>
              </button>
            </div>
          ) : scannedAt ? (
            <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-stone-800 bg-stone-900/40 px-3.5 py-1.5 text-[11px] text-stone-400">
              <span className="inline-flex items-center gap-1.5">
                <Clock className="h-3.5 w-3.5 text-stone-500" />
                Saved snapshot from <strong className="text-stone-200">{result.accountName}</strong> ({result.league}) · updated{" "}
                <strong className="text-stone-200">{scanAgeLabel || "just now"}</strong> (auto-saved across restarts)
              </span>
              <button
                type="button"
                onClick={onClearSaved}
                className="inline-flex items-center gap-1 rounded border border-stone-700 bg-stone-950/70 px-2 py-0.5 text-[10px] text-stone-400 hover:text-rose-300 hover:border-rose-500/40 cursor-pointer"
              >
                <Trash2 className="h-2.5 w-2.5" />
                <span>Clear</span>
              </button>
            </div>
          ) : null}

          {/* Summary KPI Bar */}
          <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
            <div className="rounded-xl border border-amber-500/35 bg-amber-950/20 p-3">
              <div className="text-[10px] font-semibold uppercase tracking-wider text-stone-400">
                Total Estimated Value
              </div>
              <div className="mt-1 font-mono text-lg font-bold text-amber-300">
                {tabTotalExalted.toFixed(1)} Exalted
              </div>
              <div className="text-[10px] text-stone-500">
                {result.instantPricedCount} offline · {livePricedCount} live
                {skippedVendorCount > 0 ? ` · ${skippedVendorCount} vendor skipped` : ""}
              </div>
            </div>

            <div className="rounded-xl border border-rose-500/35 bg-rose-950/20 p-3">
              <div className="text-[10px] font-semibold uppercase tracking-wider text-stone-400">
                High-Value Alerts
              </div>
              <div className="mt-1 font-mono text-lg font-bold text-rose-300">
                {result.highValueAlertsCount}
              </div>
              <div className="text-[10px] text-stone-500">
                Chance / Exceptional / Vaal Jackpots
              </div>
            </div>

            <div className="rounded-xl border border-sky-500/35 bg-sky-950/20 p-3">
              <div className="text-[10px] font-semibold uppercase tracking-wider text-stone-400">
                Worth Checking
              </div>
              <div className="mt-1 font-mono text-lg font-bold text-sky-300">
                {result.actionNeededCount}
              </div>
              <div className="text-[10px] text-stone-500">
                Top Rares &amp; high-potential bases
              </div>
            </div>

            <div className="rounded-xl border border-stone-800 bg-stone-900/50 p-3">
              <div className="text-[10px] font-semibold uppercase tracking-wider text-stone-400">
                Scanned / Indexed
              </div>
              <div className="mt-1 font-mono text-lg font-bold text-stone-100">
                {result.scannedCount} / {result.totalIndexedInAccount}
              </div>
              <div className="flex items-center gap-1 text-[10px] text-stone-500">
                {result.cached && (
                  <span className="inline-flex items-center gap-0.5 text-sky-300">
                    <Database className="h-2.5 w-2.5" /> Cached ·
                  </span>
                )}
                <span>{result.availableTabs.length} public tab(s)</span>
              </div>
            </div>
          </div>

          {/* Price Queue Control Bar */}
          <div className="rounded-xl border border-amber-500/30 bg-stone-900/60 px-3.5 py-2.5 space-y-2">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="text-xs text-stone-300">
                <strong className="text-amber-300">1-by-1 Live Price Queue</strong>{" "}
                <span className="text-[11px] text-stone-400">
                  (Uses Auto-Price Weighted Sum · respects GGG Rate-Limit automatically)
                </span>
              </div>

              <div className="flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  onClick={handleSendToOverlay}
                  className="inline-flex items-center gap-1.5 rounded-lg border border-amber-500/40 bg-amber-950/40 px-3 py-1.5 text-xs font-semibold text-amber-200 hover:bg-amber-900/50 cursor-pointer"
                  title="Open the compact Pick List & (x, y) stash map inside the in-game Overlay"
                >
                  <Layers className="h-3 w-3" />
                  <span>Send Pick List to Overlay</span>
                </button>
                {queueRunning ? (
                  <button
                    type="button"
                    onClick={handleStopQueue}
                    className="inline-flex items-center gap-1.5 rounded-lg border border-rose-500/50 bg-rose-950/60 px-3 py-1.5 text-xs font-bold text-rose-200 hover:bg-rose-900/60 cursor-pointer"
                  >
                    <Square className="h-3 w-3 fill-current" />
                    <span>Stop Queue</span>
                  </button>
                ) : (
                  <>
                    <button
                      type="button"
                      onClick={() => handleRunQueue("flagged")}
                      disabled={queueCounts.flagged === 0 || rateLimit?.status === "circuit_open"}
                      className="inline-flex items-center gap-1.5 rounded-lg border border-sky-500/40 bg-sky-950/50 px-3 py-1.5 text-xs font-semibold text-sky-200 hover:bg-sky-900/50 disabled:opacity-40 cursor-pointer"
                    >
                      <Play className="h-3 w-3 fill-current" />
                      <span>Value Flagged ({queueCounts.flagged})</span>
                    </button>
                    <button
                      type="button"
                      onClick={() => handleRunQueue("all")}
                      disabled={queueCounts.all === 0 || rateLimit?.status === "circuit_open"}
                      className="inline-flex items-center gap-1.5 rounded-lg bg-amber-500 px-3 py-1.5 text-xs font-bold text-stone-950 hover:bg-amber-400 disabled:opacity-40 cursor-pointer"
                    >
                      <Sparkles className="h-3 w-3" />
                      <span>Value Entire Stash ({queueCounts.all})</span>
                    </button>
                  </>
                )}
              </div>
            </div>

            {(queueRunning || queueProgress.total > 0) && (
              <div className="space-y-1">
                <div className="flex items-center justify-between text-[11px]">
                  <span className="text-stone-300 truncate">
                    {queueRunning ? (
                      queueProgress.cooldownSecs > 0 ? (
                        <span className="text-amber-300">
                          Rate-limit cooldown: waiting {queueProgress.cooldownSecs}s before{" "}
                          {queueProgress.currentName}...
                        </span>
                      ) : (
                        <>
                          Pricing <strong>{queueProgress.currentName}</strong> (
                          {queueProgress.done + 1}/{queueProgress.total})...
                        </>
                      )
                    ) : (
                      <span className="inline-flex items-center gap-1 text-emerald-300">
                        <CheckCircle2 className="h-3 w-3" /> Queue finished ({queueProgress.done}/
                        {queueProgress.total})
                      </span>
                    )}
                  </span>
                  <span className="font-mono text-stone-400 shrink-0">
                    {queueProgress.total > 0
                      ? `${Math.round((queueProgress.done / queueProgress.total) * 100)}%`
                      : "0%"}
                  </span>
                </div>
                <div className="h-1.5 w-full overflow-hidden rounded-full bg-stone-800">
                  <div
                    className="h-full bg-amber-400 transition-all duration-300"
                    style={{
                      width: `${
                        queueProgress.total > 0
                          ? (queueProgress.done / queueProgress.total) * 100
                          : 0
                      }%`,
                    }}
                  />
                </div>
              </div>
            )}
          </div>

          {/* Tab & View Filter Bar */}
          <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-stone-800 bg-stone-900/40 px-3 py-2">
            <div className="flex flex-wrap items-center gap-1.5 text-[11px]">
              <button
                type="button"
                onClick={() => setSelectedTab("__ALL__")}
                className={`rounded-md px-2.5 py-1 font-medium cursor-pointer ${
                  selectedTab === "__ALL__"
                    ? "bg-amber-500/20 text-amber-200 border border-amber-500/40"
                    : "text-stone-400 hover:text-stone-200 border border-transparent"
                }`}
              >
                All Tabs ({result.items.length})
              </button>
              {result.availableTabs.map((t) => (
                <button
                  key={t}
                  type="button"
                  onClick={() => setSelectedTab(t)}
                  className={`rounded-md px-2.5 py-1 font-medium cursor-pointer ${
                    selectedTab === t
                      ? "bg-amber-500/20 text-amber-200 border border-amber-500/40"
                      : "text-stone-400 hover:text-stone-200 border border-transparent"
                  }`}
                >
                  {t}
                </button>
              ))}
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <div className="inline-flex rounded-lg border border-stone-700 bg-stone-950 p-0.5 text-[10px]">
                {(
                  [
                    { id: "all", label: "All" },
                    { id: "keep", label: "Worth Selling" },
                    { id: "vendor", label: `Skip / Vendor (${skippedVendorCount})` },
                    { id: "alerts", label: "Alerts" },
                    { id: "action", label: "Top Rares" },
                    { id: "instant", label: "Instant Priced" },
                  ] as Array<{ id: FilterMode; label: string }>
                ).map((f) => (
                  <button
                    key={f.id}
                    type="button"
                    onClick={() => setFilterMode(f.id)}
                    className={`rounded px-2 py-1 font-medium cursor-pointer ${
                      filterMode === f.id
                        ? "bg-amber-500/20 text-amber-200"
                        : "text-stone-400 hover:text-stone-200"
                    }`}
                  >
                    {f.label}
                  </button>
                ))}
              </div>

              <div className="inline-flex rounded-lg border border-stone-700 bg-stone-950 p-0.5">
                <button
                  type="button"
                  onClick={() => setViewMode("table")}
                  title="Table View"
                  className={`rounded p-1 cursor-pointer ${
                    viewMode === "table"
                      ? "bg-amber-500/20 text-amber-200"
                      : "text-stone-400 hover:text-stone-200"
                  }`}
                >
                  <List className="h-3.5 w-3.5" />
                </button>
                <button
                  type="button"
                  onClick={() => setViewMode("grid")}
                  title="Visual Stash Grid (x, y)"
                  className={`rounded p-1 cursor-pointer ${
                    viewMode === "grid"
                      ? "bg-amber-500/20 text-amber-200"
                      : "text-stone-400 hover:text-stone-200"
                  }`}
                >
                  <Grid className="h-3.5 w-3.5" />
                </button>
              </div>
            </div>
          </div>

          {filteredItems.length === 0 ? (
            <div className="rounded-xl border border-dashed border-stone-800 bg-stone-900/30 py-10 text-center text-xs text-stone-500">
              No items matched this tab/filter.
            </div>
          ) : viewMode === "table" ? (
            <StashTableView
              items={filteredItems}
              livePrices={livePrices}
              manualPriceIds={manualPriceIds}
              priceTimestamps={priceTimestamps}
              staleWarningHours={effectiveStaleHours}
              nowMs={nowMs}
              queueErrors={queueErrors}
              activeQueueId={queueProgress.activeId}
              singlePricingId={singlePricingId}
              queueRunning={queueRunning}
              rateLimit={rateLimit}
              minSellValueExalted={activeThreshold}
              priceBasis={priceBasis}
              isBelowThreshold={isBelowThreshold}
              onQuickPrice={handleQuickPriceSingle}
              onInspect={onInspectInPriceChecker}
            />
          ) : (
            <StashGridView
              items={filteredItems}
              gridSize={gridSize}
              selectedTab={selectedTab}
              selectedGridItem={selectedGridItem}
              onSelectGridItem={setSelectedGridItem}
              livePrices={livePrices}
              manualPriceIds={manualPriceIds}
              priceBasis={priceBasis}
              queueRunning={queueRunning}
              singlePricingId={singlePricingId}
              rateLimit={rateLimit}
              onQuickPrice={handleQuickPriceSingle}
              onInspect={onInspectInPriceChecker}
            />
          )}
        </>
      )}
    </div>
  );
}
