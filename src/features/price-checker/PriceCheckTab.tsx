import { useEffect, useState, type Dispatch, type SetStateAction } from "react";
import { Search, Sparkles } from "lucide-react";
import { api } from "../../core/bridge/tauriBridge";
import { SAMPLE_ITEMS } from "../../data/sampleItems";
import { ItemHeader } from "./components/ItemHeader";
import { QuickVerdictBanner } from "./components/QuickVerdictBanner";
import { ModifierRow } from "./components/ModifierRow";
import { SearchParamsCard } from "./components/SearchParamsCard";
import { TradeResults } from "./components/TradeResults";
import {
  WaystoneSafetyCard,
  type WaystoneSafetyReport,
} from "./components/WaystoneSafetyCard";
import {
  BuildCompareCard,
  type BuildUpgradeReport,
} from "../build-guide/components/BuildCompareCard";
import { BasePotentialCard } from "../crafting/components/BasePotentialCard";
import { CorruptionPotentialCard } from "../crafting/components/CorruptionPotentialCard";
import { CraftPotentialCard } from "../crafting/components/CraftPotentialCard";
import type { FilterPresetMode, SmartToggleState } from "./utils/valuationRequest";
import type { SearchParamMode } from "./utils/searchParamsSummary";
import type {
  CorruptedJackpotInspection,
  EconomyPriceHint,
  FilterSelection,
  MetadataStatus,
  ParsedItem,
  PolishRoiComparison,
  RateLimitSnapshot,
  TradeSearchRequest,
  TradeSearchResponse,
  TradeStatusOption,
} from "../../core/types";

interface Props {
  item: ParsedItem | null;
  metadata: MetadataStatus | null;
  rateLimit: RateLimitSnapshot | null;
  selections: Record<string, FilterSelection>;
  setSelections: Dispatch<SetStateAction<Record<string, FilterSelection>>>;
  presetMode: FilterPresetMode;
  toggles: SmartToggleState;
  setToggles: Dispatch<SetStateAction<SmartToggleState>>;
  statusOption: TradeStatusOption;
  setStatusOption: Dispatch<SetStateAction<TradeStatusOption>>;
  modPlanMap: Map<string, NonNullable<ParsedItem["valuation"]>["smartFilters"]["modifierPlans"][number]>;
  selectedFilterCount: number;
  lastSearchRequest?: TradeSearchRequest | null;
  lastSearchMode?: SearchParamMode | null;
  tradeResult: TradeSearchResponse | null;
  economyHint?: EconomyPriceHint | null;
  minSellValueExalted?: number;
  jackpotInspection: CorruptedJackpotInspection | null;
  searching: boolean;
  broadening: boolean;
  inspectingJackpots: boolean;
  polishRoi?: PolishRoiComparison | null;
  checkingPolishRoi?: boolean;
  onParseSample: (raw: string) => void;
  onRefreshMetadata: () => void;
  onApplyPreset: (preset: FilterPresetMode) => void;
  onApplyCraftPreset: (action: string) => void;
  onSetAllMatchedFilters: (enabled: boolean) => void;
  onAutoPrice: () => void;
  onSearchTrade: () => void;
  onBroadenSearch: () => void;
  onInspectCorruptedJackpots: () => void;
  onComparePolishRoi?: () => void;
}

