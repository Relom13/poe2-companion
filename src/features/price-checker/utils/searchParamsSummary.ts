import type {
  ParsedItem,
  TradeSearchRequest,
  TradeStatusOption,
} from "../../../core/types";
import { getBreakpointStatIds } from "./valuationRequest";

export type SearchParamMode = "auto" | "custom" | "broaden" | "polish_roi";

export interface SearchParamChip {
  label: string;
  value?: string;
  tone?: "amber" | "stone" | "sky" | "emerald" | "rose";
  dropped?: boolean;
  dropReason?: string;
}

export interface ResolvedStatFilter {
  statId: string;
  label: string;
  min: number | null;
  max: number | null;
  unit?: "%" | "";
  isPseudo: boolean;
  isBreakpoint: boolean;
  sentToApi: boolean;
  dropReason?: string;
}

export interface LocalScoringSummary {
  mods: Array<{
    label: string;
    value: number;
    weight: number;
    isBreakpoint: boolean;
  }>;
  totals: string[];
}

export interface SearchParamsSummary {
  statusLabel: string;
  fetchLimit: number;
  complexityLevel: number;
  identityChips: SearchParamChip[];
  equipmentChips: SearchParamChip[];
  statFilters: ResolvedStatFilter[];
  sentStatCount: number;
  droppedStatCount: number;
  localScoring: LocalScoringSummary | null;
}

function isPseudoStat(statId: string): boolean {
  return statId.trim().toLowerCase().startsWith("pseudo.");
}

function formatStatusLabel(status: TradeStatusOption | string): string {
  if (status === "securable") return "Instant Buyout";
  if (status === "online") return "Online";
  return "Any Status";
}

function formatRarityLabel(rarity: string): string {
  const r = rarity.trim().toLowerCase();
  if (r === "nonunique") return "Non-Unique";
  if (r === "normal") return "Normal";
  if (r === "magic") return "Magic";
  if (r === "rare") return "Rare";
  if (r === "unique") return "Unique";
  return rarity;
}

function formatCategoryLabel(category: string, item: ParsedItem | null): string {
  if (item?.itemClass) {
    return item.itemClass;
  }
  const parts = category.split(".");
  const tail = parts[parts.length - 1] || category;
  return tail
    .replace(/_/g, " ")
    .replace(/\b\w/g, (ch) => ch.toUpperCase());
}

function resolveStatLabel(
  statId: string,
  item: ParsedItem | null
): { label: string; unit: "%" | "" } {
  const sf = item?.valuation?.smartFilters;
  if (sf?.pseudoResistanceStatId && sf.pseudoResistanceStatId === statId) {
    return { label: "Pseudo Total Elemental Resistance", unit: "%" };
  }
  if (
    sf?.pseudoFlatAttackDamageStatId &&
    sf.pseudoFlatAttackDamageStatId === statId
  ) {
    return { label: "Pseudo Flat Attack Damage", unit: "" };
  }
  if (sf?.pseudoAttributesStatId && sf.pseudoAttributesStatId === statId) {
    return { label: "Pseudo Total Attributes", unit: "" };
  }

  const matchedMod = item?.modifiers.find((m) => m.tradeStatId === statId);
  if (matchedMod) {
    const raw =
      matchedMod.tradeStatText?.trim() ||
      matchedMod.normalizedText?.trim() ||
      matchedMod.text;
    const isPercent = raw.includes("%");
    return { label: raw, unit: isPercent ? "%" : "" };
  }

  if (statId.includes("pseudo_total_elemental_resistance")) {
    return { label: "Pseudo Total Elemental Resistance", unit: "%" };
  }
  if (statId.includes("pseudo_total_attributes")) {
    return { label: "Pseudo Total Attributes", unit: "" };
  }
  return { label: statId, unit: "" };
}

