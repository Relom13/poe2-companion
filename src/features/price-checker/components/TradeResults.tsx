import { useMemo, useState } from "react";
import {
  ExternalLink,
  Database,
  Zap,
  ChevronDown,
  ChevronUp,
  AlertTriangle,
  SlidersHorizontal,
  TrendingUp,
} from "lucide-react";
import type {
  ListingMod,
  ParsedItem,
  TradeListing,
  TradeSearchRequest,
  TradeSearchResponse,
} from "../../../core/types";
import type { SearchParamMode } from "../utils/searchParamsSummary";
import { SearchParamsCard } from "./SearchParamsCard";

function formatRelativeTime(iso: string): string {
  if (!iso) return "";
  const ms = Date.now() - new Date(iso).getTime();
  if (Number.isNaN(ms) || ms < 0) return "";
  const mins = Math.floor(ms / 60_000);
  if (mins < 60) return `${mins}m ago`;
  const hrs = Math.floor(mins / 60);
  if (hrs < 48) return `${hrs}h ago`;
  return `${Math.floor(hrs / 24)}d ago`;
}

function currencyLabel(currency: string): string {
  const map: Record<string, string> = {
    exalted: "Exalted",
    divine: "Divine",
    chaos: "Chaos",
    regal: "Regal",
    alchemy: "Alch",
    vaal: "Vaal",
    aug: "Aug",
    transmute: "Transmute",
  };
  return map[currency.toLowerCase()] ?? currency;
}

function formatPriceLabel(amount: number, currency: string): string {
  const num = Number.isInteger(amount) ? String(amount) : amount.toFixed(1);
  return `${num} ${currencyLabel(currency)}`;
}

function statusBadgeText(status: string): string {
  if (status === "securable") return "Instant Buyout";
  if (status === "online") return "Online";
  return "Any Status";
}

interface Props {
  result: TradeSearchResponse;
  searchRequest?: TradeSearchRequest | null;
  searchItem?: ParsedItem | null;
  searchMode?: SearchParamMode | null;
  onOpenExternal: (url: string) => void;
  onBroadenSearch?: () => void;
  broadening?: boolean;
  compact?: boolean;
  hideEstimateBanner?: boolean;
}

