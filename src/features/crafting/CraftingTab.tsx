import { useCallback, useEffect, useRef, useState } from "react";
import {
  AlertTriangle,
  BarChart3,
  ChevronDown,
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
  const [openInsight, setOpenInsight] = useState<"ilvl" | "potential" | "polish" | null>(null);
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

  // Reset active route / tab / insights ONLY when the selected item ID changes (not on buildFocus change)
  useEffect(() => {
    setRoutePlan(null);
    setActiveTarget(null);
    setSimQuickAction(null);
    setRightTab("pool");
    setOpenInsight(null);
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

  const hasIlvlInsight = Boolean(analysis && analysis.canCraft && analysis.ilvlReport);
  const hasPotentialInsight = Boolean(analysis?.craftPotential?.hasHiddenPotential);
  const hasPolishInsight = Boolean(analysis?.polishReport);
  const hasAnyInsight = hasIlvlInsight || hasPotentialInsight || hasPolishInsight;

  const toggleInsight = (key: "ilvl" | "potential" | "polish") => {
    setOpenInsight((prev) => (prev === key ? null : key));
  };

  return (
    <div className="mx-auto max-w-7xl space-y-4">
      {/* Compact Top Header & Actions */}
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-stone-800/70 pb-3">
        <div className="flex items-center gap-2 min-w-0">
          <Hammer className="h-4 w-4 shrink-0 text-amber-400" />
          <h2 className="text-base font-bold tracking-tight text-stone-100">
            Crafting Assistant
          </h2>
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
          {/* Unified Craft Summary & Build Focus Strip */}
          {analysis && (
            <div className="flex flex-col gap-2 border-b border-stone-800/60 pb-3 sm:flex-row sm:flex-wrap sm:items-center sm:justify-between">
              <div className="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-stone-300">
                <span className="font-semibold text-stone-100">{analysis.detectedArchetype}</span>
                <span className="text-stone-600">·</span>
                <span>
                  {analysis.itemClassLabel} / {analysis.defenceProfile}
                </span>
                <span className="text-stone-600">·</span>
                <span className="font-mono text-amber-200">iLvl {analysis.effectiveIlvl}</span>
                <span className="text-stone-600">·</span>
                <span className="font-mono text-stone-200">
                  {analysis.openPrefixes}/{analysis.maxPrefixes}P · {analysis.openSuffixes}/
                  {analysis.maxSuffixes}S open
                </span>
                <span className="text-stone-600">·</span>
                <span className="text-stone-400">
                  {analysis.economySource === "default"
                    ? "Est. prices"
                    : analysis.economySource}
                </span>
              </div>

              <div className="flex flex-wrap items-center gap-1.5">
                <span className="text-[10px] font-semibold uppercase tracking-wider text-stone-500">
                  Focus
                </span>
                <div className="inline-flex flex-wrap items-center gap-0.5 bg-stone-950/70 p-0.5">
                  {BUILD_FOCUS_OPTIONS.map((opt) => (
                    <button
                      key={opt.id}
                      onClick={() => setBuildFocus(opt.id)}
                      className={`px-2 py-0.5 text-[11px] font-medium transition-colors cursor-pointer ${
                        buildFocus === opt.id
                          ? "bg-amber-500/20 text-amber-300"
                          : "text-stone-400 hover:bg-stone-900 hover:text-stone-200"
                      }`}
                    >
                      {opt.label}
                    </button>
                  ))}
                </div>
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
            {/* Left Column: Item + Current Affixes + Recommendations + Collapsible Insights */}
            <div className="lg:col-span-5 space-y-4">
              <ItemHeader item={item} />

              {/* 1-2 Mod Regal vs Alchemy & Starter Upgrade Decision Card */}
              {analysis?.starterUpgrade && (
                <TwoModDecisionCard
                  report={analysis.starterUpgrade}
                  onSimulateOption={handleSimulateStarterOption}
                />
              )}

              {/* Current Item Affixes with crisp, low-noise tags */}
              {analysis && analysis.existingMods.length > 0 && (
                <div className="border border-stone-800 bg-stone-900/40">
                  <div className="flex items-center justify-between border-b border-stone-800/70 px-3.5 py-2">
                    <h3 className="text-[11px] font-bold uppercase tracking-wider text-stone-300">
                      Current Modifiers
                    </h3>
                    <span className="font-mono text-[10px] text-stone-500">
                      {analysis.existingMods.length} mods
                    </span>
                  </div>

                  <div className="divide-y divide-stone-800/60">
                    {analysis.existingMods.map((mod) => (
                      <div
                        key={mod.modId}
                        className="flex items-start justify-between gap-2.5 px-3.5 py-2.5"
                      >
                        <div className="min-w-0 flex-1">
                          <div className="flex flex-wrap items-center gap-1.5">
                            {mod.side && (
                              <span className="font-mono text-[10px] font-semibold uppercase text-stone-400">
                                {mod.side === "prefix" ? "P" : "S"}
                              </span>
                            )}
                            {mod.tier != null && (
                              <span className="bg-stone-800/80 px-1 py-0.5 font-mono text-[10px] font-semibold text-stone-300">
                                T{mod.tier}
                              </span>
                            )}
                            {mod.isFractured && (
                              <span className="bg-amber-500/15 px-1.5 py-0.5 text-[10px] font-semibold uppercase text-amber-300">
                                Fractured
                              </span>
                            )}
                            {mod.verdict === "keep" && !mod.isFractured && (
                              <span className="bg-emerald-500/15 px-1.5 py-0.5 text-[10px] font-semibold uppercase text-emerald-300">
                                Keep
                              </span>
                            )}
                            {mod.verdict === "remove" && (
                              <span className="bg-rose-500/15 px-1.5 py-0.5 text-[10px] font-semibold uppercase text-rose-300">
                                Weak
                              </span>
                            )}
                            {mod.isLowestIlvlTarget && !mod.isFractured && (
                              <span
                                title="Lowest estimated iLvl mod — Omen of Whittling target"
                                className="bg-amber-500/15 px-1.5 py-0.5 text-[10px] font-semibold text-amber-300"
                              >
                                Whittling
                              </span>
                            )}
                          </div>
                          <div className="mt-1 text-xs leading-snug text-stone-200">
                            {mod.text}
                          </div>
                        </div>

                        {analysis.canCraft && !mod.isFractured && (
                          <button
                            onClick={() => handlePlanRemove(mod.modId)}
                            title="Plan routes to remove or replace this modifier"
                            className="shrink-0 inline-flex items-center gap-1 border border-stone-800 bg-stone-950/70 px-2 py-1 text-[10px] font-medium text-stone-400 hover:border-rose-500/50 hover:text-rose-200 transition-colors cursor-pointer"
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

              {/* Collapsible Additional Insights (collapsed by default) */}
              {analysis && hasAnyInsight && (
                <div className="space-y-2.5 pt-1">
                  <div className="flex flex-wrap items-center gap-1.5">
                    <span className="mr-1 text-[10px] font-semibold uppercase tracking-wider text-stone-500">
                      Additional Insights
                    </span>

                    {hasIlvlInsight && (
                      <button
                        type="button"
                        onClick={() => toggleInsight("ilvl")}
                        className={`inline-flex items-center gap-1 border px-2 py-1 text-[11px] font-medium transition-colors cursor-pointer ${
                          openInsight === "ilvl"
                            ? "border-amber-500/50 bg-amber-500/15 text-amber-200"
                            : "border-stone-800 bg-stone-900/50 text-stone-300 hover:border-stone-700 hover:text-stone-100"
                        }`}
                      >
                        <span>iLvl Breakpoints</span>
                        <ChevronDown
                          className={`h-3 w-3 transition-transform ${
                            openInsight === "ilvl" ? "rotate-180 text-amber-300" : "text-stone-500"
                          }`}
                        />
                      </button>
                    )}

                    {hasPotentialInsight && (
                      <button
                        type="button"
                        onClick={() => toggleInsight("potential")}
                        className={`inline-flex items-center gap-1 border px-2 py-1 text-[11px] font-medium transition-colors cursor-pointer ${
                          openInsight === "potential"
                            ? "border-amber-500/50 bg-amber-500/15 text-amber-200"
                            : "border-stone-800 bg-stone-900/50 text-stone-300 hover:border-stone-700 hover:text-stone-100"
                        }`}
                      >
                        <span>Craft Potential</span>
                        <ChevronDown
                          className={`h-3 w-3 transition-transform ${
                            openInsight === "potential"
                              ? "rotate-180 text-amber-300"
                              : "text-stone-500"
                          }`}
                        />
                      </button>
                    )}

                    {hasPolishInsight && (
                      <button
                        type="button"
                        onClick={() => toggleInsight("polish")}
                        className={`inline-flex items-center gap-1 border px-2 py-1 text-[11px] font-medium transition-colors cursor-pointer ${
                          openInsight === "polish"
                            ? "border-amber-500/50 bg-amber-500/15 text-amber-200"
                            : "border-stone-800 bg-stone-900/50 text-stone-300 hover:border-stone-700 hover:text-stone-100"
                        }`}
                      >
                        <span>Endgame Polish</span>
                        <ChevronDown
                          className={`h-3 w-3 transition-transform ${
                            openInsight === "polish"
                              ? "rotate-180 text-amber-300"
                              : "text-stone-500"
                          }`}
                        />
                      </button>
                    )}
                  </div>

                  {openInsight === "ilvl" && hasIlvlInsight && (
                    <IlvlBreakpointsCard report={analysis.ilvlReport} />
                  )}

                  {openInsight === "potential" && analysis.craftPotential && (
                    <CraftPotentialCard report={analysis.craftPotential} />
                  )}

                  {openInsight === "polish" && hasPolishInsight && (
                    <EndgamePolishCard report={analysis.polishReport} />
                  )}
                </div>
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
