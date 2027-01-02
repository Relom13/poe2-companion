import { useEffect, useMemo, useRef, useState } from "react";
import { ChevronDown, ChevronUp } from "lucide-react";
import {
  WaystoneSafetyCard,
  type WaystoneSafetyReport,
} from "./WaystoneSafetyCard";
import {
  BuildCompareCard,
  type BuildUpgradeReport,
} from "../../build-guide/components/BuildCompareCard";
import { BasePotentialCard } from "../../crafting/components/BasePotentialCard";
import { CorruptionPotentialCard } from "../../crafting/components/CorruptionPotentialCard";
import { CraftPotentialCard } from "../../crafting/components/CraftPotentialCard";
import { OverlayCraftingCard } from "../../crafting/components/OverlayCraftingCard";
import type {
  CorruptedJackpotInspection,
  ParsedItem,
  PolishRoiComparison,
} from "../../../core/types";

type InsightKey =
  | "waystone"
  | "build"
  | "base"
  | "corruption"
  | "craft"
  | "quickCraft";

interface InsightChip {
  key: InsightKey;
  label: string;
  dotClass: string;
  activeClass: string;
}

interface ItemInsightsAccordionProps {
  item: ParsedItem;
  waystoneReport?: WaystoneSafetyReport | null;
  buildReport?: BuildUpgradeReport | null;
  jackpotInspection?: CorruptedJackpotInspection | null;
  inspectingJackpots?: boolean;
  polishRoi?: PolishRoiComparison | null;
  checkingPolishRoi?: boolean;
  rateLimitDisabled?: boolean;
  onInspectJackpots?: () => void;
  onOpenExternal?: (url: string) => void;
  onApplyCraftPreset?: (action: string) => void;
  onComparePolishRoi?: () => void;
  showOverlayCrafting?: boolean;
  league?: string;
  onOpenDashboard?: () => void;
  compact?: boolean;
}

function isDangerousWaystone(report: WaystoneSafetyReport | null | undefined): boolean {
  if (!report) return false;
  return report.verdict.toLowerCase() === "rip" || report.ripCount > 0;
}