export function TradeResults({
  result,
  searchRequest = null,
  searchItem = null,
  searchMode = null,
  onOpenExternal,
  onBroadenSearch,
  broadening = false,
  compact = false,
  hideEstimateBanner = false,
}: Props) {
  const [expandedAll, setExpandedAll] = useState(!compact);
  const [sortBy, setSortBy] = useState<"price" | "match">("price");

  const hasSimilarity = useMemo(
    () => result.listings.some((l) => l.similarityScore != null),
    [result.listings]
  );

  const sortedListings = useMemo(() => {
    const items = [...result.listings];
    if (sortBy === "match" && hasSimilarity) {
      items.sort((a, b) => {
        const matchDiff = (b.similarityScore ?? -1) - (a.similarityScore ?? -1);
        if (matchDiff !== 0) return matchDiff;
        return (
          (a.exaltedEquiv ?? Number.POSITIVE_INFINITY) -
          (b.exaltedEquiv ?? Number.POSITIVE_INFINITY)
        );
      });
    } else {
      items.sort(
        (a, b) =>
          (a.exaltedEquiv ?? Number.POSITIVE_INFINITY) -
          (b.exaltedEquiv ?? Number.POSITIVE_INFINITY)
      );
    }
    return items;
  }, [result.listings, sortBy, hasSimilarity]);

  // Accurate price breakdown: show the cheapest clean non-outlier listing sorted by
  // normalized Exalted value, plus counts per currency so mixed currencies never mislead.
  const priceOverview = useMemo(() => {
    if (result.listings.length === 0) return null;
    const isExcluded = (l: TradeListing) =>
      l.outlierTag === "suspected_price_fix" ||
      l.outlierTag === "low_similarity" ||
      l.outlierTag === "fresh_snipe";
    const cleanListings = result.listings.filter((l) => !isExcluded(l));
    const pool = cleanListings.length > 0 ? cleanListings : result.listings;
    const cheapestListing = [...pool].sort(
      (a, b) =>
        (a.exaltedEquiv ?? Number.POSITIVE_INFINITY) -
        (b.exaltedEquiv ?? Number.POSITIVE_INFINITY)
    )[0];
    const counts = new Map<string, number>();
    for (const l of result.listings) {
      const k = l.priceCurrency.toLowerCase();
      counts.set(k, (counts.get(k) ?? 0) + 1);
    }
    const breakdown = Array.from(counts.entries())
      .map(([curr, count]) => `${count}× ${currencyLabel(curr)}`)
      .join(" · ");
    return {
      cheapest: formatPriceLabel(
        cheapestListing.priceAmount,
        cheapestListing.priceCurrency
      ),
      breakdown,
      sampleSize: result.listings.length,
    };
  }, [result.listings]);

  const est = result.priceEstimate;
  const confidenceCls =
    est?.confidence === "high"
      ? "border-emerald-500/40 bg-emerald-950/60 text-emerald-300"
      : est?.confidence === "medium"
      ? "border-amber-500/40 bg-amber-950/60 text-amber-300"
      : "border-rose-500/40 bg-rose-950/60 text-rose-300";

  const confidenceTextCls =
    est?.confidence === "high"
      ? "text-emerald-300"
      : est?.confidence === "medium"
      ? "text-amber-300"
      : "text-rose-300";

  return (
    <div className="space-y-3">
      {/* 3-Tier Selling Price Estimate: Full Banner OR Compact 1-Line Bar */}
      {est &&
        (hideEstimateBanner ? (
          <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 border border-stone-800 bg-stone-950/70 px-3 py-1.5 font-mono text-[11px]">
            <div className="flex flex-wrap items-center gap-x-2 gap-y-0.5 text-stone-400">
              <span>
                Quick: <strong className="text-emerald-300">{est.quickSellLabel}</strong>
              </span>
              <span className="text-stone-600">·</span>
              <span>
                Fair: <strong className="text-amber-300">{est.recommendedLabel}</strong>
              </span>
              <span className="text-stone-600">·</span>
              <span>
                High: <strong className="text-sky-300">{est.patientSellLabel}</strong>
              </span>
            </div>
            <div className="flex items-center gap-1.5 text-[10px] text-stone-400">
              <span>{est.uniqueSellers} sellers</span>
              <span className="text-stone-600">·</span>
              <span className={`font-semibold uppercase ${confidenceTextCls}`}>
                {est.confidence}
              </span>
            </div>
          </div>
        ) : (
          <div className="rounded-xl border border-amber-500/35 bg-gradient-to-r from-amber-950/35 via-stone-900/80 to-stone-900/70 px-3.5 py-3 space-y-2.5">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <TrendingUp className="h-4 w-4 text-amber-400 shrink-0" />
                <div>
                  <div className="text-[10px] font-semibold uppercase tracking-wider text-stone-400">
                    Recommended Selling Price
                  </div>
                  <div className="flex flex-wrap items-baseline gap-2">
                    <span className="font-mono text-lg font-bold text-amber-300">
                      {est.recommendedLabel}
                    </span>
                    <span className="text-[11px] text-stone-400">
                      IQR: <strong className="font-mono text-stone-200">{est.fairRangeLabel}</strong>
                    </span>
                  </div>
                </div>
              </div>

              <div className="flex flex-col items-end gap-1">
                <span className={`rounded-full border px-2 py-0.5 text-[10px] font-bold uppercase ${confidenceCls}`}>
                  {est.confidence} confidence
                </span>
                <span className="font-mono text-[10px] text-stone-500">
                  {est.uniqueSellers} sellers · 1 Div = {est.divineRateUsed} Ex
                  {est.outliersFiltered > 0 ? ` · ${est.outliersFiltered} outlier skipped` : ""}
                </span>
              </div>
            </div>

            <div className="grid grid-cols-3 gap-2 border-t border-white/10 pt-2 text-center">
              <div className="rounded-lg border border-emerald-500/45 bg-emerald-950/35 px-2 py-1">
                <div className="text-[9px] uppercase tracking-wider text-emerald-300 font-semibold">
                  Quick Sell
                </div>
                <div className="font-mono text-xs font-bold text-emerald-200">
                  {est.quickSellLabel}
                </div>
              </div>
              <div className="rounded-lg border border-amber-500/40 bg-amber-950/35 px-2 py-1">
                <div className="text-[9px] uppercase tracking-wider text-amber-300">
                  Fair Market
                </div>
                <div className="font-mono text-xs font-bold text-amber-200">
                  {est.recommendedLabel}
                </div>
              </div>
              <div className="rounded-lg border border-stone-800 bg-stone-950/70 px-2 py-1">
                <div className="text-[9px] uppercase tracking-wider text-sky-300">
                  Patient / High Roll
                </div>
                <div className="font-mono text-xs font-bold text-sky-200">
                  {est.patientSellLabel}
                </div>
              </div>
            </div>

            {!compact && (
              <p className="text-[10px] text-stone-400">{est.confidenceReason}</p>
            )}
          </div>
        ))}

      {/* Market Manipulation / Outlier Filter Alert */}
      {est &&
        ((est.priceFixSuspectsCount ?? 0) > 0 ||
          (est.duplicateSellerSkippedCount ?? 0) >= 2) && (
          <div className="flex items-start gap-2 rounded-xl border border-rose-500/35 bg-rose-950/30 px-3.5 py-2 text-xs text-rose-200">
            <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-rose-400" />
            <div className="min-w-0">
              <span className="font-semibold text-rose-300">
                Market Manipulation Filter Active:
              </span>{" "}
              <span className="text-rose-100/90">
                {[
                  (est.priceFixSuspectsCount ?? 0) > 0
                    ? `${est.priceFixSuspectsCount} suspected whisper price-fixer${
                        est.priceFixSuspectsCount === 1 ? "" : "s"
                      }`
                    : null,
                  (est.duplicateSellerSkippedCount ?? 0) >= 2
                    ? `${est.duplicateSellerSkippedCount} duplicate-seller cartel listing${
                        est.duplicateSellerSkippedCount === 1 ? "" : "s"
                      }`
                    : null,
                ]
                  .filter(Boolean)
                  .join(" and ")}{" "}
                excluded from the recommended price.
              </span>
            </div>
          </div>
        )}

      {/* Clean summary header */}
      <div className="rounded-xl border border-stone-800 bg-stone-900/60 px-3.5 py-2.5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex flex-wrap items-center gap-2 text-xs">
            <span className="font-bold text-stone-100">
              {result.total.toLocaleString()} results
            </span>
            <span className="inline-flex items-center gap-1 rounded-full border border-emerald-500/30 bg-emerald-950/60 px-2 py-0.5 text-[10px] font-medium text-emerald-300">
              <Zap className="h-2.5 w-2.5" />
              {statusBadgeText(result.statusOption)}
            </span>
            {result.cached && (
              <span className="inline-flex items-center gap-1 rounded-full border border-sky-500/30 bg-sky-950/70 px-2 py-0.5 text-[10px] text-sky-300">
                <Database className="h-2.5 w-2.5" /> Cached
              </span>
            )}
            {est?.avgSimilarityPct != null && (
              <span
                title="Local weighted similarity across all affixes, elemental resistances, and breakpoints"
                className={`inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-[10px] font-medium ${
                  est.avgSimilarityPct >= 75
                    ? "border-emerald-500/30 bg-emerald-950/50 text-emerald-300"
                    : est.avgSimilarityPct >= 55
                    ? "border-amber-500/30 bg-amber-950/50 text-amber-300"
                    : "border-stone-700 bg-stone-900 text-stone-400"
                }`}
              >
                Avg Match {Math.round(est.avgSimilarityPct)}%
              </span>
            )}
            {result.simplificationNote && (
              <span className="inline-flex items-center gap-1 rounded-full border border-amber-500/30 bg-amber-950/40 px-2 py-0.5 text-[10px] text-amber-300">
                {result.simplificationNote}
              </span>
            )}
          </div>

          <div className="flex items-center gap-1.5">
            {hasSimilarity && (
              <div className="inline-flex rounded-md border border-stone-700 bg-stone-950 p-0.5 text-[10px]">
                <button
                  type="button"
                  onClick={() => setSortBy("price")}
                  className={`rounded px-2 py-0.5 font-medium cursor-pointer transition-colors ${
                    sortBy === "price"
                      ? "bg-amber-500/20 text-amber-200"
                      : "text-stone-400 hover:text-stone-200"
                  }`}
                >
                  Real Price
                </button>
                <button
                  type="button"
                  onClick={() => setSortBy("match")}
                  className={`rounded px-2 py-0.5 font-medium cursor-pointer transition-colors ${
                    sortBy === "match"
                      ? "bg-emerald-500/20 text-emerald-200"
                      : "text-stone-400 hover:text-stone-200"
                  }`}
                >
                  Best Match %
                </button>
              </div>
            )}
            {result.listings.length > 0 && (
              <button
                onClick={() => setExpandedAll((v) => !v)}
                className="inline-flex items-center gap-1 rounded-md border border-stone-700 bg-stone-950 px-2 py-1 text-[11px] text-stone-300 hover:text-stone-100 cursor-pointer"
              >
                {expandedAll ? <ChevronUp className="h-3 w-3" /> : <ChevronDown className="h-3 w-3" />}
                <span>{expandedAll ? "Collapse" : "Expand mods"}</span>
              </button>
            )}
            <button
              onClick={() => onOpenExternal(result.tradeUrl)}
              className="inline-flex items-center gap-1 rounded-md border border-amber-500/40 bg-amber-950/40 px-2.5 py-1 text-xs font-medium text-amber-200 hover:bg-amber-900/50 transition-colors cursor-pointer"
            >
              <span>Open Trade</span>
              <ExternalLink className="h-3 w-3" />
            </button>
          </div>
        </div>

        {priceOverview && (
          <div className="mt-2 flex flex-wrap items-center justify-between gap-2 border-t border-stone-800/80 pt-2 text-[11px]">
            <span className="text-stone-400">
              Starts at{" "}
              <strong className="font-mono text-amber-300">{priceOverview.cheapest}</strong>
            </span>
            <span className="text-stone-500">
              Top {priceOverview.sampleSize}: {priceOverview.breakdown}
            </span>
          </div>
        )}
      </div>

      {searchRequest && (
        <SearchParamsCard
          request={searchRequest}
          item={searchItem}
          complexityLevel={result.queryComplexityLevel ?? 0}
          searchMode={searchMode}
          compact={compact}
        />
      )}

      {result.total <= 2 && onBroadenSearch && (
        <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-amber-500/30 bg-amber-950/20 px-3.5 py-2.5 text-xs">
          <span className="text-amber-200/90">
            Very few matches ({result.total}). Broaden rolls by 10% and relax secondary mods?
          </span>
          <button
            type="button"
            onClick={onBroadenSearch}
            disabled={broadening}
            className="inline-flex items-center gap-1.5 rounded-md border border-amber-400/50 bg-amber-500/20 px-2.5 py-1 text-[11px] font-semibold text-amber-200 hover:bg-amber-500/30 disabled:opacity-50 cursor-pointer"
          >
            <SlidersHorizontal className="h-3 w-3" />
            <span>{broadening ? "Broadening..." : "Broaden Search (1 Query)"}</span>
          </button>
        </div>
      )}

      {result.listings.length === 0 ? (
        <div className="rounded-xl border border-stone-800 bg-stone-900/40 py-8 text-center text-xs text-stone-400">
          No {statusBadgeText(result.statusOption).toLowerCase()} listings matched your filters.
        </div>
      ) : (
        <div className="space-y-2">
          {sortedListings.map((listing) => (
            <ListingCard key={listing.id} listing={listing} defaultExpanded={expandedAll} />
          ))}
        </div>
      )}
    </div>
  );
}

