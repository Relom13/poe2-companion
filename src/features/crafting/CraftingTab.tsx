import { useCallback, useEffect, useRef, useState } from "react";
import {
  AlertTriangle,
  BarChart3,
  ClipboardPaste,
  Compass,
  FlaskConical,
  Hammer,
  Layers,
  RefreshCw,
  Sparkles,
  Trash2,
} from "lucide-react";
import { api } from "../../core/bridge/tauriBridge";
import { ItemHeader } from "../price-checker/components/ItemHeader";
import { CraftPotentialCard } from "./components/CraftPotentialCard";
import { CraftingSimulatorView } from "./components/CraftingSimulatorView";
import { EndgamePolishCard } from "./components/EndgamePolishCard";
import { IlvlBreakpointsCard } from "./components/IlvlBreakpointsCard";
import { ModPoolExplorer } from "./components/ModPoolExplorer";
import { MonteCarloView } from "./components/MonteCarloView";
import { RecommendationsPanel } from "./components/RecommendationsPanel";
import { RoutePlannerView } from "./components/RoutePlannerView";
import { TwoModDecisionCard } from "./components/TwoModDecisionCard";
import type {
  BuildFocusOption,
  CraftingAnalysis,
  CraftingRoutePlan,
  CraftRouteMode,
  ParsedItem,
} from "../../core/types";

const BUILD_FOCUS_OPTIONS: { id: BuildFocusOption; label: string }[] = [
  { id: "auto", label: "Auto" },
  { id: "es_ci", label: "ES / CI" },
  { id: "life", label: "Life + Res" },
  { id: "phys_attack", label: "Phys Attack" },
  { id: "ele_attack", label: "Ele Attack" },
  { id: "spellcaster", label: "Spellcaster" },
  { id: "minions", label: "Minions" },
];

interface Props {
  item: ParsedItem | null;
  history: ParsedItem[];
  league: string;
  onSelectItem: (item: ParsedItem) => void;
  onOpenPasteModal: () => void;
  onParseSample: (raw: string) => void;
}

const SAMPLE_CRAFTING_BASES = [
  {
    label: "ES Body Armour (Open Prefix + Thorns)",
    raw: `Item Class: Body Armours
Rarity: Rare
Astral Shroud
Expert Robe
--------
Energy Shield: 340 (augmented)
--------
Item Level: 82
--------
{ Prefix Modifier "Resplendent" (Tier: 1) }
+112(95-120) to maximum Energy Shield
{ Prefix Modifier "Thorny" (Tier: 3) }
10 to 15 Physical Thorns damage
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43(41-45)% to Cold Resistance`,
  },
  {
    label: "Magic iLvl 82 Boots (Greater Essence Starter)",
    raw: `Item Class: Boots
Rarity: Magic
Expert Greaves of the Glacier
--------
Armour: 180
--------
Item Level: 82
--------
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43(41-45)% to Cold Resistance`,
  },
  {
    label: "2-Mod Magic Keeper (Regal / Essence Wins)",
    raw: `Item Class: Body Armours
Rarity: Magic
Resplendent Expert Robe of the Glacier
--------
Energy Shield: 310 (augmented)
--------
Item Level: 82
--------
{ Prefix Modifier "Resplendent" (Tier: 1) }
+112(95-120) to maximum Energy Shield
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43(41-45)% to Cold Resistance`,
  },
  {
    label: "2-Mod Magic Filler (Alchemy Wipe Wins)",
    raw: `Item Class: Body Armours
Rarity: Magic
Thorny Expert Robe of the Whelpling
--------
Energy Shield: 180
--------
Item Level: 82
--------
{ Prefix Modifier "Thorny" (Tier: 5) }
6 to 9 Physical Thorns damage
{ Suffix Modifier "of the Whelpling" (Tier: 7) }
+9(8-12)% to Fire Resistance`,
  },
  {
    label: "Rare Boots (Omen of Whittling Target)",
    raw: `Item Class: Boots
Rarity: Rare
Tempest Tread
Expert Greaves
--------
Armour: 240 (augmented)
--------
Item Level: 82
--------
{ Prefix Modifier "Tiny" (Tier: 7) }
+14(10-18) to maximum Life
{ Prefix Modifier "Cheetah's" (Tier: 2) }
30% increased Movement Speed
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43(41-45)% to Cold Resistance
{ Suffix Modifier "of the Volcano" (Tier: 1) }
+42(41-45)% to Fire Resistance`,
  },
];