export function ItemInsightsAccordion({
  item,
  waystoneReport = null,
  buildReport = null,
  jackpotInspection = null,
  inspectingJackpots = false,
  polishRoi = null,
  checkingPolishRoi = false,
  rateLimitDisabled = false,
  onInspectJackpots,
  onOpenExternal,
  onApplyCraftPreset,
  onComparePolishRoi,
  showOverlayCrafting = false,
  league = "Standard",
  onOpenDashboard,
  compact = false,
}: ItemInsightsAccordionProps) {
  const [expanded, setExpanded] = useState<InsightKey | null>(() =>
    isDangerousWaystone(waystoneReport) ? "waystone" : null
  );
  const userToggledForItemRef = useRef<string | null>(null);
  const prevItemIdRef = useRef<string>(item.id);

  // Reset expanded state when switching to a different item.
  useEffect(() => {
    if (prevItemIdRef.current !== item.id) {
      prevItemIdRef.current = item.id;
      userToggledForItemRef.current = null;
      setExpanded(isDangerousWaystone(waystoneReport) ? "waystone" : null);
    }
  }, [item.id, waystoneReport]);

  // Auto-expand waystone warning if the async report arrives with RIP/dangerous mods
  // and the user hasn't manually interacted with chips for this item yet.
  useEffect(() => {
    if (
      isDangerousWaystone(waystoneReport) &&
      userToggledForItemRef.current !== item.id
    ) {
      setExpanded("waystone");
    }
  }, [item.id, waystoneReport]);

  const hasBuildInsight = Boolean(
    buildReport &&
      (buildReport.comparisons.length > 0 ||
        buildReport.requirementWarnings.length > 0)
  );
  const basePotential = item.valuation?.basePotential ?? null;
  const corruptionPotential = item.valuation?.corruptionPotential ?? null;
  const craftPotential = item.valuation?.craftPotential?.hasHiddenPotential
    ? item.valuation.craftPotential
    : null;
  const canShowQuickCraft =
    showOverlayCrafting &&
    !item.flags.corrupted &&
    item.rarity !== "currency" &&
    item.rarity !== "gem" &&
    item.rarity !== "quest";

  const chips = useMemo<InsightChip[]>(() => {
    const list: InsightChip[] = [];

    if (waystoneReport) {
      const verdict = waystoneReport.verdict.toLowerCase();
      if (verdict === "rip" || waystoneReport.ripCount > 0) {
        list.push({
          key: "waystone",
          label: `Waystone: RIP (${waystoneReport.ripCount || 1})`,
          dotClass: "bg-rose-400",
          activeClass: "border-rose-500/60 bg-rose-950/50 text-rose-200",
        });
      } else if (verdict === "caution" || waystoneReport.cautionCount > 0) {
        list.push({
          key: "waystone",
          label: `Waystone: Caution`,
          dotClass: "bg-amber-400",
          activeClass: "border-amber-500/55 bg-amber-950/45 text-amber-200",
        });
      } else {
        list.push({
          key: "waystone",
          label: "Waystone: Safe",
          dotClass: "bg-emerald-400",
          activeClass: "border-emerald-500/50 bg-emerald-950/45 text-emerald-200",
        });
      }
    }

    if (hasBuildInsight && buildReport) {
      const verdicts = buildReport.comparisons.map((c) => c.verdict.toLowerCase());
      if (verdicts.includes("upgrade")) {
        list.push({
          key: "build",
          label: "Build: Upgrade",
          dotClass: "bg-emerald-400",
          activeClass: "border-emerald-500/50 bg-emerald-950/45 text-emerald-200",
        });
      } else if (verdicts.includes("sidegrade")) {
        list.push({
          key: "build",
          label: "Build: Sidegrade",
          dotClass: "bg-amber-400",
          activeClass: "border-amber-500/50 bg-amber-950/45 text-amber-200",
        });
      } else if (verdicts.includes("downgrade")) {
        list.push({
          key: "build",
          label: "Build: Downgrade",
          dotClass: "bg-rose-400",
          activeClass: "border-rose-500/50 bg-rose-950/45 text-rose-200",
        });
      } else {
        list.push({
          key: "build",
          label: "Build Check",
          dotClass: "bg-amber-400",
          activeClass: "border-amber-500/50 bg-amber-950/45 text-amber-200",
        });
      }
    }

    if (basePotential) {
      const isWarning = basePotential.tier === "corruptedBaseWarning";
      const isChase =
        basePotential.tier === "chaseChanceBase" ||
        basePotential.tier === "exceptionalBase";
      list.push({
        key: "base",
        label: isWarning ? "Base Warning" : "Base Potential",
        dotClass: isWarning
          ? "bg-rose-400"
          : isChase
          ? "bg-amber-400"
          : "bg-sky-400",
        activeClass: isWarning
          ? "border-rose-500/50 bg-rose-950/45 text-rose-200"
          : isChase
          ? "border-amber-500/50 bg-amber-950/45 text-amber-200"
          : "border-sky-500/50 bg-sky-950/45 text-sky-200",
      });
    }

    if (corruptionPotential) {
      const hasJackpot = corruptionPotential.alreadyHitJackpots.length > 0;
      list.push({
        key: "corruption",
        label: hasJackpot ? "Vaal Jackpot" : "Vaal Potential",
        dotClass: hasJackpot ? "bg-rose-400" : "bg-orange-400",
        activeClass: hasJackpot
          ? "border-rose-500/55 bg-rose-950/45 text-rose-200"
          : "border-orange-500/50 bg-orange-950/40 text-orange-200",
      });
    }

    if (craftPotential) {
      list.push({
        key: "craft",
        label: "Craft Potential",
        dotClass: "bg-emerald-400",
        activeClass: "border-emerald-500/50 bg-emerald-950/45 text-emerald-200",
      });
    }

    if (canShowQuickCraft) {
      list.push({
        key: "quickCraft",
        label: "Quick Craft",
        dotClass: "bg-amber-400",
        activeClass: "border-amber-500/50 bg-amber-950/45 text-amber-200",
      });
    }

    return list;
  }, [
    waystoneReport,
    hasBuildInsight,
    buildReport,
    basePotential,
    corruptionPotential,
    craftPotential,
    canShowQuickCraft,
  ]);

  if (chips.length === 0) {
    return null;
  }

  const activeKey =
    expanded && chips.some((c) => c.key === expanded) ? expanded : null;

  const handleToggle = (key: InsightKey) => {
    userToggledForItemRef.current = item.id;
    setExpanded((prev) => (prev === key ? null : key));
  };

  return (
    <div className="space-y-2">
      <div className="flex flex-wrap items-center gap-1.5">
        {chips.map((chip) => {
          const isOpen = activeKey === chip.key;
          return (
            <button
              key={chip.key}
              type="button"
              onClick={() => handleToggle(chip.key)}
              aria-expanded={isOpen}
              className={`inline-flex items-center gap-1.5 border px-2 py-1 text-[11px] font-medium transition-colors cursor-pointer ${
                isOpen
                  ? chip.activeClass
                  : "border-stone-800 bg-stone-900/70 text-stone-300 hover:border-stone-700 hover:text-stone-100"
              }`}
            >
              <span className={`h-1.5 w-1.5 shrink-0 rounded-full ${chip.dotClass}`} />
              <span>{chip.label}</span>
              {isOpen ? (
                <ChevronUp className="h-3 w-3 opacity-75" />
              ) : (
                <ChevronDown className="h-3 w-3 opacity-60" />
              )}
            </button>
          );
        })}
      </div>

      {activeKey === "waystone" && waystoneReport && (
        <WaystoneSafetyCard report={waystoneReport} compact={compact} />
      )}

      {activeKey === "build" && buildReport && (
        <BuildCompareCard report={buildReport} compact={compact} />
      )}

      {activeKey === "base" && basePotential && (
        <BasePotentialCard report={basePotential} compact={compact} />
      )}

      {activeKey === "corruption" && corruptionPotential && (
        <CorruptionPotentialCard
          report={corruptionPotential}
          inspection={jackpotInspection}
          inspecting={inspectingJackpots}
          onInspectJackpots={onInspectJackpots}
          onOpenExternal={onOpenExternal}
          disabled={rateLimitDisabled}
          compact={compact}
        />
      )}

      {activeKey === "craft" && craftPotential && (
        <CraftPotentialCard
          report={craftPotential}
          polishRoi={polishRoi}
          checkingPolishRoi={checkingPolishRoi}
          onComparePolishRoi={onComparePolishRoi}
          onApplyPreset={onApplyCraftPreset}
          disabled={rateLimitDisabled}
          compact={compact}
        />
      )}

      {activeKey === "quickCraft" && canShowQuickCraft && onOpenDashboard && (
        <OverlayCraftingCard
          item={item}
          league={league}
          onOpenDashboard={onOpenDashboard}
        />
      )}
    </div>
  );
}