/**
 * Mirrors Rust's `build_trade_payload_at_level` simplification rules so the UI shows
 * the exact effective parameters sent to GGG Trade2 alongside any dropped filters
 * and local similarity scoring traits.
 */
export function summarizeTradeSearchRequest(params: {
  request: TradeSearchRequest;
  item: ParsedItem | null;
  complexityLevel?: number;
}): SearchParamsSummary {
  const { request, item, complexityLevel = 0 } = params;
  const maxAndStats =
    complexityLevel === 0
      ? 3
      : complexityLevel === 1
      ? 2
      : complexityLevel === 2
      ? 1
      : 0;
  const allowPseudo = complexityLevel === 0;
  const allowOptionalMisc = complexityLevel <= 1;

  const identityChips: SearchParamChip[] = [];

  if (request.useExactUnique && request.itemName) {
    identityChips.push({
      label: "Unique",
      value: request.itemName,
      tone: "amber",
    });
  } else if (request.baseType) {
    identityChips.push({
      label: "Base",
      value: request.baseType,
      tone: "amber",
    });
  } else if (request.categoryFilter) {
    identityChips.push({
      label: "Slot",
      value: formatCategoryLabel(request.categoryFilter, item),
      tone: "amber",
    });
  }

  if (request.rarityFilter) {
    identityChips.push({
      label: "Rarity",
      value: formatRarityLabel(request.rarityFilter),
      tone: "stone",
    });
  }

  if (request.identified === false) {
    identityChips.push({
      label: "Unidentified",
      tone: "sky",
    });
  }

  if (request.corrupted !== null) {
    identityChips.push({
      label: "Corrupted",
      value: request.corrupted ? "Yes" : "No",
      tone: request.corrupted ? "rose" : "stone",
    });
  }

  if (request.minItemLevel !== null && request.minItemLevel !== undefined) {
    identityChips.push({
      label: "iLvl",
      value: `≥ ${request.minItemLevel}`,
      tone: "stone",
      dropped: !allowOptionalMisc,
      dropReason: !allowOptionalMisc ? "Dropped at complexity L2+" : undefined,
    });
  }

  if (request.minQuality !== null && request.minQuality !== undefined) {
    identityChips.push({
      label: "Quality",
      value: `≥ ${request.minQuality}%`,
      tone: "sky",
      dropped: !allowOptionalMisc,
      dropReason: !allowOptionalMisc ? "Dropped at complexity L2+" : undefined,
    });
  }

  if (request.minRuneSockets !== null && request.minRuneSockets !== undefined) {
    identityChips.push({
      label: "Sockets",
      value: `≥ ${request.minRuneSockets}`,
      tone: "sky",
    });
  }

  const equipmentChips: SearchParamChip[] = [];
  if (request.minTotalDps !== null && request.minTotalDps !== undefined) {
    equipmentChips.push({
      label: "DPS",
      value: `≥ ${request.minTotalDps}`,
      tone: "amber",
    });
  }
  if (request.minPhysicalDps !== null && request.minPhysicalDps !== undefined) {
    equipmentChips.push({
      label: "pDPS",
      value: `≥ ${request.minPhysicalDps}`,
      tone: "amber",
    });
  }
  if (request.minElementalDps !== null && request.minElementalDps !== undefined) {
    equipmentChips.push({
      label: "eDPS",
      value: `≥ ${request.minElementalDps}`,
      tone: "amber",
    });
  }
  if (request.minArmour !== null && request.minArmour !== undefined) {
    equipmentChips.push({
      label: "Armour",
      value: `≥ ${request.minArmour}`,
      tone: "stone",
    });
  }
  if (request.minEvasion !== null && request.minEvasion !== undefined) {
    equipmentChips.push({
      label: "Evasion",
      value: `≥ ${request.minEvasion}`,
      tone: "stone",
    });
  }
  if (request.minEnergyShield !== null && request.minEnergyShield !== undefined) {
    equipmentChips.push({
      label: "ES",
      value: `≥ ${request.minEnergyShield}`,
      tone: "sky",
    });
  }
  if (request.minSpirit !== null && request.minSpirit !== undefined) {
    equipmentChips.push({
      label: "Spirit",
      value: `≥ ${request.minSpirit}`,
      tone: "amber",
    });
  }

  const bpIds = getBreakpointStatIds(item);
  const statFilters: ResolvedStatFilter[] = [];
  let acceptedCount = 0;

  for (const f of request.filters) {
    const pseudo = isPseudoStat(f.statId);
    const { label, unit } = resolveStatLabel(f.statId, item);
    const isBreakpoint = bpIds.has(f.statId);

    if (pseudo && !allowPseudo) {
      statFilters.push({
        statId: f.statId,
        label,
        min: f.min,
        max: f.max,
        unit,
        isPseudo: true,
        isBreakpoint,
        sentToApi: false,
        dropReason: "Pseudo stripped for anonymous Trade2",
      });
      continue;
    }

    if (acceptedCount < maxAndStats) {
      acceptedCount += 1;
      statFilters.push({
        statId: f.statId,
        label,
        min: f.min,
        max: f.max,
        unit,
        isPseudo: pseudo,
        isBreakpoint,
        sentToApi: true,
      });
    } else {
      statFilters.push({
        statId: f.statId,
        label,
        min: f.min,
        max: f.max,
        unit,
        isPseudo: pseudo,
        isBreakpoint,
        sentToApi: false,
        dropReason:
          maxAndStats === 0
            ? "Fallback: base/equipment only"
            : `Over ${maxAndStats}-stat API cap (scored locally)`,
      });
    }
  }

  let localScoring: LocalScoringSummary | null = null;
  if (request.localScoring) {
    const ls = request.localScoring;
    const totals: string[] = [];
    if (ls.totalElementalRes > 0) totals.push(`Ele Res ${ls.totalElementalRes}%`);
    if (ls.totalChaosRes > 0) totals.push(`Chaos Res ${ls.totalChaosRes}%`);
    if (ls.totalAttributes > 0) totals.push(`Attr ${ls.totalAttributes}`);
    if ((ls.totalFlatAttackDamage ?? 0) > 0) {
      totals.push(`Flat Atk ${Math.round(ls.totalFlatAttackDamage!)}`);
    }
    if ((ls.totalDamageAsExtra ?? 0) > 0) {
      totals.push(`Extra Dmg ${ls.totalDamageAsExtra}%`);
    }
    if ((ls.totalCasterIncreasedDamage ?? 0) > 0) {
      totals.push(`Caster Dmg ${ls.totalCasterIncreasedDamage}%`);
    }
    if (ls.totalDps && ls.totalDps > 0) totals.push(`DPS ${Math.round(ls.totalDps)}`);
    if (ls.armour && ls.armour > 0) totals.push(`AR ${ls.armour}`);
    if (ls.evasion && ls.evasion > 0) totals.push(`EV ${ls.evasion}`);
    if (ls.energyShield && ls.energyShield > 0) totals.push(`ES ${ls.energyShield}`);
    if (ls.spirit && ls.spirit > 0) totals.push(`Spirit ${ls.spirit}`);

    if (ls.targetMods.length > 0 || totals.length > 0) {
      localScoring = {
        mods: ls.targetMods.map((m) => ({
          label: m.label,
          value: m.value,
          weight: m.weight,
          isBreakpoint: m.isBreakpoint,
        })),
        totals,
      };
    }
  }

  const sentStatCount = statFilters.filter((s) => s.sentToApi).length;
  const droppedStatCount = statFilters.length - sentStatCount;

  return {
    statusLabel: formatStatusLabel(request.statusOption),
    fetchLimit: request.fetchLimit ?? 10,
    complexityLevel,
    identityChips,
    equipmentChips,
    statFilters,
    sentStatCount,
    droppedStatCount,
    localScoring,
  };
}