function ListingCard({
  listing,
  defaultExpanded,
}: {
  listing: TradeListing;
  defaultExpanded: boolean;
}) {
  const [openOverride, setOpenOverride] = useState<boolean | null>(null);
  const [imgFailed, setImgFailed] = useState(false);
  const expanded = openOverride ?? defaultExpanded;

  const totalMods =
    listing.implicitMods.length +
    listing.enchantMods.length +
    listing.runeMods.length +
    listing.fracturedMods.length +
    listing.explicitMods.length +
    listing.craftedMods.length +
    listing.desecratedMods.length;

  const quickProps: Array<{ label: string; value: string; accent?: string }> = [];
  if (listing.totalDps && listing.totalDps > 0) {
    quickProps.push({
      label: "DPS",
      value: listing.totalDps.toFixed(1),
      accent: "text-amber-200 border-amber-500/30 bg-amber-950/40",
    });
  }
  if (listing.physicalDps && listing.physicalDps > 0) {
    quickProps.push({ label: "pDPS", value: listing.physicalDps.toFixed(1) });
  }
  if (listing.elementalDps && listing.elementalDps > 0) {
    quickProps.push({ label: "eDPS", value: listing.elementalDps.toFixed(1) });
  }
  if (listing.armour) quickProps.push({ label: "AR", value: String(listing.armour) });
  if (listing.evasion) quickProps.push({ label: "EV", value: String(listing.evasion) });
  if (listing.energyShield) quickProps.push({ label: "ES", value: String(listing.energyShield) });
  if (listing.spirit) {
    quickProps.push({
      label: "Spirit",
      value: String(listing.spirit),
      accent: "text-amber-200 border-amber-500/30 bg-amber-950/30",
    });
  }

  return (
    <div className="rounded-xl border border-stone-800 bg-stone-950/80 overflow-hidden">
      <button
        type="button"
        onClick={() => setOpenOverride(!expanded)}
        className="flex w-full items-center justify-between gap-3 px-3.5 py-2.5 text-left hover:bg-stone-900/50 transition-colors cursor-pointer"
      >
        {listing.icon && !imgFailed && (
          <div className="relative flex h-20 w-20 shrink-0 items-center justify-center rounded-xl border border-stone-700/80 bg-gradient-to-b from-stone-900 via-stone-950 to-black p-1.5 shadow-inner">
            <img
              src={listing.icon}
              alt={listing.baseType || listing.itemName}
              loading="lazy"
              referrerPolicy="no-referrer"
              onError={() => setImgFailed(true)}
              className="max-h-full max-w-full object-contain drop-shadow-[0_0_8px_rgba(0,0,0,0.9)]"
            />
            {listing.socketsCount > 0 && (
              <div className="absolute inset-0 flex flex-wrap items-center justify-center gap-1 p-1 pointer-events-none">
                {Array.from({ length: listing.socketsCount }, (_, idx) => {
                  const rune = listing.socketedRunes.find((r) => r.socketIndex === idx);
                  return (
                    <div
                      key={idx}
                      title={rune ? `Socketed: ${rune.name}` : "Empty Rune Socket"}
                      className={`flex h-6 w-6 items-center justify-center rounded-full border-2 shadow-[0_0_6px_rgba(0,0,0,0.95)] ${
                        rune
                          ? "border-cyan-400/90 bg-cyan-950/90"
                          : "border-stone-400/85 bg-black/75"
                      }`}
                    >
                      {rune?.icon ? (
                        <img
                          src={rune.icon}
                          alt={rune.name}
                          referrerPolicy="no-referrer"
                          className="h-4 w-4 object-contain"
                        />
                      ) : rune ? (
                        <span className="h-2.5 w-2.5 rounded-full bg-cyan-300 shadow-[0_0_6px_rgba(103,232,249,0.9)]" />
                      ) : (
                        <span className="h-2.5 w-2.5 rounded-full bg-black/80 ring-1 ring-stone-600/70" />
                      )}
                    </div>
                  );
                })}
              </div>
            )}
          </div>
        )}

        <div className="min-w-0 flex-1 space-y-1">
          <div className="flex flex-wrap items-baseline gap-x-2 gap-y-0.5">
            <span className="text-[13px] font-semibold text-stone-100">
              {listing.itemName || listing.baseType}
            </span>
            {listing.itemName && listing.baseType && listing.itemName !== listing.baseType && (
              <span className="text-[11px] text-stone-400">{listing.baseType}</span>
            )}
          </div>

          <div className="flex flex-wrap items-center gap-1.5 text-[10px]">
            {listing.itemLevel !== null && (
              <span className="rounded bg-stone-900 px-1.5 py-px font-mono text-stone-400">
                iLvl {listing.itemLevel}
              </span>
            )}
            {listing.quality !== null && listing.quality > 0 && (
              <span className="font-mono text-sky-300">Q+{listing.quality}%</span>
            )}
            {listing.socketsCount > 0 && (
              <span
                className={`inline-flex items-center gap-1 rounded border px-1.5 py-px font-mono ${
                  listing.socketedRunes.length > 0
                    ? "border-cyan-500/40 bg-cyan-950/50 text-cyan-200"
                    : "border-stone-700 bg-stone-900 text-stone-300"
                }`}
                title={
                  listing.socketedRunes.length > 0
                    ? listing.socketedRunes.map((r) => r.name).join(", ")
                    : "Empty rune socket(s)"
                }
              >
                {listing.socketedRunes.length > 0
                  ? `${listing.socketedRunes.length}/${listing.socketsCount} Runes`
                  : `${listing.socketsCount} Empty Socket${listing.socketsCount === 1 ? "" : "s"}`}
              </span>
            )}
            {listing.socketedRunes.length > 0 &&
              listing.socketedRunes.map((r, i) => (
                <span
                  key={`rune-pill-${i}`}
                  className="inline-flex items-center gap-1 rounded border border-cyan-500/30 bg-cyan-950/30 px-1.5 py-px text-cyan-200"
                >
                  {r.icon && (
                    <img
                      src={r.icon}
                      alt={r.name}
                      referrerPolicy="no-referrer"
                      className="h-3 w-3 object-contain"
                    />
                  )}
                  <span>{r.name}</span>
                </span>
              ))}
            {listing.corrupted && (
              <span className="rounded bg-rose-950/80 border border-rose-500/30 px-1 font-bold text-rose-300">
                CORR
              </span>
            )}
            {quickProps.map((p) => (
              <span
                key={p.label}
                className={`inline-flex items-center gap-1 rounded border px-1.5 py-px font-mono ${
                  p.accent ?? "border-stone-800 bg-stone-900 text-stone-300"
                }`}
              >
                <span className="text-stone-500 font-sans">{p.label}</span>
                <span>{p.value}</span>
              </span>
            ))}
          </div>
        </div>

        <div className="text-right shrink-0">
          <div className="flex items-center justify-end gap-1.5">
            {listing.similarityScore != null && (
              <span
                title={
                  listing.matchedTraits && listing.matchedTraits.length > 0
                    ? `Matched: ${listing.matchedTraits.join(" · ")}`
                    : "Local weighted similarity score"
                }
                className={`rounded border px-1.5 py-0.5 font-mono text-[10px] font-semibold ${
                  listing.similarityScore >= 75
                    ? "border-emerald-500/40 bg-emerald-950/50 text-emerald-300"
                    : listing.similarityScore >= 50
                    ? "border-amber-500/35 bg-amber-950/40 text-amber-300"
                    : "border-stone-700 bg-stone-900 text-stone-500"
                }`}
              >
                {Math.round(listing.similarityScore)}% match
              </span>
            )}
            <div
              className={`rounded-md border px-2.5 py-0.5 font-mono text-xs font-bold ${
                listing.outlierTag === "suspected_price_fix" ||
                listing.outlierTag === "low_similarity"
                  ? "border-rose-500/40 bg-rose-950/40 text-rose-300 line-through"
                  : "border-amber-500/40 bg-amber-950/50 text-amber-300"
              }`}
            >
              {formatPriceLabel(listing.priceAmount, listing.priceCurrency)}
            </div>
          </div>
          {listing.outlierTag === "low_similarity" && (
            <div className="mt-0.5 text-[9px] font-semibold text-stone-400">
              Low match (excluded)
            </div>
          )}
          {listing.outlierTag === "suspected_price_fix" && (
            <div className="mt-0.5 inline-flex items-center gap-0.5 text-[9px] font-semibold text-rose-400">
              <AlertTriangle className="h-2.5 w-2.5" />
              <span>Whisper Price-Fix</span>
            </div>
          )}
          {listing.outlierTag === "fresh_snipe" && (
            <div className="mt-0.5 text-[9px] font-semibold text-emerald-400">
              Fresh Snipe (&lt;20m)
            </div>
          )}
          {listing.outlierTag === "duplicate_seller" && (
            <div className="mt-0.5 text-[9px] text-stone-500">Duplicate seller</div>
          )}
          {listing.outlierTag === "stale_listing" && (
            <div className="mt-0.5 text-[9px] text-stone-500">Stale listing</div>
          )}
          <div className="mt-1 flex items-center justify-end gap-1 text-[10px] text-stone-500">
            <span>{formatRelativeTime(listing.indexedAt)}</span>
            {totalMods > 0 &&
              (expanded ? <ChevronUp className="h-3 w-3" /> : <ChevronDown className="h-3 w-3" />)}
          </div>
        </div>
      </button>

      {expanded && totalMods > 0 && (
        <div className="border-t border-outline-variant bg-surface-container-lowest px-3.5 py-2.5 space-y-1">
          {listing.enchantMods.map((m, i) => (
            <ModLine key={`enc-${i}`} mod={m} tag="ENC" color="text-teal-300" />
          ))}
          {listing.runeMods.map((m, i) => (
            <ModLine key={`rune-${i}`} mod={m} tag="RUNE" color="text-cyan-300" />
          ))}
          {listing.implicitMods.map((m, i) => (
            <ModLine key={`imp-${i}`} mod={m} tag="IMP" color="text-amber-200/90" />
          ))}
          {listing.fracturedMods.map((m, i) => (
            <ModLine key={`frac-${i}`} mod={m} tag="FRAC" color="text-yellow-200" />
          ))}
          {listing.explicitMods.map((m, i) => (
            <ModLine key={`exp-${i}`} mod={m} color="text-stone-200" />
          ))}
          {listing.craftedMods.map((m, i) => (
            <ModLine key={`cr-${i}`} mod={m} tag="CRAFT" color="text-indigo-300" />
          ))}
          {listing.desecratedMods.map((m, i) => (
            <ModLine key={`des-${i}`} mod={m} tag="DESEC" color="text-lime-300" />
          ))}
        </div>
      )}
    </div>
  );
}

function ModLine({ mod, tag, color }: { mod: ListingMod; tag?: string; color: string }) {
  const tierCls = mod.tier?.startsWith("P")
    ? "bg-blue-950/80 text-blue-300 border-blue-500/30"
    : mod.tier?.startsWith("S")
    ? "bg-purple-950/80 text-purple-300 border-purple-500/30"
    : "bg-stone-800 text-stone-300 border-stone-700";

  return (
    <div className="flex items-center justify-between gap-2 text-[11px] leading-snug">
      <div className="flex min-w-0 items-center gap-1.5">
        {tag && (
          <span className="rounded bg-stone-800 px-1 py-px text-[9px] font-bold uppercase text-stone-400 shrink-0">
            {tag}
          </span>
        )}
        {mod.tier && (
          <span
            title={mod.name ?? undefined}
            className={`rounded border px-1 py-px font-mono text-[9px] font-bold shrink-0 ${tierCls}`}
          >
            {mod.tier}
          </span>
        )}
        <span className={`truncate ${color}`}>{mod.text}</span>
      </div>
      {mod.range && (
        <span className="font-mono text-[10px] text-stone-500 shrink-0">[{mod.range}]</span>
      )}
    </div>
  );
}
