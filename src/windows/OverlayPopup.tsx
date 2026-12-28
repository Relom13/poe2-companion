import { useCallback, useEffect, useMemo, useState } from "react";
import { Check, Compass, Grid, GripHorizontal, Maximize2, Search, Sparkles, X } from "lucide-react";
import {
  api,
  emitItemValued,
  onBuildLibraryUpdated,
  onConfigUpdated,
  onItemParsed,
  onOverlayBuildFocus,
  onStashPickList,
  onZoneChanged,
} from "../core/bridge/tauriBridge";
import { RateLimitBadge } from "../core/components/RateLimitBadge";
import { useTradePricing } from "../core/hooks/useTradePricing";
import { ItemHeader } from "../features/price-checker/components/ItemHeader";
import { QuickVerdictBanner } from "../features/price-checker/components/QuickVerdictBanner";
import { ModifierRow } from "../features/price-checker/components/ModifierRow";
import { TradeResults } from "../features/price-checker/components/TradeResults";
import { BasePotentialCard } from "../features/crafting/components/BasePotentialCard";
import { CorruptionPotentialCard } from "../features/crafting/components/CorruptionPotentialCard";
import { CraftPotentialCard } from "../features/crafting/components/CraftPotentialCard";
import { OverlayCraftingCard } from "../features/crafting/components/OverlayCraftingCard";
import { OverlayBuildCard } from "../features/build-guide/components/OverlayBuildCard";
import type {
  AppConfig,
  BuildLibraryState,
  OverlayPickListPayload,
  ParsedItem,
  PriceEstimate,
  RateLimitSnapshot,
  TradeStatusOption,
  ZoneTrackerState,
} from "../core/types";