export function CraftingTab({
  item,
  history,
  league,
  onSelectItem,
  onOpenPasteModal,
  onParseSample,
}: Props) {
  const [analysis, setAnalysis] = useState<CraftingAnalysis | null>(null);
  const [buildFocus, setBuildFocus] = useState<BuildFocusOption>("auto");
  const [analyzing, setAnalyzing] = useState(false);
  const [syncingEconomy, setSyncingEconomy] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  const [rightTab, setRightTab] = useState<"pool" | "routes" | "sim" | "mc">("pool");
  const [simQuickAction, setSimQuickAction] = useState<{
    nonce: number;
    actionId: string;
    essenceName?: string | null;
  } | null>(null);
  const [routePlan, setRoutePlan] = useState<CraftingRoutePlan | null>(null);
  const [planningRoute, setPlanningRoute] = useState(false);
  const [activeTarget, setActiveTarget] = useState<{
    mode: CraftRouteMode;
    groupId?: string;
    existingModId?: string;
    minTier?: number;
  } | null>(null);

  const reqIdRef = useRef(0);
  const routeReqIdRef = useRef(0);

  const runAnalysis = useCallback(
    async (targetItem: ParsedItem | null) => {
      const reqId = ++reqIdRef.current;
      if (!targetItem) {
        setAnalysis(null);
        setRoutePlan(null);
        setActiveTarget(null);
        return;
      }
      setAnalyzing(true);
      setErrorMsg(null);
      try {
        const res = await api.analyzeItemCrafting(targetItem, league, buildFocus);
        if (reqId === reqIdRef.current) {
          setAnalysis(res);
        }
      } catch (err) {
        if (reqId === reqIdRef.current) {
          setErrorMsg(String(err));
        }
      } finally {
        if (reqId === reqIdRef.current) {
          setAnalyzing(false);
        }
      }
    },
    [league, buildFocus]
  );

  // Reset active route / tab ONLY when the selected item ID changes (not on buildFocus change)
  useEffect(() => {
    setRoutePlan(null);
    setActiveTarget(null);
    setSimQuickAction(null);
    setRightTab("pool");
  }, [item?.id]);

  // Re-run analysis whenever item, league, or buildFocus changes
  useEffect(() => {
    runAnalysis(item);
  }, [item, runAnalysis]);

  const computeRoute = useCallback(
    async (
      targetItem: ParsedItem,
      target: {
        mode: CraftRouteMode;
        groupId?: string;
        existingModId?: string;
        minTier?: number;
      }
    ) => {
      const rReqId = ++routeReqIdRef.current;
      setActiveTarget(target);
      setRightTab("routes");
      setPlanningRoute(true);
      setErrorMsg(null);
      try {
        const plan = await api.planCraftingRoutes({
          item: targetItem,
          league,
          mode: target.mode,
          targetGroupId: target.groupId,
          minTier: target.minTier,
          existingModId: target.existingModId,
        });
        if (rReqId === routeReqIdRef.current) {
          setRoutePlan(plan);
        }
      } catch (err) {
        if (rReqId === routeReqIdRef.current) {
          setErrorMsg(String(err));
        }
      } finally {
        if (rReqId === routeReqIdRef.current) {
          setPlanningRoute(false);
        }
      }
    },
    [league]
  );

  const handleSimulateStarterOption = (
    actionId: string,
    essenceName?: string | null
  ) => {
    setRightTab("sim");
    setSimQuickAction({
      nonce: Date.now(),
      actionId,
      essenceName,
    });
  };

  const handlePlanAdd = (groupId: string) => {
    if (!item) return;
    computeRoute(item, { mode: "add", groupId, minTier: undefined });
  };

  const handlePlanRemove = (existingModId: string) => {
    if (!item) return;
    computeRoute(item, { mode: "remove", existingModId });
  };

  const handleChangeMinTier = (minTier?: number) => {
    if (!item || !activeTarget || activeTarget.mode !== "add") return;
    computeRoute(item, { ...activeTarget, minTier });
  };

  const handleSyncEconomy = async () => {
    setSyncingEconomy(true);
    setErrorMsg(null);
    setStatusMsg(null);
    try {
      const status = await api.refreshCraftingEconomy(league);
      setStatusMsg(
        `Synced ${status.itemsLoaded.toLocaleString()} live market prices (Currency, Omens, Essences) for ${status.league}.`
      );
      if (item) {
        await runAnalysis(item);
        if (activeTarget) {
          await computeRoute(item, activeTarget);
        }
      }
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setSyncingEconomy(false);
    }
  };

  return (
    <div className="mx-auto max-w-7xl space-y-4">
      {/* Top Item Picker & Economy Bar */}
      <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-stone-800 bg-stone-900/60 p-3.5">
        <div className="flex flex-wrap items-center gap-2.5 min-w-0">
          <div className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border border-amber-500/40 bg-amber-500/15">
            <Hammer className="h-4 w-4 text-amber-400" />
          </div>
          <div>
            <h2 className="text-sm font-bold text-stone-100">PoE 2 Crafting Assistant</h2>
            <p className="text-[11px] text-stone-400">
              Select an item to inspect rollable modifiers, Omen/Essence routes, odds, and live
              market costs.
            </p>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          {/* Item Selector from History */}
          {history.length > 0 && (
            <select
              value={item?.id ?? ""}
              onChange={(e) => {
                const found = history.find((h) => h.id === e.target.value);
                if (found) onSelectItem(found);
              }}
              className="max-w-[230px] rounded-lg border border-stone-700 bg-stone-950 px-2.5 py-1.5 text-xs text-stone-200 focus:border-amber-500 focus:outline-none"
            >
              {!item && <option value="">Select copied item...</option>}
              {history.map((h) => (
                <option key={h.id} value={h.id}>
                  {h.name} ({h.baseType})
                </option>
              ))}
            </select>
          )}

          <button
            onClick={onOpenPasteModal}
            className="inline-flex items-center gap-1.5 rounded-lg border border-stone-700 bg-stone-950 px-2.5 py-1.5 text-xs font-medium text-stone-200 hover:border-amber-500/50 hover:text-amber-200 transition-colors cursor-pointer"
          >
            <ClipboardPaste className="h-3.5 w-3.5" />
            <span>Paste Item</span>
          </button>

          <button
            onClick={handleSyncEconomy}
            disabled={syncingEconomy}
            className="inline-flex items-center gap-1.5 rounded-lg border border-amber-500/40 bg-amber-950/40 px-2.5 py-1.5 text-xs font-medium text-amber-200 hover:bg-amber-900/50 disabled:opacity-50 transition-colors cursor-pointer"
          >
            <RefreshCw className={`h-3.5 w-3.5 ${syncingEconomy ? "animate-spin" : ""}`} />
            <span>{syncingEconomy ? "Syncing..." : "Sync Omens & Essences"}</span>
          </button>
        </div>
      </div>

      {errorMsg && (
        <div className="rounded-lg border border-rose-500/40 bg-rose-950/50 px-3.5 py-2 text-xs text-rose-200">
          {errorMsg}
        </div>
      )}
      {statusMsg && (
        <div className="rounded-lg border border-emerald-500/40 bg-emerald-950/40 px-3.5 py-2 text-xs text-emerald-200">
          {statusMsg}
        </div>
      )}

      {/* Empty State with Sample Crafting Bases */}
      {!item ? (
        <div className="rounded-xl border border-stone-800 bg-stone-900/40 p-6 text-center space-y-4">
          <div className="mx-auto flex h-12 w-12 items-center justify-center rounded-2xl border border-amber-500/30 bg-amber-500/10">
            <Sparkles className="h-6 w-6 text-amber-400" />
          </div>
          <div>
            <h3 className="text-sm font-bold text-stone-100">
              Copy any item in PoE 2 with Ctrl+Alt+C to start crafting
            </h3>
            <p className="mt-1 text-xs text-stone-400">
              Using <kbd className="rounded bg-stone-800 px-1 py-0.5 font-mono text-amber-300">Ctrl+Alt+C</kbd>{" "}
              gives exact Prefix/Suffix tiers so the assistant can calculate Omen of Whittling
              targets and Sinistral/Dextral routes.
            </p>
          </div>
          <div className="flex flex-wrap justify-center gap-2 pt-2">
            {SAMPLE_CRAFTING_BASES.map((sample) => (
              <button
                key={sample.label}
                onClick={() => onParseSample(sample.raw)}
                className="rounded-lg border border-stone-700 bg-stone-950 px-3 py-1.5 text-xs font-medium text-stone-200 hover:border-amber-500/50 hover:text-amber-200 transition-colors cursor-pointer"
              >
                Try: {sample.label}
              </button>
            ))}
          </div>
        </div>
      ) : (
        <>
          {/* Item Craft Status Strip */}
          {analysis && (
            <div className="space-y-2.5">
              <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-5">
                <MetricChip label="Archetype" value={analysis.detectedArchetype} />
                <MetricChip
                  label="Class & Defence"
                  value={`${analysis.itemClassLabel} · ${analysis.defenceProfile}`}
                />
                <MetricChip label="Item Level" value={`iLvl ${analysis.effectiveIlvl}`} mono />
                <MetricChip
                  label="Open Slots"
                  value={`${analysis.openPrefixes}/${analysis.maxPrefixes} P · ${analysis.openSuffixes}/${analysis.maxSuffixes} S`}
                  mono
                />
                <MetricChip
                  label="Market Source"
                  value={
                    analysis.economySource === "default"
                      ? "Est. (Click Sync)"
                      : analysis.economySource
                  }
                />
              </div>

              {/* Build Focus Preference Pills */}
              <div className="flex flex-wrap items-center gap-1.5 rounded-lg border border-stone-800/80 bg-stone-900/40 px-3 py-2">
                <span className="mr-1 text-[10px] font-bold uppercase tracking-wider text-stone-400">
                  Build Focus:
                </span>
                {BUILD_FOCUS_OPTIONS.map((opt) => (
                  <button
                    key={opt.id}
                    onClick={() => setBuildFocus(opt.id)}
                    className={`rounded-md border px-2 py-0.5 text-[11px] font-medium transition-colors cursor-pointer ${
                      buildFocus === opt.id
                        ? "border-amber-500/50 bg-amber-500/20 text-amber-200"
                        : "border-stone-800 bg-stone-950 text-stone-400 hover:text-stone-200"
                    }`}
                  >
                    {opt.label}
                  </button>
                ))}
              </div>
            </div>
          )}

          {analysis && !analysis.canCraft && analysis.craftBlockReason && (
            <div className="flex items-center gap-2 rounded-xl border border-rose-500/40 bg-rose-950/35 px-4 py-3 text-xs text-rose-200">
              <AlertTriangle className="h-4 w-4 shrink-0 text-rose-400" />
              <span>{analysis.craftBlockReason}</span>
            </div>
          )}

          {/* Main 2-Column Workspace */}
          <div className="grid grid-cols-1 gap-4 lg:grid-cols-12">
            {/* Left Column: Item + Current Affixes + Recommendations */}
            <div className="lg:col-span-5 space-y-4">
              <ItemHeader item={item} />

              {/* 1-2 Mod Regal vs Alchemy & Starter Upgrade Decision Card */}
              {analysis?.starterUpgrade && (
                <TwoModDecisionCard
                  report={analysis.starterUpgrade}
                  onSimulateOption={handleSimulateStarterOption}
                />
              )}

              {/* iLvl Breakpoint Alert Card */}
              {analysis && analysis.canCraft && (
                <IlvlBreakpointsCard report={analysis.ilvlReport} />
              )}

              {/* Current Item Affixes with Remove / Keep tags */}
              {analysis && analysis.existingMods.length > 0 && (
                <div className="rounded-xl border border-stone-800 bg-stone-900/50 p-3.5 space-y-2.5">
                  <div className="flex items-center justify-between">
                    <h3 className="text-xs font-bold uppercase tracking-wider text-stone-300">
                      Current Modifiers ({analysis.existingMods.length})
                    </h3>
                    <span className="text-[10px] text-stone-500">
                      Click Remove to compare Omen / Annul paths
                    </span>
                  </div>

                  <div className="space-y-1.5">
                    {analysis.existingMods.map((mod) => (
                      <div
                        key={mod.modId}
                        className="flex items-start justify-between gap-2 rounded-lg border border-stone-800/80 bg-stone-950/60 px-2.5 py-2"
                      >
                        <div className="min-w-0">
                          <div className="flex flex-wrap items-center gap-1">
                            {mod.side && (
                              <span
                                className={`rounded px-1 py-0.5 text-[9px] font-bold uppercase ${
                                  mod.side === "prefix"
                                    ? "bg-sky-500/15 text-sky-300"
                                    : "bg-violet-500/15 text-violet-300"
                                }`}
                              >
                                {mod.side === "prefix" ? "P" : "S"}
                              </span>
                            )}
                            {mod.tier != null && (
                              <span className="rounded bg-stone-800 px-1 py-0.5 font-mono text-[9px] font-bold text-stone-200">
                                T{mod.tier}
                              </span>
                            )}
                            {mod.isFractured && (
                              <span className="rounded bg-amber-500/20 px-1 py-0.5 text-[9px] font-bold uppercase text-amber-300">
                                Fractured
                              </span>
                            )}
                            {mod.verdict === "keep" && !mod.isFractured && (
                              <span className="rounded bg-emerald-500/15 px-1 py-0.5 text-[9px] font-bold uppercase text-emerald-300">
                                Keep
                              </span>
                            )}
                            {mod.verdict === "remove" && (
                              <span className="rounded bg-rose-500/20 px-1 py-0.5 text-[9px] font-bold uppercase text-rose-300">
                                Weak
                              </span>
                            )}
                            {mod.isLowestIlvlTarget && !mod.isFractured && (
                              <span
                                title="Lowest estimated iLvl mod — Omen of Whittling target"
                                className="rounded bg-orange-500/20 px-1 py-0.5 text-[9px] font-semibold text-orange-300"
                              >
                                Whittling Target
                              </span>
                            )}
                          </div>
                          <div className="mt-1 text-xs text-stone-200">{mod.text}</div>
                        </div>

                        {analysis.canCraft && !mod.isFractured && (
                          <button
                            onClick={() => handlePlanRemove(mod.modId)}
                            title="Plan routes to remove or replace this modifier"
                            className="shrink-0 inline-flex items-center gap-1 rounded border border-stone-700 bg-stone-900 px-2 py-1 text-[10px] font-medium text-stone-300 hover:border-rose-500/50 hover:text-rose-200 transition-colors cursor-pointer"
                          >
                            <Trash2 className="h-3 w-3" />
                            <span>Remove</span>
                          </button>
                        )}
                      </div>
                    ))}
                  </div>
                </div>
              )}

              {/* Recommendations (Add / Remove / Keep) */}
              {analysis && (
                <RecommendationsPanel
                  recommendations={analysis.recommendations}
                  onPlanAdd={handlePlanAdd}
                  onPlanRemove={handlePlanRemove}
                />
              )}

              {/* Existing Hidden Craft Potential Signals (Polish / Fractured / Omen Split) */}
              {analysis?.craftPotential && (
                <CraftPotentialCard report={analysis.craftPotential} />
              )}

              {/* Endgame Polish: Catalysts, Runes/Soul Cores, Vaal Risk */}
              {analysis && (
                <EndgamePolishCard report={analysis.polishReport} />
              )}
            </div>

            {/* Right Column: Possible Modifiers Pool & Route Planner */}
            <div className="lg:col-span-7 space-y-3">
              <div className="flex items-center justify-between border-b border-stone-800 pb-2">
                <div className="inline-flex rounded-lg border border-stone-800 bg-stone-950 p-0.5 text-xs">
                  <button
                    onClick={() => setRightTab("pool")}
                    className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 font-semibold transition-colors cursor-pointer ${
                      rightTab === "pool"
                        ? "bg-amber-500/20 text-amber-300"
                        : "text-stone-400 hover:text-stone-200"
                    }`}
                  >
                    <Layers className="h-3.5 w-3.5" />
                    <span>
                      Possible Modifiers ({analysis?.modPool.length ?? 0})
                    </span>
                  </button>
                  <button
                    onClick={() => setRightTab("routes")}
                    className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 font-semibold transition-colors cursor-pointer ${
                      rightTab === "routes"
                        ? "bg-amber-500/20 text-amber-300"
                        : "text-stone-400 hover:text-stone-200"
                    }`}
                  >
                    <Compass className="h-3.5 w-3.5" />
                    <span>
                      Crafting Routes &amp; Costs
                      {routePlan ? ` (${routePlan.routes.length})` : ""}
                    </span>
                  </button>
                  <button
                    onClick={() => setRightTab("sim")}
                    className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 font-semibold transition-colors cursor-pointer ${
                      rightTab === "sim"
                        ? "bg-indigo-500/25 text-indigo-300"
                        : "text-stone-400 hover:text-stone-200"
                    }`}
                  >
                    <FlaskConical className="h-3.5 w-3.5" />
                    <span>Simulator</span>
                  </button>
                  <button
                    onClick={() => setRightTab("mc")}
                    className={`inline-flex items-center gap-1.5 rounded-md px-3 py-1.5 font-semibold transition-colors cursor-pointer ${
                      rightTab === "mc"
                        ? "bg-amber-500/20 text-amber-300"
                        : "text-stone-400 hover:text-stone-200"
                    }`}
                  >
                    <BarChart3 className="h-3.5 w-3.5" />
                    <span>Monte Carlo</span>
                  </button>
                </div>

                {analyzing && (
                  <span className="text-[11px] text-amber-300">Analyzing mod pool...</span>
                )}
              </div>

              {rightTab === "pool" && analysis && (
                <ModPoolExplorer
                  modPool={analysis.modPool}
                  effectiveIlvl={analysis.effectiveIlvl}
                  canCraft={analysis.canCraft}
                  selectedGroupId={activeTarget?.groupId}
                  onPlanAdd={handlePlanAdd}
                  onPlanRemove={handlePlanRemove}
                />
              )}

              {rightTab === "routes" && (
                <RoutePlannerView
                  item={item}
                  league={league}
                  divineToExalted={analysis?.divineToExalted ?? 100}
                  plan={routePlan}
                  loading={planningRoute}
                  onChangeMinTier={handleChangeMinTier}
                  onBackToPool={() => setRightTab("pool")}
                  onOpenMonteCarlo={() => setRightTab("mc")}
                />
              )}

              {rightTab === "sim" && analysis && (
                <CraftingSimulatorView
                  key={item.id}
                  baseItem={item}
                  league={league}
                  canCraft={analysis.canCraft}
                  quickAction={simQuickAction}
                />
              )}

              {rightTab === "mc" && analysis && (
                <MonteCarloView
                  key={item.id}
                  item={item}
                  league={league}
                  divineToExalted={analysis.divineToExalted}
                  modPool={analysis.modPool}
                  canCraft={analysis.canCraft}
                />
              )}
            </div>
          </div>
        </>
      )}
    </div>
  );
}

function MetricChip({
  label,
  value,
  mono = false,
}: {
  label: string;
  value: string;
  mono?: boolean;
}) {
  return (
    <div className="rounded-lg border border-stone-800/90 bg-stone-900/50 px-3 py-2">
      <div className="text-[10px] uppercase tracking-wider text-stone-500">{label}</div>
      <div
        className={`mt-0.5 truncate text-xs font-semibold text-stone-200 ${
          mono ? "font-mono text-amber-200" : ""
        }`}
        title={value}
      >
        {value}
      </div>
    </div>
  );
}
