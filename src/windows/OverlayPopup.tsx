import { useCallback, useEffect, useMemo, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  ChevronDown,
  ChevronUp,
  Compass,
  Grid,
  GripHorizontal,
  Maximize2,
  MessageSquare,
  Pin,
  PinOff,
  Search,
  SlidersHorizontal,
  Sparkles,
  X,
} from "lucide-react";
import {
  api,
  emitItemValued,
  onBuildLibraryUpdated,
  onConfigUpdated,
  onItemParsed,
  onOverlayBuildFocus,
  onStashPickList,
  onTradeWhisper,
  onZoneChanged,
} from "../core/bridge/tauriBridge";
import { RateLimitBadge } from "../core/components/RateLimitBadge";
import { useTradePricing } from "../core/hooks/useTradePricing";
import { ItemHeader } from "../features/price-checker/components/ItemHeader";
import { QuickVerdictBanner } from "../features/price-checker/components/QuickVerdictBanner";
import { ItemInsightsAccordion } from "../features/price-checker/components/ItemInsightsAccordion";
import { ModifierRow } from "../features/price-checker/components/ModifierRow";
import { SearchParamsCard } from "../features/price-checker/components/SearchParamsCard";
import { TradeResults } from "../features/price-checker/components/TradeResults";
import type { WaystoneSafetyReport } from "../features/price-checker/components/WaystoneSafetyCard";
import { OverlayBuildCard } from "../features/build-guide/components/OverlayBuildCard";
import type { BuildUpgradeReport } from "../features/build-guide/components/BuildCompareCard";
import { OverlayTradeWhisperCard } from "../features/stash-valuator/components/OverlayTradeWhisperCard";
import { OverlayPickListView } from "./components/OverlayPickListView";
import type {
  AppConfig,
  BuildLibraryState,
  OverlayPickListPayload,
  ParsedItem,
  PriceEstimate,
  RateLimitSnapshot,
  TradeStatusOption,
  TradeWhisperEvent,
  ZoneTrackerState,
} from "../core/types";

function mergeWhispers(
  existing: TradeWhisperEvent[],
  incoming: TradeWhisperEvent[]
): TradeWhisperEvent[] {
  const seen = new Set<string>();
  const merged: TradeWhisperEvent[] = [];
  for (const w of [...incoming, ...existing]) {
    if (!w.id || seen.has(w.id)) continue;
    seen.add(w.id);
    merged.push(w);
    if (merged.length >= 10) break;
  }
  return merged;
}