export function OverlayPopup() {
  const [overlayMode, setOverlayMode] = useState<"item" | "picklist" | "build">("item");
  const [pickList, setPickList] = useState<OverlayPickListPayload | null>(null);
  const [pickedIds, setPickedIds] = useState<Record<string, boolean>>({});
  const [buildLibrary, setBuildLibrary] = useState<BuildLibraryState>({
    activeBuildId: null,
    builds: [],
  });
  const [zoneState, setZoneState] = useState<ZoneTrackerState | null>(null);
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [item, setItem] = useState<ParsedItem | null>(null);
  const [rateLimit, setRateLimit] = useState<RateLimitSnapshot | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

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
    const unlistenZone = onZoneChanged(setZoneState);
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
      unlistenBuildFocus.then((fn) => fn());
    };
  }, [loadItem]);

  return (
    <div className="flex h-screen flex-col overflow-hidden rounded-2xl border border-amber-500/35 bg-[#12100e]/92 shadow-2xl backdrop-blur-md">
      {/* Draggable Overlay Header */}
      <div className="overlay-drag flex items-center justify-between border-b border-stone-800/80 bg-stone-950/70 px-3 py-2">
        <div className="flex items-center gap-2 text-xs font-semibold text-amber-300">
          <GripHorizontal className="h-3.5 w-3.5 text-stone-500" />
          <span>PoE 2 Overlay</span>
          <span className="font-mono text-[10px] font-normal text-stone-500">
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
        ) : overlayMode === "picklist" && pickList ? (
          <div className="space-y-2.5">
            <div className="flex items-center justify-between text-[11px]">
              <span className="font-semibold text-amber-200 truncate">
                {pickList.tabName} · ≥ {pickList.minSellExalted} Ex
              </span>
              <span className="font-mono text-[10px] text-stone-400">
                {pickList.items.filter((i) => pickedIds[i.listingId]).length}/{pickList.items.length} picked
              </span>
            </div>

            {pickList.items.length === 0 ? (
              <div className="rounded-xl border border-dashed border-stone-800 py-8 text-center text-xs text-stone-500">
                No items ≥ {pickList.minSellExalted} Ex in this tab.
              </div>
            ) : (
              <>
                <div
                  className="relative aspect-square w-full max-w-[320px] mx-auto rounded-lg border border-stone-800 bg-[#0b0a09]"
                  style={{
                    backgroundImage:
                      "linear-gradient(to right, rgba(255,255,255,0.06) 1px, transparent 1px), linear-gradient(to bottom, rgba(255,255,255,0.06) 1px, transparent 1px)",
                    backgroundSize: `${100 / pickList.gridSize}% ${100 / pickList.gridSize}%`,
                  }}
                >
                  {pickList.items.map((it) => {
                    const done = Boolean(pickedIds[it.listingId]);
                    const cellCls = done
                      ? "border-stone-700 bg-stone-900/40 opacity-30"
                      : it.isAlert
                      ? "border-rose-400 bg-rose-900/75 shadow-[0_0_8px_rgba(251,113,133,0.45)]"
                      : "border-emerald-400 bg-emerald-900/70 shadow-[0_0_8px_rgba(52,211,153,0.35)]";
                    return (
                      <button
                        key={it.listingId}
                        type="button"
                        onClick={() =>
                          setPickedIds((prev) => ({
                            ...prev,
                            [it.listingId]: !prev[it.listingId],
                          }))
                        }
                        title={`${it.name} (${it.x}, ${it.y}) — ${it.valueLabel}`}
                        style={{
                          left: `${(it.x / pickList.gridSize) * 100}%`,
                          top: `${(it.y / pickList.gridSize) * 100}%`,
                          width: `${(it.w / pickList.gridSize) * 100}%`,
                          height: `${(it.h / pickList.gridSize) * 100}%`,
                        }}
                        className={`absolute flex items-center justify-center rounded border p-0.5 cursor-pointer transition-opacity ${cellCls}`}
                      >
                        {it.icon ? (
                          <img
                            src={it.icon}
                            alt={it.name}
                            referrerPolicy="no-referrer"
                            className="max-h-full max-w-full object-contain"
                          />
                        ) : (
                          <span className="h-1.5 w-1.5 rounded-full bg-white" />
                        )}
                      </button>
                    );
                  })}
                </div>

                <div className="space-y-1">
                  {pickList.items.map((it) => {
                    const done = Boolean(pickedIds[it.listingId]);
                    return (
                      <button
                        key={it.listingId}
                        type="button"
                        onClick={() =>
                          setPickedIds((prev) => ({
                            ...prev,
                            [it.listingId]: !prev[it.listingId],
                          }))
                        }
                        className={`flex w-full items-center justify-between gap-2 rounded-lg border px-2.5 py-1.5 text-left text-[11px] cursor-pointer transition-opacity ${
                          done
                            ? "border-stone-800 bg-stone-950/50 opacity-45 line-through"
                            : it.isAlert
                            ? "border-rose-500/45 bg-rose-950/25 hover:bg-rose-950/40"
                            : "border-emerald-500/35 bg-emerald-950/15 hover:bg-emerald-950/30"
                        }`}
                      >
                        <div className="flex min-w-0 items-center gap-2">
                          <span
                            className={`flex h-4 w-4 shrink-0 items-center justify-center rounded border ${
                              done
                                ? "border-emerald-500 bg-emerald-500/30 text-emerald-300"
                                : "border-stone-600 bg-stone-900"
                            }`}
                          >
                            {done && <Check className="h-2.5 w-2.5" />}
                          </span>
                          <div className="min-w-0">
                            <div className="truncate font-semibold text-stone-100">
                              {it.name}
                            </div>
                            <div className="font-mono text-[9px] text-stone-400">
                              Pos ({it.x}, {it.y})
                              {it.badge ? ` · ${it.badge}` : ""}
                            </div>
                          </div>
                        </div>
                        <span className="shrink-0 font-mono text-[11px] font-bold text-amber-300">
                          {it.valueLabel}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </>
            )}
          </div>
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

            {item.valuation?.basePotential && (
              <BasePotentialCard report={item.valuation.basePotential} compact />
            )}

            {item.valuation?.corruptionPotential && (
              <CorruptionPotentialCard
                report={item.valuation.corruptionPotential}
                inspection={pricing.jackpotInspection}
                inspecting={pricing.inspectingJackpots}
                onInspectJackpots={pricing.handleInspectCorruptedJackpots}
                onOpenExternal={(url) => api.openOfficialTradeUrl(url)}
                disabled={rateLimit?.status === "circuit_open"}
                compact
              />
            )}

            {item.valuation?.craftPotential?.hasHiddenPotential && (
              <CraftPotentialCard
                report={item.valuation.craftPotential}
                polishRoi={pricing.polishRoi}
                checkingPolishRoi={pricing.checkingPolishRoi}
                onComparePolishRoi={pricing.handleComparePolishRoi}
                onApplyPreset={pricing.handleApplyCraftPreset}
                disabled={rateLimit?.status === "circuit_open"}
                compact
              />
            )}

            <OverlayCraftingCard
              item={item}
              league={config?.league ?? "Standard"}
              onOpenDashboard={() => api.showMainWindow()}
            />

            {errorMsg && (
              <div className="rounded-lg border border-rose-500/40 bg-rose-950/60 px-2.5 py-1.5 text-[11px] text-rose-200">
                {errorMsg}
              </div>
            )}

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
            <div className="flex flex-wrap items-center gap-1.5 rounded-lg border border-stone-800/80 bg-stone-950/70 px-2 py-1.5 text-[10px]">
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

            <div className="inline-flex w-full rounded-lg border border-stone-800 bg-stone-950 p-0.5 text-[10px]">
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

            <div className="flex gap-1.5">
              <button
                type="button"
                onClick={pricing.handleAutoPrice}
                disabled={pricing.searching || rateLimit?.status === "circuit_open"}
                className="flex flex-1 items-center justify-center gap-1.5 rounded-lg bg-amber-500 px-3 py-2 text-xs font-bold text-stone-950 hover:bg-amber-400 disabled:opacity-50 transition-colors cursor-pointer"
                title="Searches top 3 priority filters + equipment stats and scores all 4–6 modifiers locally"
              >
                <Sparkles className="h-3.5 w-3.5" />
                <span>{pricing.searching ? "Pricing..." : "Auto-Price"}</span>
              </button>
              <button
                type="button"
                onClick={pricing.handleSearchTrade}
                disabled={pricing.searching || rateLimit?.status === "circuit_open"}
                className="inline-flex items-center justify-center gap-1 rounded-lg border border-stone-700 bg-stone-900 px-2.5 py-2 text-xs font-medium text-stone-200 hover:border-amber-500/50 disabled:opacity-50 transition-colors cursor-pointer"
                title="Search with manual checkboxes"
              >
                <Search className="h-3.5 w-3.5" />
                <span>Custom</span>
              </button>
            </div>

            {pricing.tradeResult && (
              <TradeResults
                result={pricing.tradeResult}
                onOpenExternal={(url) => api.openOfficialTradeUrl(url)}
                onBroadenSearch={pricing.handleBroadenSearch}
                broadening={pricing.broadening}
                compact
              />
            )}
          </>
        )}
      </div>
    </div>
  );
}