export function PriceCheckTab({
  item,
  metadata,
  rateLimit,
  selections,
  setSelections,
  presetMode,
  toggles,
  setToggles,
  statusOption,
  setStatusOption,
  modPlanMap,
  selectedFilterCount,
  lastSearchRequest = null,
  lastSearchMode = null,
  tradeResult,
  economyHint = null,
  minSellValueExalted = 5,
  jackpotInspection,
  searching,
  broadening,
  inspectingJackpots,
  polishRoi = null,
  checkingPolishRoi = false,
  onParseSample,
  onRefreshMetadata,
  onApplyPreset,
  onApplyCraftPreset,
  onSetAllMatchedFilters,
  onAutoPrice,
  onSearchTrade,
  onBroadenSearch,
  onInspectCorruptedJackpots,
  onComparePolishRoi,
}: Props) {
  const [waystoneReport, setWaystoneReport] = useState<WaystoneSafetyReport | null>(null);
  const [buildReport, setBuildReport] = useState<BuildUpgradeReport | null>(null);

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

  return (
    <div className="mx-auto max-w-6xl space-y-4">
      {!item ? (
        <div className="rounded-2xl border border-dashed border-stone-700 bg-stone-900/40 p-8 text-center">
          <h2 className="text-lg font-semibold text-stone-200">
            Waiting for a PoE 2 item copy
          </h2>
          <p className="mx-auto mt-2 max-w-md text-xs text-stone-400">
            Hover over any item inside Path of Exile 2 and press{" "}
            <kbd className="rounded bg-stone-800 px-1.5 py-0.5 font-mono text-amber-300">
              Ctrl+Alt+C
            </kbd>{" "}
            (recommended for Tiers &amp; Prefix/Suffix slots) or{" "}
            <kbd className="rounded bg-stone-800 px-1.5 py-0.5 font-mono text-stone-200">
              Ctrl+C
            </kbd>
            . Or load a sample item below to test offline parsing right now:
          </p>
          <div className="mt-5 flex flex-wrap justify-center gap-2">
            {SAMPLE_ITEMS.map((s) => (
              <button
                key={s.label}
                onClick={() => onParseSample(s.rawText)}
                className="rounded-lg border border-stone-700 bg-stone-800/80 px-3 py-1.5 text-xs font-medium text-stone-200 hover:border-amber-500/50 hover:text-amber-200 transition-colors cursor-pointer"
              >
                {s.label} <span className="text-[10px] text-stone-400">({s.mode})</span>
              </button>
            ))}
          </div>
        </div>
      ) : (
        <div className="grid grid-cols-1 gap-5 lg:grid-cols-2 items-start">
          {/* Left column: Your Item & Filters */}
          <div className="space-y-3">
            <div className="flex items-center justify-between gap-2">
              <span className="text-[11px] font-semibold uppercase tracking-wider text-stone-400">
                Your Item
              </span>
              {item.valuation && (
                <span className="rounded-full border border-amber-500/35 bg-amber-950/40 px-2 py-0.5 text-[10px] font-semibold text-amber-200">
                  {item.valuation.archetypeLabel}
                </span>
              )}
            </div>
            <ItemHeader
              item={item}
              icon={
                tradeResult?.listings.find((l) => l.baseType === item.baseType)?.icon ??
                null
              }
            />

            <QuickVerdictBanner
              item={item}
              tradeResult={tradeResult}
              economyHint={economyHint}
              minSellValueExalted={minSellValueExalted}
              searching={searching}
              rateLimitOpen={rateLimit?.status === "circuit_open"}
              polishRoi={polishRoi}
              checkingPolishRoi={checkingPolishRoi}
              onAutoPrice={onAutoPrice}
              onApplyCraftPreset={onApplyCraftPreset}
              onComparePolishRoi={onComparePolishRoi}
            />

            {waystoneReport && <WaystoneSafetyCard report={waystoneReport} />}

            {buildReport && <BuildCompareCard report={buildReport} />}

            {item.valuation?.basePotential && (
              <BasePotentialCard report={item.valuation.basePotential} />
            )}

            {item.valuation?.corruptionPotential && (
              <CorruptionPotentialCard
                report={item.valuation.corruptionPotential}
                inspection={jackpotInspection}
                inspecting={inspectingJackpots}
                onInspectJackpots={onInspectCorruptedJackpots}
                onOpenExternal={(url) => api.openOfficialTradeUrl(url)}
                disabled={rateLimit?.status === "circuit_open"}
              />
            )}

            {item.valuation?.craftPotential?.hasHiddenPotential && (
              <CraftPotentialCard
                report={item.valuation.craftPotential}
                polishRoi={polishRoi}
                checkingPolishRoi={checkingPolishRoi}
                onComparePolishRoi={onComparePolishRoi}
                onApplyPreset={onApplyCraftPreset}
                disabled={rateLimit?.status === "circuit_open"}
              />
            )}

            <section className="rounded-xl border border-stone-800 bg-stone-900/40 p-3.5">
              <div className="mb-2.5 flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <h3 className="text-xs font-semibold uppercase tracking-wider text-stone-400">
                    Filters ({selectedFilterCount}/{item.modifiers.length})
                  </h3>
                  <div className="inline-flex rounded-md border border-stone-700 bg-stone-950 p-0.5 text-[10px]">
                    {(
                      [
                        { id: "smart", label: "Smart Auto" },
                        { id: "strict", label: "Strict" },
                        { id: "base", label: "Base Only" },
                      ] as Array<{ id: FilterPresetMode; label: string }>
                    ).map((p) => (
                      <button
                        key={p.id}
                        type="button"
                        onClick={() => onApplyPreset(p.id)}
                        className={`rounded px-2 py-0.5 font-medium cursor-pointer transition-colors ${
                          presetMode === p.id
                            ? "bg-amber-500/20 text-amber-200"
                            : "text-stone-400 hover:text-stone-200"
                        }`}
                      >
                        {p.label}
                      </button>
                    ))}
                  </div>
                </div>
                {metadata?.statsCount ? (
                  <div className="flex items-center gap-2 text-[11px]">
                    <button
                      type="button"
                      onClick={() => onSetAllMatchedFilters(true)}
                      className="text-amber-300 hover:underline cursor-pointer"
                    >
                      Select all
                    </button>
                    <span className="text-stone-600">·</span>
                    <button
                      type="button"
                      onClick={() => onSetAllMatchedFilters(false)}
                      className="text-stone-400 hover:text-stone-200 cursor-pointer"
                    >
                      Clear
                    </button>
                  </div>
                ) : (
                  <button
                    onClick={onRefreshMetadata}
                    className="text-[11px] font-medium text-amber-300 hover:underline cursor-pointer"
                  >
                    Sync Trade2 Data to unlock filters →
                  </button>
                )}
              </div>

              {item.valuation?.summaryHint && (
                <p className="mb-2.5 text-[11px] text-stone-400">
                  {item.valuation.summaryHint}
                </p>
              )}

              {item.modifiers.length === 0 ? (
                <p className="text-xs text-stone-500">
                  No explicit modifiers — pricing by base type, rarity, iLvl, and sockets/quality.
                </p>
              ) : (
                <div className="space-y-1.5">
                  {item.modifiers.map((mod) => (
                    <ModifierRow
                      key={mod.id}
                      modifier={mod}
                      selection={selections[mod.id] ?? { enabled: false, min: "" }}
                      plan={modPlanMap.get(mod.id)}
                      onChange={(next) =>
                        setSelections((prev) => ({ ...prev, [mod.id]: next }))
                      }
                    />
                  ))}
                </div>
              )}

              {/* Smart Equipment / Base / Pseudo toggles */}
              <div className="mt-3 flex flex-wrap items-center gap-x-3.5 gap-y-2 border-t border-stone-800/80 pt-3 text-[11px] text-stone-300">
                {item.rarity !== "unique" && item.valuation?.smartFilters.categoryFilter && (
                  <label
                    className="inline-flex items-center gap-1.5 cursor-pointer"
                    title="When checked, searches all items in this slot category (how buyers shop for Rares) instead of locking only this exact base subtype."
                  >
                    <input
                      type="checkbox"
                      checked={toggles.useCategorySearch}
                      onChange={(e) =>
                        setToggles((prev) => ({
                          ...prev,
                          useCategorySearch: e.target.checked,
                        }))
                      }
                      className="accent-amber-500"
                    />
                    <span className="font-medium text-amber-200">
                      {toggles.useCategorySearch
                        ? `Slot Category (${item.itemClass})`
                        : `Exact Base (${item.baseType})`}
                    </span>
                  </label>
                )}

                {item.rarity === "normal" && (
                  <label className="inline-flex items-center gap-1.5 cursor-pointer">
                    <input
                      type="checkbox"
                      checked={toggles.rarityFilter === "normal"}
                      onChange={(e) =>
                        setToggles((prev) => ({
                          ...prev,
                          rarityFilter: e.target.checked ? "normal" : null,
                        }))
                      }
                      className="accent-amber-500"
                    />
                    <span className="font-medium text-amber-200">Rarity: Normal</span>
                  </label>
                )}

                <label className="inline-flex items-center gap-1.5 cursor-pointer">
                  <input
                    type="checkbox"
                    checked={toggles.corruptedFilter !== null}
                    onChange={(e) =>
                      setToggles((prev) => ({
                        ...prev,
                        corruptedFilter: e.target.checked ? item.flags.corrupted : null,
                      }))
                    }
                    className="accent-amber-500"
                  />
                  <span>Corrupted: {item.flags.corrupted ? "Yes" : "No"}</span>
                </label>

                {item.itemLevel !== null && (
                  <label className="inline-flex items-center gap-1.5 cursor-pointer">
                    <input
                      type="checkbox"
                      checked={toggles.useMinIlvl}
                      onChange={(e) =>
                        setToggles((prev) => ({ ...prev, useMinIlvl: e.target.checked }))
                      }
                      className="accent-amber-500"
                    />
                    Min iLvl {toggles.minIlvlValue ?? item.itemLevel}
                  </label>
                )}

                {item.socketsCount > 0 && (
                  <label className="inline-flex items-center gap-1.5 cursor-pointer">
                    <input
                      type="checkbox"
                      checked={toggles.useMinSockets}
                      onChange={(e) =>
                        setToggles((prev) => ({ ...prev, useMinSockets: e.target.checked }))
                      }
                      className="accent-amber-500"
                    />
                    Min {item.socketsCount} Sockets
                  </label>
                )}

                {item.quality !== null && item.quality > 20 && (
                  <label className="inline-flex items-center gap-1.5 cursor-pointer">
                    <input
                      type="checkbox"
                      checked={toggles.useMinQuality}
                      onChange={(e) =>
                        setToggles((prev) => ({ ...prev, useMinQuality: e.target.checked }))
                      }
                      className="accent-amber-500"
                    />
                    Min Q+{item.quality}%
                  </label>
                )}

                {item.weapon.totalDps !== null && (
                  <>
                    <label className="inline-flex items-center gap-1.5 cursor-pointer">
                      <input
                        type="checkbox"
                        checked={toggles.useMinDps}
                        onChange={(e) =>
                          setToggles((prev) => ({ ...prev, useMinDps: e.target.checked }))
                        }
                        className="accent-amber-500"
                      />
                      {item.valuation?.smartFilters.minPhysicalDps && !toggles.use20qDps
                        ? `Min pDPS ${item.valuation.smartFilters.minPhysicalDps}`
                        : `Min DPS ${
                            toggles.use20qDps &&
                            item.valuation?.smartFilters.projected20qDps
                              ? Math.floor(
                                  item.valuation.smartFilters.projected20qDps * 0.9
                                )
                              : item.valuation?.smartFilters.minTotalDps ??
                                Math.floor(item.weapon.totalDps * 0.9)
                          }`}
                    </label>
                    {item.valuation?.smartFilters.projected20qDps && (
                      <label className="inline-flex items-center gap-1.5 cursor-pointer text-sky-300">
                        <input
                          type="checkbox"
                          checked={toggles.use20qDps}
                          onChange={(e) =>
                            setToggles((prev) => ({
                              ...prev,
                              useMinDps: true,
                              use20qDps: e.target.checked,
                            }))
                          }
                          className="accent-sky-400"
                        />
                        Normalize +20% Q ({item.valuation.smartFilters.projected20qDps})
                      </label>
                    )}
                  </>
                )}

                {(item.valuation?.smartFilters.minArmour ||
                  item.valuation?.smartFilters.minEvasion ||
                  item.valuation?.smartFilters.minEnergyShield) && (
                    <label className="inline-flex items-center gap-1.5 cursor-pointer">
                      <input
                        type="checkbox"
                        checked={toggles.useMinDefence}
                        onChange={(e) =>
                          setToggles((prev) => ({ ...prev, useMinDefence: e.target.checked }))
                        }
                        className="accent-amber-500"
                      />
                      {toggles.useFinishedPolishStats &&
                      item.valuation?.craftPotential?.finishedProjection
                        ? `Finished Defence (${[
                            item.valuation.craftPotential.finishedProjection.finishedAr &&
                              `AR ${Math.floor(item.valuation.craftPotential.finishedProjection.finishedAr * 0.88)}`,
                            item.valuation.craftPotential.finishedProjection.finishedEv &&
                              `EV ${Math.floor(item.valuation.craftPotential.finishedProjection.finishedEv * 0.88)}`,
                            item.valuation.craftPotential.finishedProjection.finishedEs &&
                              `ES ${Math.floor(item.valuation.craftPotential.finishedProjection.finishedEs * 0.88)}`,
                          ]
                            .filter(Boolean)
                            .join(" / ")})`
                        : `Min Defence (${[
                            item.valuation.smartFilters.minArmour &&
                              `AR ${item.valuation.smartFilters.minArmour}`,
                            item.valuation.smartFilters.minEvasion &&
                              `EV ${item.valuation.smartFilters.minEvasion}`,
                            item.valuation.smartFilters.minEnergyShield &&
                              `ES ${item.valuation.smartFilters.minEnergyShield}`,
                          ]
                            .filter(Boolean)
                            .join(" / ")})`}
                    </label>
                )}

                {item.valuation?.smartFilters.minSpirit && (
                  <label className="inline-flex items-center gap-1.5 cursor-pointer">
                    <input
                      type="checkbox"
                      checked={toggles.useMinSpirit}
                      onChange={(e) =>
                        setToggles((prev) => ({ ...prev, useMinSpirit: e.target.checked }))
                      }
                      className="accent-amber-500"
                    />
                    Min Spirit {item.valuation.smartFilters.minSpirit}
                  </label>
                )}

                {item.valuation?.smartFilters.pseudoResistanceMin && (
                  <label className="inline-flex items-center gap-1.5 cursor-pointer text-emerald-300">
                    <input
                      type="checkbox"
                      checked={toggles.usePseudoRes}
                      onChange={(e) =>
                        setToggles((prev) => ({ ...prev, usePseudoRes: e.target.checked }))
                      }
                      className="accent-emerald-400"
                    />
                    Pseudo Ele Res ≥ {item.valuation.smartFilters.pseudoResistanceMin}%
                  </label>
                )}

                {item.valuation?.smartFilters.pseudoFlatAttackDamageMin && (
                  <label className="inline-flex items-center gap-1.5 cursor-pointer text-orange-300">
                    <input
                      type="checkbox"
                      checked={toggles.usePseudoFlatAttackDmg}
                      onChange={(e) =>
                        setToggles((prev) => ({
                          ...prev,
                          usePseudoFlatAttackDmg: e.target.checked,
                        }))
                      }
                      className="accent-orange-400"
                    />
                    Pseudo Flat Atk Dmg ≥ {item.valuation.smartFilters.pseudoFlatAttackDamageMin}
                  </label>
                )}

                {item.valuation?.smartFilters.pseudoAttributesMin && (
                  <label className="inline-flex items-center gap-1.5 cursor-pointer text-sky-300">
                    <input
                      type="checkbox"
                      checked={toggles.usePseudoAttr}
                      onChange={(e) =>
                        setToggles((prev) => ({
                          ...prev,
                          usePseudoAttr: e.target.checked,
                        }))
                      }
                      className="accent-sky-400"
                    />
                    Pseudo Attr ≥ {item.valuation.smartFilters.pseudoAttributesMin}
                  </label>
                )}
              </div>

              {/* Search controls */}
              <div className="mt-3 flex flex-col gap-3 border-t border-stone-800 pt-3">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="inline-flex rounded-lg border border-stone-700 bg-stone-950 p-0.5 text-[11px]">
                    {(
                      [
                        { id: "securable", label: "Instant Buyout" },
                        { id: "online", label: "Online" },
                        { id: "any", label: "Any" },
                      ] as Array<{ id: TradeStatusOption; label: string }>
                    ).map((opt) => (
                      <button
                        key={opt.id}
                        type="button"
                        onClick={() => setStatusOption(opt.id)}
                        className={`rounded-md px-2.5 py-1 font-medium transition-colors cursor-pointer ${
                          statusOption === opt.id
                            ? "bg-amber-500/20 text-amber-200 border border-amber-500/40"
                            : "text-stone-400 hover:text-stone-200 border border-transparent"
                        }`}
                      >
                        {opt.label}
                      </button>
                    ))}
                  </div>
                </div>

                {selectedFilterCount +
                  (toggles.usePseudoRes &&
                  item.valuation?.smartFilters.pseudoResistanceStatId
                    ? 1
                    : 0) +
                  (toggles.usePseudoFlatAttackDmg &&
                  item.valuation?.smartFilters.pseudoFlatAttackDamageStatId
                    ? 1
                    : 0) +
                  (toggles.usePseudoAttr &&
                  item.valuation?.smartFilters.pseudoAttributesStatId
                    ? 1
                    : 0) >
                  3 && (
                  <p className="text-[11px] text-amber-300/85">
                    Note: Anonymous Trade2 sends up to 3 stat filters; remaining mods are scored locally.
                  </p>
                )}

                <div className="flex flex-col sm:flex-row gap-2">
                  <button
                    type="button"
                    onClick={onAutoPrice}
                    disabled={
                      searching ||
                      checkingPolishRoi ||
                      rateLimit?.status === "circuit_open" ||
                      Boolean(rateLimit && rateLimit.waitSeconds > 0)
                    }
                    className="flex flex-1 items-center justify-center gap-2 rounded-lg bg-amber-500 px-4 py-2.5 text-xs font-bold text-stone-950 hover:bg-amber-400 disabled:opacity-50 transition-colors cursor-pointer"
                    title="Searches top 3 priority filters + equipment stats and scores all 4–6 modifiers locally"
                  >
                    <Sparkles className="h-3.5 w-3.5" />
                    <span>
                      {searching
                        ? "Auto-Pricing..."
                        : item.rarity === "rare"
                        ? "Auto-Price (Top 3 + Local Match)"
                        : "Auto-Price"}
                    </span>
                  </button>

                  <button
                    type="button"
                    onClick={onSearchTrade}
                    disabled={
                      searching ||
                      checkingPolishRoi ||
                      rateLimit?.status === "circuit_open" ||
                      Boolean(rateLimit && rateLimit.waitSeconds > 0)
                    }
                    className="inline-flex items-center justify-center gap-1.5 rounded-lg border border-stone-700 bg-stone-900 px-3 py-2.5 text-xs font-medium text-stone-200 hover:border-amber-500/50 hover:text-amber-200 disabled:opacity-50 transition-colors cursor-pointer"
                    title="Search using only the checkboxes and toggles you selected manually"
                  >
                    <Search className="h-3.5 w-3.5" />
                    <span>Custom Filters</span>
                  </button>
                </div>
              </div>
            </section>
          </div>

          {/* Right column: Market Results */}
          <div className="space-y-3">
            <div className="text-[11px] font-semibold uppercase tracking-wider text-stone-400">
              Market Results
            </div>
            {tradeResult ? (
              <TradeResults
                result={tradeResult}
                searchRequest={lastSearchRequest}
                searchItem={item}
                searchMode={lastSearchMode}
                onOpenExternal={(url) => api.openOfficialTradeUrl(url)}
                onBroadenSearch={onBroadenSearch}
                broadening={broadening}
              />
            ) : searching && lastSearchRequest ? (
              <div className="space-y-3">
                <SearchParamsCard
                  request={lastSearchRequest}
                  item={item}
                  searchMode={lastSearchMode}
                  searching
                />
                <div className="rounded-xl border border-dashed border-stone-800 bg-stone-900/30 p-6 text-center text-xs text-stone-400">
                  Querying PoE 2 Trade2 API...
                </div>
              </div>
            ) : (
              <div className="rounded-xl border border-dashed border-stone-800 bg-stone-900/30 p-8 text-center text-xs text-stone-500">
                Check the stats you want to compare on the left and click{" "}
                <span className="font-semibold text-amber-300">Auto-Price or Custom Filters</span>.
                <br />
                Each result will show its full defences, DPS, and modifiers right here.
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