export function OverlayPopup() {
  const [overlayMode, setOverlayMode] = useState<"item" | "picklist" | "build" | "trade">("item");
  const [pickList, setPickList] = useState<OverlayPickListPayload | null>(null);
  const [pickedIds, setPickedIds] = useState<Record<string, boolean>>({});
  const [whispers, setWhispers] = useState<TradeWhisperEvent[]>([]);
  const [buildLibrary, setBuildLibrary] = useState<BuildLibraryState>({
    activeBuildId: null,
    builds: [],
  });
  const [zoneState, setZoneState] = useState<ZoneTrackerState | null>(null);
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [item, setItem] = useState<ParsedItem | null>(null);
  const [waystoneReport, setWaystoneReport] = useState<WaystoneSafetyReport | null>(null);
  const [buildReport, setBuildReport] = useState<BuildUpgradeReport | null>(null);
  const [rateLimit, setRateLimit] = useState<RateLimitSnapshot | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [filtersOpen, setFiltersOpen] = useState(false);

  const handleValued = useCallback(
    (valuedItem: ParsedItem, priceEstimate: PriceEstimate, source: "auto" | "custom") => {
      emitItemValued({ item: valuedItem, priceEstimate, source }).catch(() => {});
    },
    []
  );

  const pricing = useTradePricing({
    item,
    league: config?.league,
    defaultStatusOption: "securable",
    onRateLimitUpdate: setRateLimit,
    onError: setErrorMsg,
    onValued: handleValued,
  });

  const { resetForItem, toggles, setToggles, selections, setSelections } = pricing;

  const loadItem = useCallback(
    (next: ParsedItem) => {
      setItem(next);
      resetForItem(next);
      setErrorMsg(null);
      setFiltersOpen(false);
    },
    [resetForItem]
  );

  const activeBuild = useMemo(() => {
    if (buildLibrary.builds.length === 0) return null;
    if (buildLibrary.activeBuildId) {
      const found = buildLibrary.builds.find((b) => b.id === buildLibrary.activeBuildId);
      if (found) return found;
    }
    return buildLibrary.builds[0];
  }, [buildLibrary]);

  const handleToggleBuildMilestone = useCallback((buildId: string, milestoneId: string) => {
    api
      .toggleBuildMilestone(buildId, milestoneId)
      .then(setBuildLibrary)
      .catch(() => {});
  }, []);

  useEffect(() => {
    Promise.all([
      api.getConfig(),
      api.getRateLimitStatus(),
      api.getHistory(),
      api.getBuildLibrary(),
      api.getZoneTrackerState(),
    ])
      .then(([cfg, rl, hist, lib, zs]) => {
        setConfig(cfg);
        setRateLimit(rl);
        if (hist.length > 0) loadItem(hist[0]);
        setBuildLibrary(lib);
        setZoneState(zs);
        if (zs.recentWhispers && zs.recentWhispers.length > 0) {
          setWhispers((prev) => mergeWhispers(prev, zs.recentWhispers ?? []));
        }
      })
      .catch(() => {});

    const unlistenItem = onItemParsed((next) => {
      loadItem(next);
      setOverlayMode("item");
    });
    const unlistenCfg = onConfigUpdated(setConfig);
    const unlistenPick = onStashPickList((payload) => {
      setPickList(payload);
      setPickedIds({});
      setOverlayMode("picklist");
    });
    const unlistenBuildLib = onBuildLibraryUpdated(setBuildLibrary);
    const unlistenZone = onZoneChanged((zs) => {
      setZoneState(zs);
      if (zs.recentWhispers && zs.recentWhispers.length > 0) {
        setWhispers((prev) => mergeWhispers(prev, zs.recentWhispers ?? []));
      }
    });
    const unlistenWhisper = onTradeWhisper((whisper) => {
      setWhispers((prev) => mergeWhispers(prev, [whisper]));
    });
    const unlistenBuildFocus = onOverlayBuildFocus(() => {
      setOverlayMode("build");
    });

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        api.hideCurrentWindow().catch(() => {});
      }
    };
    window.addEventListener("keydown", onKeyDown);

    return () => {
      window.removeEventListener("keydown", onKeyDown);
      unlistenItem.then((fn) => fn());
      unlistenCfg.then((fn) => fn());
      unlistenPick.then((fn) => fn());
      unlistenBuildLib.then((fn) => fn());
      unlistenZone.then((fn) => fn());
      unlistenWhisper.then((fn) => fn());
      unlistenBuildFocus.then((fn) => fn());
    };
  }, [loadItem]);

  useEffect(() => {
    if (!item) {
      setWaystoneReport(null);
      setBuildReport(null);
      return;
    }
    let cancelled = false;
    api
      .evaluateWaystoneSafety(item)
      .then((res) => {
        if (!cancelled) setWaystoneReport(res);
      })
      .catch(() => {
        if (!cancelled) setWaystoneReport(null);
      });
    api
      .compareItemWithActiveBuild(item)
      .then((res) => {
        if (!cancelled) setBuildReport(res);
      })
      .catch(() => {
        if (!cancelled) setBuildReport(null);
      });
    return () => {
      cancelled = true;
    };
  }, [item]);

  const handleTogglePin = useCallback(() => {
    if (!config) return;
    const nextConfig: AppConfig = {
      ...config,
      overlayPinned: !config.overlayPinned,
    };
    setConfig(nextConfig);
    api.updateConfig(nextConfig).then(setConfig).catch(() => {});
  }, [config]);

  // Poll rate-limit status while cooling down / circuit open so the overlay auto-recovers.
  const isRateLimitCooling = Boolean(
    rateLimit && (rateLimit.status !== "ready" || rateLimit.waitSeconds > 0)
  );
  useEffect(() => {
    if (!isRateLimitCooling) return;
    const id = window.setInterval(() => {
      api
        .getRateLimitStatus()
        .then(setRateLimit)
        .catch(() => {});
    }, 1000);
    return () => window.clearInterval(id);
  }, [isRateLimitCooling]);

  const rateLimitBlocked = Boolean(
    rateLimit && (rateLimit.status === "circuit_open" || rateLimit.waitSeconds > 0)
  );

  const handleHeaderMouseDown = (e: React.MouseEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    const target = e.target as HTMLElement | null;
    if (target?.closest(".overlay-no-drag, button, a, input, select")) return;
    getCurrentWindow()
      .startDragging()
      .catch(() => {});
  };

  return (
    <div className="exile-brackets flex h-screen flex-col overflow-hidden rounded-none border border-primary/45 bg-surface-container-lowest/95 backdrop-blur-md">
      {/* Draggable Overlay Header */}
      <div
        data-tauri-drag-region
        onMouseDown={handleHeaderMouseDown}
        className="overlay-drag flex cursor-move select-none items-center justify-between border-b border-outline-variant bg-surface-container-lowest px-3 py-2"
      >
        <div
          data-tauri-drag-region
          className="flex items-center gap-2 font-display text-sm font-medium text-primary"
        >
          <GripHorizontal className="h-3.5 w-3.5 text-outline" />
          <span>PoE 2 Overlay</span>
          <span className="font-mono text-[10px] font-normal uppercase text-outline">
            {config?.league ?? "Standard"}
          </span>
        </div>

        <div className="overlay-no-drag flex items-center gap-1.5">
          <div className="inline-flex rounded-md border border-stone-700 bg-stone-900 p-0.5 text-[10px]">
            <button
              type="button"
              onClick={() => setOverlayMode("item")}
              className={`rounded px-1.5 py-0.5 font-medium cursor-pointer ${
                overlayMode === "item"
                  ? "bg-amber-500/20 text-amber-200"
                  : "text-stone-400 hover:text-stone-200"
              }`}
            >
              Item
            </button>
            <button
              type="button"
              onClick={() => setOverlayMode("build")}
              className={`inline-flex items-center gap-1 rounded px-1.5 py-0.5 font-medium cursor-pointer ${
                overlayMode === "build"
                  ? "bg-indigo-500/25 text-indigo-200"
                  : "text-stone-400 hover:text-stone-200"
              }`}
            >
              <Compass className="h-2.5 w-2.5" />
              <span>Build</span>
            </button>
            <button
              type="button"
              onClick={() => setOverlayMode("trade")}
              className={`inline-flex items-center gap-1 rounded px-1.5 py-0.5 font-medium cursor-pointer ${
                overlayMode === "trade"
                  ? "bg-amber-500/20 text-amber-200"
                  : "text-stone-400 hover:text-stone-200"
              }`}
            >
              <MessageSquare className="h-2.5 w-2.5" />
              <span>Trade</span>
              {whispers.length > 0 && (
                <span className="rounded-full bg-amber-500 px-1 text-[9px] font-bold leading-tight text-stone-950">
                  {whispers.length}
                </span>
              )}
            </button>
            {pickList && (
              <button
                type="button"
                onClick={() => setOverlayMode("picklist")}
                className={`inline-flex items-center gap-1 rounded px-1.5 py-0.5 font-medium cursor-pointer ${
                  overlayMode === "picklist"
                    ? "bg-amber-500/20 text-amber-200"
                    : "text-stone-400 hover:text-stone-200"
                }`}
              >
                <Grid className="h-2.5 w-2.5" />
                <span>Pick ({pickList.items.filter((i) => !pickedIds[i.listingId]).length})</span>
              </button>
            )}
          </div>
          <RateLimitBadge snapshot={rateLimit} compact />
          <button
            type="button"
            onClick={handleTogglePin}
            disabled={!config}
            title={
              config?.overlayPinned
                ? "Overlay Pinned (click to enable Auto-Hide)"
                : "Auto-Hide Enabled (click to Pin overlay)"
            }
            className={`rounded p-1 cursor-pointer ${
              config?.overlayPinned
                ? "bg-amber-500/20 text-amber-300 hover:bg-amber-500/30"
                : "text-stone-400 hover:bg-stone-800 hover:text-stone-100"
            }`}
          >
            {config?.overlayPinned ? (
              <Pin className="h-3.5 w-3.5" />
            ) : (
              <PinOff className="h-3.5 w-3.5" />
            )}
          </button>
          <button
            onClick={() => api.showMainWindow()}
            title="Open Full Dashboard"
            className="rounded p-1 text-stone-400 hover:bg-stone-800 hover:text-stone-100 cursor-pointer"
          >
            <Maximize2 className="h-3.5 w-3.5" />
          </button>
          <button
            onClick={() => api.hideCurrentWindow()}
            title="Hide Overlay (Esc)"
            className="rounded p-1 text-stone-400 hover:bg-rose-950 hover:text-rose-300 cursor-pointer"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      <div className="min-h-0 flex-1 overflow-y-auto p-3 space-y-2.5">
        {overlayMode === "build" ? (
          <OverlayBuildCard
            activeBuild={activeBuild}
            zoneState={zoneState}
            onToggleMilestone={handleToggleBuildMilestone}
          />
        ) : overlayMode === "trade" ? (
          <OverlayTradeWhisperCard
            whispers={whispers}
            onDismiss={(id) =>
              setWhispers((prev) => prev.filter((w) => w.id !== id))
            }
            onClearAll={() => setWhispers([])}
          />
        ) : overlayMode === "picklist" && pickList ? (
          <OverlayPickListView
            pickList={pickList}
            pickedIds={pickedIds}
            onTogglePicked={(listingId) =>
              setPickedIds((prev) => ({
                ...prev,
                [listingId]: !prev[listingId],
              }))
            }
          />
        ) : !item ? (
          <div className="flex h-full flex-col items-center justify-center p-6 text-center text-xs text-stone-400">
            <p className="font-medium text-stone-200">No item copied yet</p>
            <p className="mt-1">
              Hover an item in PoE 2 and press{" "}
              <kbd className="rounded bg-stone-800 px-1 py-0.5 font-mono text-amber-300">
                Ctrl+Alt+C
              </kbd>
              .
            </p>
          </div>
        ) : (
          <>
            <ItemHeader item={item} compact />

            <QuickVerdictBanner
              item={item}
              tradeResult={pricing.tradeResult}
              economyHint={pricing.economyHint}
              minSellValueExalted={config?.minStashValueExalted ?? 5}
              searching={pricing.searching}
              rateLimitOpen={rateLimit?.status === "circuit_open"}
              polishRoi={pricing.polishRoi}
              checkingPolishRoi={pricing.checkingPolishRoi}
              onAutoPrice={pricing.handleAutoPrice}
              onApplyCraftPreset={pricing.handleApplyCraftPreset}
              onComparePolishRoi={pricing.handleComparePolishRoi}
              compact
            />

            <ItemInsightsAccordion
              item={item}
              waystoneReport={waystoneReport}
              buildReport={buildReport}
              jackpotInspection={pricing.jackpotInspection}
              inspectingJackpots={pricing.inspectingJackpots}
              polishRoi={pricing.polishRoi}
              checkingPolishRoi={pricing.checkingPolishRoi}
              rateLimitDisabled={rateLimit?.status === "circuit_open"}
              onInspectJackpots={pricing.handleInspectCorruptedJackpots}
              onOpenExternal={(url) => api.openOfficialTradeUrl(url)}
              onApplyCraftPreset={pricing.handleApplyCraftPreset}
              onComparePolishRoi={pricing.handleComparePolishRoi}
              showOverlayCrafting
              league={config?.league ?? "Standard"}
              onOpenDashboard={() => api.showMainWindow()}
              compact
            />

            {errorMsg && (
              <div className="rounded-lg border border-rose-500/40 bg-rose-950/60 px-2.5 py-1.5 text-[11px] text-rose-200">
                {errorMsg}
              </div>
            )}

            {/* Primary 2-second action bar: Auto-Price + Collapsible Filters & Mods */}
            <div className="flex items-stretch gap-1.5">
              <button
                type="button"
                onClick={pricing.handleAutoPrice}
                disabled={pricing.searching || rateLimitBlocked}
                className="flex flex-1 items-center justify-center gap-1.5 rounded-none border border-primary bg-primary px-3 py-2 font-mono text-xs font-bold uppercase tracking-wider text-on-primary hover:bg-secondary disabled:opacity-50 transition-colors cursor-pointer"
                title="Searches top 3 priority filters + equipment stats and scores all 4–6 modifiers locally"
              >
                <Sparkles className="h-3.5 w-3.5" />
                <span>{pricing.searching ? "Pricing..." : "Auto-Price"}</span>
              </button>
              <button
                type="button"
                onClick={() => setFiltersOpen((v) => !v)}
                aria-expanded={filtersOpen}
                className={`inline-flex items-center justify-center gap-1 border px-2.5 py-2 text-[11px] font-medium transition-colors cursor-pointer ${
                  filtersOpen
                    ? "border-amber-500/45 bg-amber-950/35 text-amber-200"
                    : "border-stone-800 bg-stone-900/80 text-stone-300 hover:border-stone-700 hover:text-stone-100"
                }`}
                title="Toggle modifier checklist, smart filters, listing status, and custom search"
              >
                <SlidersHorizontal className="h-3 w-3" />
                <span>Filters &amp; Mods ({item.modifiers.length})</span>
                {filtersOpen ? (
                  <ChevronUp className="h-3 w-3 opacity-75" />
                ) : (
                  <ChevronDown className="h-3 w-3 opacity-75" />
                )}
              </button>
            </div>

            {filtersOpen && (
              <div className="space-y-2 border border-stone-800 bg-stone-950/60 p-2">
                {item.modifiers.length > 0 && (
                  <div className="space-y-1">
                    {item.modifiers.map((mod) => (
                      <ModifierRow
                        key={mod.id}
                        modifier={mod}
                        selection={selections[mod.id] ?? { enabled: false, min: "" }}
                        plan={pricing.modPlanMap.get(mod.id)}
                        onChange={(next) =>
                          setSelections((prev) => ({ ...prev, [mod.id]: next }))
                        }
                        compact
                      />
                    ))}
                  </div>
                )}

                {/* Compact active Smart Equipment / Base filters bar */}
                <div className="flex flex-wrap items-center gap-1.5 border border-stone-800/80 bg-stone-950/70 px-2 py-1.5 text-[10px]">
                  <span className="font-semibold uppercase tracking-wider text-stone-500 mr-0.5">
                    Active:
                  </span>

                  {item.rarity !== "unique" && item.valuation?.smartFilters.categoryFilter && (
                    <button
                      type="button"
                      onClick={() =>
                        setToggles((p) => ({ ...p, useCategorySearch: !p.useCategorySearch }))
                      }
                      className="rounded border border-amber-500/40 bg-amber-950/50 px-1.5 py-0.5 font-medium text-amber-200 cursor-pointer"
                    >
                      {toggles.useCategorySearch
                        ? `Slot: ${item.itemClass}`
                        : `Base: ${item.baseType}`}
                    </button>
                  )}

                  {item.rarity === "normal" && (
                    <button
                      type="button"
                      onClick={() =>
                        setToggles((p) => ({
                          ...p,
                          rarityFilter: p.rarityFilter === "normal" ? null : "normal",
                        }))
                      }
                      className={`rounded border px-1.5 py-0.5 font-medium cursor-pointer ${
                        toggles.rarityFilter === "normal"
                          ? "border-amber-500/50 bg-amber-950/60 text-amber-200"
                          : "border-stone-800 bg-stone-900 text-stone-500"
                      }`}
                    >
                      Rarity: Normal
                    </button>
                  )}

                  <button
                    type="button"
                    onClick={() =>
                      setToggles((p) => ({
                        ...p,
                        corruptedFilter: p.corruptedFilter === null ? item.flags.corrupted : null,
                      }))
                    }
                    className={`rounded border px-1.5 py-0.5 cursor-pointer ${
                      toggles.corruptedFilter !== null
                        ? "border-stone-700 bg-stone-900 text-stone-200"
                        : "border-stone-800 bg-stone-900 text-stone-500"
                    }`}
                  >
                    Corrupted:{" "}
                    {toggles.corruptedFilter !== null
                      ? toggles.corruptedFilter
                        ? "Yes"
                        : "No"
                      : "Any"}
                  </button>

                  {item.itemLevel !== null && (
                    <button
                      type="button"
                      onClick={() => setToggles((p) => ({ ...p, useMinIlvl: !p.useMinIlvl }))}
                      className={`rounded border px-1.5 py-0.5 font-mono cursor-pointer ${
                        toggles.useMinIlvl
                          ? "border-amber-500/50 bg-amber-950/50 text-amber-200"
                          : "border-stone-800 bg-stone-900 text-stone-500"
                      }`}
                    >
                      iLvl ≥ {toggles.minIlvlValue ?? item.itemLevel}
                    </button>
                  )}

                  {(item.valuation?.smartFilters.minTotalDps ||
                    item.valuation?.smartFilters.minPhysicalDps) && (
                    <button
                      type="button"
                      onClick={() => setToggles((p) => ({ ...p, useMinDps: !p.useMinDps }))}
                      className={`rounded border px-1.5 py-0.5 font-mono cursor-pointer ${
                        toggles.useMinDps
                          ? "border-amber-500/50 bg-amber-950/50 text-amber-200"
                          : "border-stone-800 bg-stone-900 text-stone-500"
                      }`}
                    >
                      {item.valuation.smartFilters.minPhysicalDps
                        ? `pDPS ≥ ${item.valuation.smartFilters.minPhysicalDps}`
                        : `DPS ≥ ${item.valuation.smartFilters.minTotalDps}`}
                    </button>
                  )}

                  {(item.valuation?.smartFilters.minArmour ||
                    item.valuation?.smartFilters.minEvasion ||
                    item.valuation?.smartFilters.minEnergyShield) && (
                    <button
                      type="button"
                      onClick={() =>
                        setToggles((p) => ({ ...p, useMinDefence: !p.useMinDefence }))
                      }
                      className={`rounded border px-1.5 py-0.5 font-mono cursor-pointer ${
                        toggles.useMinDefence
                          ? toggles.useFinishedPolishStats
                            ? "border-emerald-500/50 bg-emerald-950/50 text-emerald-200"
                            : "border-amber-500/50 bg-amber-950/50 text-amber-200"
                          : "border-stone-800 bg-stone-900 text-stone-500"
                      }`}
                    >
                      {toggles.useFinishedPolishStats &&
                      item.valuation?.craftPotential?.finishedProjection
                        ? [
                            item.valuation.craftPotential.finishedProjection.finishedEs &&
                              `Finished ES ≥ ${Math.floor(item.valuation.craftPotential.finishedProjection.finishedEs * 0.88)}`,
                            item.valuation.craftPotential.finishedProjection.finishedEv &&
                              `Finished EV ≥ ${Math.floor(item.valuation.craftPotential.finishedProjection.finishedEv * 0.88)}`,
                            item.valuation.craftPotential.finishedProjection.finishedAr &&
                              `Finished AR ≥ ${Math.floor(item.valuation.craftPotential.finishedProjection.finishedAr * 0.88)}`,
                          ]
                            .filter(Boolean)
                            .join(" · ")
                        : [
                            item.valuation.smartFilters.minArmour &&
                              `Armour ≥ ${item.valuation.smartFilters.minArmour}`,
                            item.valuation.smartFilters.minEvasion &&
                              `Evasion ≥ ${item.valuation.smartFilters.minEvasion}`,
                            item.valuation.smartFilters.minEnergyShield &&
                              `ES ≥ ${item.valuation.smartFilters.minEnergyShield}`,
                          ]
                            .filter(Boolean)
                            .join(" · ")}
                    </button>
                  )}

                  {item.valuation?.smartFilters.minSpirit && (
                    <button
                      type="button"
                      onClick={() => setToggles((p) => ({ ...p, useMinSpirit: !p.useMinSpirit }))}
                      className={`rounded border px-1.5 py-0.5 font-mono cursor-pointer ${
                        toggles.useMinSpirit
                          ? "border-amber-500/50 bg-amber-950/50 text-amber-200"
                          : "border-stone-800 bg-stone-900 text-stone-500"
                      }`}
                    >
                      Spirit ≥ {item.valuation.smartFilters.minSpirit}
                    </button>
                  )}

                  {item.valuation?.smartFilters.pseudoResistanceMin && (
                    <button
                      type="button"
                      onClick={() => setToggles((p) => ({ ...p, usePseudoRes: !p.usePseudoRes }))}
                      className={`rounded border px-1.5 py-0.5 font-mono cursor-pointer ${
                        toggles.usePseudoRes
                          ? "border-emerald-500/50 bg-emerald-950/50 text-emerald-200"
                          : "border-stone-800 bg-stone-900 text-stone-500"
                      }`}
                    >
                      Pseudo Res ≥ {item.valuation.smartFilters.pseudoResistanceMin}%
                    </button>
                  )}

                  {item.valuation?.smartFilters.pseudoFlatAttackDamageMin && (
                    <button
                      type="button"
                      onClick={() =>
                        setToggles((p) => ({
                          ...p,
                          usePseudoFlatAttackDmg: !p.usePseudoFlatAttackDmg,
                        }))
                      }
                      className={`rounded border px-1.5 py-0.5 font-mono cursor-pointer ${
                        toggles.usePseudoFlatAttackDmg
                          ? "border-orange-500/50 bg-orange-950/50 text-orange-200"
                          : "border-stone-800 bg-stone-900 text-stone-500"
                      }`}
                    >
                      Pseudo Flat Dmg ≥ {item.valuation.smartFilters.pseudoFlatAttackDamageMin}
                    </button>
                  )}

                  {item.valuation?.smartFilters.pseudoAttributesMin && (
                    <button
                      type="button"
                      onClick={() =>
                        setToggles((p) => ({
                          ...p,
                          usePseudoAttr: !p.usePseudoAttr,
                        }))
                      }
                      className={`rounded border px-1.5 py-0.5 font-mono cursor-pointer ${
                        toggles.usePseudoAttr
                          ? "border-sky-500/50 bg-sky-950/50 text-sky-200"
                          : "border-stone-800 bg-stone-900 text-stone-500"
                      }`}
                    >
                      Pseudo Attr ≥ {item.valuation.smartFilters.pseudoAttributesMin}
                    </button>
                  )}

                  {item.socketsCount > 0 && (
                    <button
                      type="button"
                      onClick={() =>
                        setToggles((p) => ({ ...p, useMinSockets: !p.useMinSockets }))
                      }
                      className={`rounded border px-1.5 py-0.5 font-mono cursor-pointer ${
                        toggles.useMinSockets
                          ? "border-cyan-500/50 bg-cyan-950/50 text-cyan-200"
                          : "border-stone-800 bg-stone-900 text-stone-500"
                      }`}
                    >
                      Sockets ≥ {item.socketsCount}
                    </button>
                  )}
                </div>

                <div className="flex items-center gap-1.5">
                  <div className="inline-flex flex-1 rounded-lg border border-stone-800 bg-stone-950 p-0.5 text-[10px]">
                    {(
                      [
                        { id: "securable", label: "Instant" },
                        { id: "online", label: "Online" },
                        { id: "any", label: "Any" },
                      ] as Array<{ id: TradeStatusOption; label: string }>
                    ).map((opt) => (
                      <button
                        key={opt.id}
                        type="button"
                        onClick={() => pricing.setStatusOption(opt.id)}
                        className={`flex-1 rounded-md px-2 py-1 font-medium transition-colors cursor-pointer ${
                          pricing.statusOption === opt.id
                            ? "bg-amber-500/20 text-amber-200 border border-amber-500/40"
                            : "text-stone-400 hover:text-stone-200 border border-transparent"
                        }`}
                      >
                        {opt.label}
                      </button>
                    ))}
                  </div>

                  <button
                    type="button"
                    onClick={pricing.handleSearchTrade}
                    disabled={pricing.searching || rateLimitBlocked}
                    className="inline-flex items-center justify-center gap-1 border border-stone-700 bg-stone-900 px-2.5 py-1.5 text-[11px] font-medium text-stone-200 hover:border-amber-500/50 hover:text-amber-200 disabled:opacity-50 transition-colors cursor-pointer"
                    title="Search with manual checkboxes"
                  >
                    <Search className="h-3 w-3" />
                    <span>Custom</span>
                  </button>
                </div>
              </div>
            )}

            {pricing.tradeResult ? (
              <TradeResults
                result={pricing.tradeResult}
                searchRequest={pricing.lastSearchRequest}
                searchItem={item}
                searchMode={pricing.lastSearchMode}
                onOpenExternal={(url) => api.openOfficialTradeUrl(url)}
                onBroadenSearch={pricing.handleBroadenSearch}
                broadening={pricing.broadening}
                compact
                hideEstimateBanner
              />
            ) : (
              pricing.searching &&
              pricing.lastSearchRequest && (
                <SearchParamsCard
                  request={pricing.lastSearchRequest}
                  item={item}
                  searchMode={pricing.lastSearchMode}
                  searching
                  compact
                />
              )
            )}
          </>
        )}
      </div>

      <div className="border-t border-outline-variant bg-surface-container-lowest px-3 py-1 text-center text-[9px] text-stone-500">
        This product isn&apos;t affiliated with or endorsed by Grinding Gear Games in any way.
      </div>
    </div>
  );
}
