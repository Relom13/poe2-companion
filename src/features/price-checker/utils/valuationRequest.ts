import type {
  FilterSelection,
  LocalScoringMod,
  LocalScoringProfile,
  ParsedItem,
  TradeSearchRequest,
  TradeSearchResponse,
  TradeStatFilterInput,
  TradeStatGroupInput,
  TradeStatusOption,
} from "../../../core/types";

export type FilterPresetMode = "smart" | "strict" | "base";

export interface SmartToggleState {
  useCategorySearch: boolean;
  rarityFilter: string | null;
  corruptedFilter: boolean | null;
  useMinIlvl: boolean;
  minIlvlValue: number | null;
  useMinQuality: boolean;
  useMinSockets: boolean;
  useMinDps: boolean;
  use20qDps: boolean;
  useFinishedPolishStats: boolean;
  useMinDefence: boolean;
  useMinSpirit: boolean;
  usePseudoRes: boolean;
  usePseudoFlatAttackDmg: boolean;
  usePseudoAttr: boolean;
}

export function initSmartToggles(item: ParsedItem): SmartToggleState {
  const sf = item.valuation?.smartFilters;
  return {
    useCategorySearch: Boolean(sf?.preferCategoryOverBase && sf?.categoryFilter),
    rarityFilter: sf?.rarityFilter ?? null,
    corruptedFilter: sf?.corruptedFilter ?? (item.flags.corrupted ? true : null),
    useMinIlvl: sf?.minItemLevel !== null && sf?.minItemLevel !== undefined,
    minIlvlValue: sf?.minItemLevel ?? item.itemLevel,
    useMinQuality: sf?.minQuality !== null && sf?.minQuality !== undefined,
    useMinSockets: sf?.minRuneSockets !== null && sf?.minRuneSockets !== undefined,
    useMinDps: Boolean(sf?.minTotalDps || sf?.minPhysicalDps),
    use20qDps: false,
    useFinishedPolishStats: false,
    useMinDefence: Boolean(sf?.minArmour || sf?.minEvasion || sf?.minEnergyShield),
    useMinSpirit: Boolean(sf?.minSpirit),
    usePseudoRes: Boolean(sf?.usePseudoResistances),
    usePseudoFlatAttackDmg: Boolean(sf?.usePseudoFlatAttackDamage),
    usePseudoAttr: Boolean(sf?.usePseudoAttributes),
  };
}

export function applyCraftPresetAction(
  item: ParsedItem,
  currentToggles: SmartToggleState,
  currentSelections: Record<string, FilterSelection>,
  action: string
): { toggles: SmartToggleState; selections: Record<string, FilterSelection> } {
  const plans = new Map(
    (item.valuation?.smartFilters.modifierPlans ?? []).map((p) => [p.modId, p])
  );
  const fp = item.valuation?.craftPotential?.finishedProjection;

  if (action === "finished_stats" && fp) {
    return {
      toggles: {
        ...currentToggles,
        useFinishedPolishStats: true,
        use20qDps: false,
        useMinDps: Boolean(fp.finishedTotalDps),
        useMinDefence: Boolean(fp.finishedAr || fp.finishedEv || fp.finishedEs),
      },
      selections: currentSelections,
    };
  }

  if (action === "fractured_only") {
    const nextSel: Record<string, FilterSelection> = {};
    for (const m of item.modifiers) {
      const plan = plans.get(m.id);
      const minVal =
        plan?.recommendedMin !== undefined && plan?.recommendedMin !== null
          ? plan.recommendedMin
          : m.primaryValue !== null
          ? Math.floor(m.primaryValue * 0.9)
          : null;
      nextSel[m.id] = {
        enabled: m.isFractured && m.tradeStatId !== null,
        min: minVal !== null ? String(minVal) : "",
      };
    }
    return {
      toggles: {
        ...currentToggles,
        useMinDps: false,
        useFinishedPolishStats: false,
        useMinDefence: false,
        useMinSpirit: false,
        usePseudoRes: false,
        usePseudoFlatAttackDmg: false,
        usePseudoAttr: false,
        corruptedFilter: false,
        useMinIlvl: item.itemLevel !== null,
        minIlvlValue: item.itemLevel !== null && item.itemLevel >= 78 ? item.itemLevel : null,
      },
      selections: nextSel,
    };
  }

  if (action === "prefixes_only" || action === "suffixes_only") {
    const targetKind = action === "prefixes_only" ? "prefix" : "suffix";
    const nextSel: Record<string, FilterSelection> = {};
    for (const m of item.modifiers) {
      const plan = plans.get(m.id);
      const isWeak = m.tier !== null && m.tier >= 5;
      const minVal =
        plan?.recommendedMin !== undefined && plan?.recommendedMin !== null
          ? plan.recommendedMin
          : m.primaryValue !== null
          ? Math.floor(m.primaryValue * 0.9)
          : null;
      nextSel[m.id] = {
        enabled: m.kind === targetKind && !isWeak && m.tradeStatId !== null,
        min: minVal !== null ? String(minVal) : "",
      };
    }
    return {
      toggles: {
        ...currentToggles,
        useMinDps: false,
        useFinishedPolishStats: false,
        useMinDefence: false,
        usePseudoRes: false,
        usePseudoFlatAttackDmg: false,
        usePseudoAttr: false,
        corruptedFilter: false,
      },
      selections: nextSel,
    };
  }

  return { toggles: currentToggles, selections: currentSelections };
}

export function getBreakpointStatIds(item: ParsedItem | null): Set<string> {
  const out = new Set<string>();
  if (!item?.valuation) return out;
  const bpModIds = new Set(
    item.valuation.smartFilters.modifierPlans
      .filter((p) => p.isBreakpoint)
      .map((p) => p.modId)
  );
  for (const m of item.modifiers) {
    if ((bpModIds.has(m.id) || m.isOverRolled) && m.tradeStatId) {
      out.add(m.tradeStatId);
    }
  }
  return out;
}

export function getFilterPriorityMap(item: ParsedItem | null): Map<string, number> {
  const map = new Map<string, number>();
  if (!item) return map;
  const sf = item.valuation?.smartFilters;
  const planMap = new Map((sf?.modifierPlans ?? []).map((p) => [p.modId, p]));

  for (const m of item.modifiers) {
    if (!m.tradeStatId) continue;
    const plan = planMap.get(m.id);
    const prio =
      plan?.isBreakpoint || m.isOverRolled ? 100 : (plan?.priority ?? 50);
    const prev = map.get(m.tradeStatId);
    if (prev === undefined || prio > prev) {
      map.set(m.tradeStatId, prio);
    }
  }

  if (sf?.pseudoResistanceStatId) {
    const resPrio = sf.totalElementalRes >= 70 ? 88 : 78;
    const prev = map.get(sf.pseudoResistanceStatId);
    if (prev === undefined || resPrio > prev) {
      map.set(sf.pseudoResistanceStatId, resPrio);
    }
  }

  if (sf?.pseudoFlatAttackDamageStatId) {
    const flatPrio = (sf.totalFlatAttackDamage ?? 0) >= 35 ? 86 : 80;
    const prev = map.get(sf.pseudoFlatAttackDamageStatId);
    if (prev === undefined || flatPrio > prev) {
      map.set(sf.pseudoFlatAttackDamageStatId, flatPrio);
    }
  }

  if (sf?.pseudoAttributesStatId) {
    const attrPrio = sf.totalAttributes >= 60 ? 82 : 74;
    const prev = map.get(sf.pseudoAttributesStatId);
    if (prev === undefined || attrPrio > prev) {
      map.set(sf.pseudoAttributesStatId, attrPrio);
    }
  }

  return map;
}

export function buildSelectionsForPreset(
  item: ParsedItem,
  preset: FilterPresetMode
): Record<string, FilterSelection> {
  const plans = new Map(
    (item.valuation?.smartFilters.modifierPlans ?? []).map((p) => [p.modId, p])
  );
  const out: Record<string, FilterSelection> = {};

  for (const m of item.modifiers) {
    const plan = plans.get(m.id);
    if (preset === "base") {
      out[m.id] = {
        enabled: false,
        min: plan?.recommendedMin != null ? String(plan.recommendedMin) : "",
      };
    } else if (preset === "strict") {
      const can = m.tradeStatId !== null && m.kind !== "rune";
      const minVal = plan?.isBreakpoint
        ? plan.recommendedMin
        : m.primaryValue !== null
        ? m.primaryValue < 0
          ? Math.floor(m.primaryValue * 1.05)
          : Math.floor(m.primaryValue * 0.95)
        : null;
      out[m.id] = {
        enabled: can && !plan?.excludedReason,
        min: minVal !== null && minVal !== undefined ? String(minVal) : "",
      };
    } else {
      const minVal =
        plan?.recommendedMin !== undefined && plan?.recommendedMin !== null
          ? plan.recommendedMin
          : m.primaryValue !== null
          ? m.primaryValue < 0
            ? Math.floor(m.primaryValue * 1.15)
            : Math.floor(m.primaryValue * 0.9)
          : null;
      out[m.id] = {
        enabled: Boolean(plan?.enabled && m.tradeStatId),
        min: minVal !== null ? String(minVal) : "",
      };
    }
  }
  return out;
}

function isElementalResText(normalizedText: string): boolean {
  const n = normalizedText.toLowerCase();
  return (
    n.includes("to all elemental resistances") ||
    n.includes("to fire resistance") ||
    n.includes("to cold resistance") ||
    n.includes("to lightning resistance")
  );
}

function isFlatAttackDamageText(normalizedText: string): boolean {
  const n = normalizedText.toLowerCase();
  return n.includes("adds # to #") && n.includes("damage to attacks");
}

function isAttributeText(normalizedText: string): boolean {
  const n = normalizedText.toLowerCase();
  return (
    n.includes("to all attributes") ||
    n.includes("to strength and ") ||
    n.includes("to dexterity and ") ||
    n.includes("to intelligence and ") ||
    n === "+# to strength" ||
    n === "+# to dexterity" ||
    n === "+# to intelligence"
  );
}

/**
 * Builds a complete offline LocalScoringProfile for Rare items so Rust can re-score
 * all 4-6 valuable modifiers, local Pseudo Elemental Resistances, Chaos Res, Attributes,
 * and exact breakpoints locally with zero GGG API filter limits.
 */
export function buildLocalScoringProfile(item: ParsedItem): LocalScoringProfile | null {
  const isEndgameMapLike =
    item.valuation?.archetype === "endgameTablet" ||
    item.valuation?.archetype === "endgameWaystone";
  if (item.rarity !== "rare" && !isEndgameMapLike) return null;

  const sf = item.valuation?.smartFilters;
  const planMap = new Map((sf?.modifierPlans ?? []).map((p) => [p.modId, p]));
  const targetMods: LocalScoringMod[] = [];

  for (const m of item.modifiers) {
    if (m.kind === "rune") continue;
    const plan = planMap.get(m.id);
    if (
      plan?.excludedReason === "Low-demand stat" ||
      plan?.excludedReason === "In DPS" ||
      plan?.excludedReason === "In Total Def" ||
      plan?.excludedReason === "In Total Spirit"
    ) {
      continue;
    }
    const val = m.primaryValue ?? 1;
    const isBreakpoint = Boolean(plan?.isBreakpoint || m.isOverRolled);
    const isStrongFractured = m.isFractured && (m.tier === 1 || m.tier === 2 || isBreakpoint);
    let weight = 1.0;
    if (isBreakpoint || isStrongFractured) {
      weight = 2.5;
    } else if (m.tier === 1 || m.tier === 2) {
      weight = 1.6;
    } else if (m.tier === 3 || m.tier === 4) {
      weight = 1.25;
    } else if (m.tier !== null && m.tier >= 5) {
      weight = 0.75;
    }

    const shortLabel =
      m.text.length > 26 ? `${m.text.slice(0, 24).trim()}…` : m.text;

    targetMods.push({
      normalizedText: m.normalizedText,
      value: isBreakpoint && plan?.recommendedMin != null ? plan.recommendedMin : val,
      weight,
      isBreakpoint,
      label: shortLabel,
    });
  }

  return {
    targetMods,
    totalElementalRes: sf?.totalElementalRes ?? 0,
    totalChaosRes: sf?.totalChaosRes ?? 0,
    totalAttributes: sf?.totalAttributes ?? 0,
    totalFlatAttackDamage: sf?.totalFlatAttackDamage ?? 0,
    totalDamageAsExtra: sf?.totalDamageAsExtra ?? 0,
    totalCasterIncreasedDamage: sf?.totalCasterIncreasedDamage ?? 0,
    totalDps: item.weapon.totalDps,
    armour: item.defences.armour,
    evasion: item.defences.evasion,
    energyShield: item.defences.energyShield,
    spirit: item.defences.spirit,
  };
}

/**
 * Builds a 1-click Auto-Price query using clean `and` filters (top-priority core stats,
 * exact breakpoints, and equipment DPS/Defence) plus a full LocalScoringProfile so Rust
 * re-scores all 4-6 mods locally without hitting GGG's anonymous complexity limit.
 */
export function buildAutoPriceTradeRequest(params: {
  item: ParsedItem;
  league: string;
  statusOption: TradeStatusOption;
  fetchLimit?: number;
  excludeSellerAccount?: string | null;
}): TradeSearchRequest {
  const { item, league, statusOption, fetchLimit, excludeSellerAccount } = params;
  const baseReq = buildTradeSearchRequest({
    item,
    league,
    statusOption,
    selections: buildSelectionsForPreset(item, "smart"),
    toggles: initSmartToggles(item),
  });

  // Cap Auto-Price stat filters to top 3 (breakpoints first, then commercial priority)
  // for fast, anonymous-safe queries.
  const bpIds = getBreakpointStatIds(item);
  const priorityMap = getFilterPriorityMap(item);
  const cappedFilters = [...baseReq.filters]
    .sort((a, b) => {
      const bpDiff = (bpIds.has(b.statId) ? 1 : 0) - (bpIds.has(a.statId) ? 1 : 0);
      if (bpDiff !== 0) return bpDiff;
      return (priorityMap.get(b.statId) ?? 50) - (priorityMap.get(a.statId) ?? 50);
    })
    .slice(0, 3);

  const profile = baseReq.localScoring ?? buildLocalScoringProfile(item);
  const isComplexRare =
    item.rarity === "rare" && (profile?.targetMods.length ?? 0) >= 4;

  return {
    ...baseReq,
    filters: cappedFilters,
    extraStatGroups: [],
    fetchLimit: fetchLimit ?? (isComplexRare ? 20 : 10),
    excludeSellerAccount: excludeSellerAccount?.trim() || null,
    localScoring: profile,
  };
}

export function buildTradeSearchRequest(params: {
  item: ParsedItem;
  league: string;
  statusOption: TradeStatusOption;
  selections: Record<string, FilterSelection>;
  toggles: SmartToggleState;
}): TradeSearchRequest {
  const { item, league, statusOption, selections, toggles } = params;
  const sf = item.valuation?.smartFilters;

  const hasPseudoResId = Boolean(
    toggles.usePseudoRes && sf?.pseudoResistanceMin && sf?.pseudoResistanceStatId
  );
  const hasPseudoFlatDmgId = Boolean(
    toggles.usePseudoFlatAttackDmg &&
      sf?.pseudoFlatAttackDamageMin &&
      sf?.pseudoFlatAttackDamageStatId
  );
  const hasPseudoAttrId = Boolean(
    toggles.usePseudoAttr && sf?.pseudoAttributesMin && sf?.pseudoAttributesStatId
  );

  // Never double-filter individual elemental resistances, flat attack damage, or attributes when Pseudo is active!
  let filters: TradeStatFilterInput[] = item.modifiers
    .filter(
      (m) =>
        selections[m.id]?.enabled &&
        m.tradeStatId &&
        !(hasPseudoResId && isElementalResText(m.normalizedText)) &&
        !(hasPseudoFlatDmgId && isFlatAttackDamageText(m.normalizedText)) &&
        !(hasPseudoAttrId && isAttributeText(m.normalizedText))
    )
    .map((m) => {
      const parsedMin = Number(selections[m.id]?.min);
      return {
        statId: m.tradeStatId as string,
        min: Number.isFinite(parsedMin) && selections[m.id]?.min !== "" ? parsedMin : null,
        max: null,
      };
    });

  const extraStatGroups: TradeStatGroupInput[] = [];

  if (hasPseudoResId && sf?.pseudoResistanceStatId && sf?.pseudoResistanceMin) {
    filters.push({
      statId: sf.pseudoResistanceStatId,
      min: sf.pseudoResistanceMin,
      max: null,
    });
  }

  if (
    hasPseudoFlatDmgId &&
    sf?.pseudoFlatAttackDamageStatId &&
    sf?.pseudoFlatAttackDamageMin
  ) {
    filters.push({
      statId: sf.pseudoFlatAttackDamageStatId,
      min: sf.pseudoFlatAttackDamageMin,
      max: null,
    });
  }

  if (hasPseudoAttrId && sf?.pseudoAttributesStatId && sf?.pseudoAttributesMin) {
    filters.push({
      statId: sf.pseudoAttributesStatId,
      min: sf.pseudoAttributesMin,
      max: null,
    });
  }

  const fp = item.valuation?.craftPotential?.finishedProjection;
  let minTotalDps: number | null = null;
  let minPhysicalDps: number | null = null;
  if (toggles.useMinDps) {
    if (toggles.useFinishedPolishStats && fp?.finishedTotalDps) {
      minTotalDps = Math.floor(fp.finishedTotalDps * 0.9);
    } else if (toggles.use20qDps && sf?.projected20qDps) {
      minTotalDps = Math.floor(sf.projected20qDps * 0.9);
    } else if (sf?.minPhysicalDps) {
      minPhysicalDps = sf.minPhysicalDps;
    } else if (sf?.minTotalDps) {
      minTotalDps = sf.minTotalDps;
    } else if (item.weapon.totalDps !== null) {
      minTotalDps = Math.floor(item.weapon.totalDps * 0.9);
    }
  }

  let minArmour: number | null = null;
  let minEvasion: number | null = null;
  let minEnergyShield: number | null = null;
  if (toggles.useMinDefence) {
    if (toggles.useFinishedPolishStats && fp) {
      minArmour = fp.finishedAr ? Math.floor(fp.finishedAr * 0.88) : null;
      minEvasion = fp.finishedEv ? Math.floor(fp.finishedEv * 0.88) : null;
      minEnergyShield = fp.finishedEs ? Math.floor(fp.finishedEs * 0.88) : null;
    } else {
      minArmour = sf?.minArmour ?? null;
      minEvasion = sf?.minEvasion ?? null;
      minEnergyShield = sf?.minEnergyShield ?? null;
    }
  }

  const isUnique = item.rarity === "unique";
  const isUnidUnique = isUnique && item.flags.unidentified;
  const useCategory = !isUnique && toggles.useCategorySearch && Boolean(sf?.categoryFilter);

  return {
    league,
    itemName: isUnique && !isUnidUnique ? item.name : null,
    baseType: isUnidUnique ? item.baseType : isUnique || useCategory ? null : item.baseType,
    categoryFilter: useCategory ? sf?.categoryFilter ?? null : null,
    useExactUnique: isUnique && !isUnidUnique,
    rarityFilter: isUnidUnique
      ? "unique"
      : (toggles.rarityFilter ?? (useCategory ? "nonunique" : null)),
    minItemLevel: toggles.useMinIlvl ? (toggles.minIlvlValue ?? item.itemLevel) : null,
    minQuality: toggles.useMinQuality ? (sf?.minQuality ?? item.quality) : null,
    minRuneSockets: toggles.useMinSockets ? (sf?.minRuneSockets ?? item.socketsCount) : null,
    minSpirit: toggles.useMinSpirit ? (sf?.minSpirit ?? item.defences.spirit) : null,
    minTotalDps,
    minPhysicalDps,
    minElementalDps: null,
    minArmour,
    minEvasion,
    minEnergyShield,
    corrupted: toggles.corruptedFilter,
    identified: isUnidUnique ? false : null,
    statusOption,
    minPriceDivine: null,
    sortPriceDesc: false,
    filters,
    extraStatGroups,
    fetchLimit: 10,
    localScoring: buildLocalScoringProfile(item),
  };
}

export function canAutoBroadenRequest(req: TradeSearchRequest): boolean {
  return (
    req.filters.length >= 2 ||
    Boolean(
      req.minTotalDps ||
        req.minPhysicalDps ||
        req.minArmour ||
        req.minEvasion ||
        req.minEnergyShield ||
        req.minSpirit
    )
  );
}

/**
 * Produces a 1-click broadened query when a strict search returns 0-2 listings:
 * - Preserves breakpoint filters (+Skills, 30%/35% Movement Speed, Vaal Over-Rolls) untouched in mandatory AND.
 * - Relaxes non-breakpoint numeric thresholds (including Spirit) by ~10-15% and drops the lowest-priority flexible filter when >=2 remain.
 */
export function buildBroadenedTradeRequest(
  prev: TradeSearchRequest,
  breakpointStatIds: Set<string> = new Set(),
  priorityMap?: Map<string, number>
): TradeSearchRequest {
  const relaxNum = (v: number | null | undefined, factor = 0.88): number | null =>
    v !== null && v !== undefined && v > 3 ? Math.floor(v * factor) : (v ?? null);

  const lockedBreakpoints: TradeStatFilterInput[] = [];
  let flexibleFilters: TradeStatFilterInput[] = [];

  for (const f of prev.filters) {
    if (breakpointStatIds.has(f.statId)) {
      lockedBreakpoints.push(f);
    } else {
      flexibleFilters.push({
        ...f,
        min:
          f.min !== null && f.min > 3
            ? Math.floor(f.min * 0.88)
            : f.min !== null && f.min < 0
            ? Math.floor(f.min * 1.15)
            : f.min,
      });
    }
  }

  // Sort flexible filters by priority descending and drop the lowest-priority one
  // instead of using `count` groups (which trigger anonymous Trade2 complexity errors).
  if (flexibleFilters.length >= 2) {
    flexibleFilters.sort(
      (a, b) => (priorityMap?.get(b.statId) ?? 50) - (priorityMap?.get(a.statId) ?? 50)
    );
    flexibleFilters = flexibleFilters.slice(0, flexibleFilters.length - 1);
  }

  return {
    ...prev,
    minItemLevel: prev.minItemLevel && prev.minItemLevel > 78 ? prev.minItemLevel - 1 : null,
    minTotalDps: relaxNum(prev.minTotalDps, 0.88),
    minPhysicalDps: relaxNum(prev.minPhysicalDps, 0.88),
    minArmour: relaxNum(prev.minArmour, 0.85),
    minEvasion: relaxNum(prev.minEvasion, 0.85),
    minEnergyShield: relaxNum(prev.minEnergyShield, 0.85),
    minSpirit: relaxNum(prev.minSpirit, 0.9),
    filters: [...lockedBreakpoints, ...flexibleFilters],
    extraStatGroups: [],
  };
}

/**
 * Determines whether a 2nd-pass high-similarity permutation probe should run
 * when a 3-filter anonymous query returns 100+ cheap 3-mod listings for a Rare.
 */
export function shouldRunPermutationProbe(
  item: ParsedItem,
  _req: TradeSearchRequest,
  res: TradeSearchResponse
): boolean {
  if (item.rarity !== "rare") return false;
  if (res.rateLimit.status === "circuit_open") return false;
  if (res.total < 100) return false;
  if (!res.priceEstimate) return false;

  const avgSim = res.priceEstimate.avgSimilarityPct ?? 100;
  const highMatch = res.priceEstimate.highMatchCount ?? 0;
  return avgSim < 64 && highMatch < 3;
}

/**
 * Swaps 1–2 lower-priority non-breakpoint filters with omitted high-priority /
 * T1–T2 / fractured modifiers to surface true 4–6 mod comparable Rares.
 */
export function buildPermutationProbeRequest(
  item: ParsedItem,
  baseReq: TradeSearchRequest
): TradeSearchRequest | null {
  const sf = item.valuation?.smartFilters;
  const planMap = new Map((sf?.modifierPlans ?? []).map((p) => [p.modId, p]));
  const usedStatIds = new Set(baseReq.filters.map((f) => f.statId));

  const omittedCandidates = item.modifiers
    .filter((m) => {
      if (!m.tradeStatId || m.kind === "rune" || usedStatIds.has(m.tradeStatId)) {
        return false;
      }
      const plan = planMap.get(m.id);
      const excl = plan?.excludedReason;
      if (
        excl === "Low-demand stat" ||
        excl === "In DPS" ||
        excl === "In Total Def" ||
        excl === "In Total Spirit" ||
        excl === "In Pseudo Res" ||
        excl === "In Pseudo Flat Dmg" ||
        excl === "In Local Flat Dmg" ||
        excl === "In Pseudo Attr" ||
        excl === "In Local Attr" ||
        excl === "In Local Extra Dmg" ||
        excl === "In Local Spell Dmg" ||
        (excl && excl.startsWith("Low Tier"))
      ) {
        return false;
      }
      return (
        (plan?.priority ?? 0) >= 70 ||
        m.tier === 1 ||
        m.tier === 2 ||
        m.isFractured
      );
    })
    .sort((a, b) => {
      const pa = planMap.get(a.id)?.priority ?? 50;
      const pb = planMap.get(b.id)?.priority ?? 50;
      return pb - pa;
    });

  if (omittedCandidates.length === 0) return null;

  const bpIds = getBreakpointStatIds(item);
  const priorityMap = getFilterPriorityMap(item);

  const lockedBreakpoints = baseReq.filters.filter((f) => bpIds.has(f.statId));
  if (lockedBreakpoints.length >= 3) return null;

  const nonBpFilters = baseReq.filters
    .filter((f) => !bpIds.has(f.statId))
    .sort(
      (a, b) => (priorityMap.get(b.statId) ?? 50) - (priorityMap.get(a.statId) ?? 50)
    );

  const swapCount = Math.min(
    omittedCandidates.length,
    Math.max(1, 3 - lockedBreakpoints.length - 1)
  );

  const nextFilters: TradeStatFilterInput[] = [...lockedBreakpoints];
  const seenIds = new Set(nextFilters.map((f) => f.statId));

  for (const m of omittedCandidates.slice(0, swapCount)) {
    const statId = m.tradeStatId as string;
    if (seenIds.has(statId) || nextFilters.length >= 3) continue;
    const plan = planMap.get(m.id);
    const min =
      plan?.recommendedMin !== undefined && plan?.recommendedMin !== null
        ? plan.recommendedMin
        : m.primaryValue !== null
        ? Math.floor(m.primaryValue * 0.88)
        : null;
    nextFilters.push({ statId, min, max: null });
    seenIds.add(statId);
  }

  for (const f of nonBpFilters) {
    if (nextFilters.length >= 3) break;
    if (seenIds.has(f.statId)) continue;
    nextFilters.push(f);
    seenIds.add(f.statId);
  }

  const nextIdSet = new Set(nextFilters.map((f) => f.statId));
  const identical =
    nextIdSet.size === usedStatIds.size &&
    [...nextIdSet].every((id) => usedStatIds.has(id));
  if (identical) return null;

  return {
    ...baseReq,
    filters: nextFilters,
    fetchLimit: 20,
  };
}

/**
 * Chooses the 2nd-pass permutation probe response when it surfaces meaningfully
 * higher-similarity / higher-value comparable listings.
 */
export function pickBetterProbeResponse(
  pass1: TradeSearchResponse,
  pass2: TradeSearchResponse
): TradeSearchResponse {
  const e1 = pass1.priceEstimate;
  const e2 = pass2.priceEstimate;
  if (!e2) return pass1;
  if (!e1) {
    return {
      ...pass2,
      simplificationNote: "2-Pass High-Similarity Probe (matched 4–6 mod value)",
    };
  }

  const sim1 = e1.avgSimilarityPct ?? 0;
  const sim2 = e2.avgSimilarityPct ?? 0;
  const hm1 = e1.highMatchCount ?? 0;
  const hm2 = e2.highMatchCount ?? 0;

  if (
    e2.uniqueSellers >= 2 &&
    e2.quickSellExalted > e1.quickSellExalted * 1.15 &&
    (sim2 >= sim1 + 5 ||
      hm2 > hm1 ||
      (sim2 >= 60 && e2.quickSellExalted >= e1.quickSellExalted * 1.4))
  ) {
    return {
      ...pass2,
      simplificationNote: "2-Pass High-Similarity Probe (prevented 3-mod underpricing)",
    };
  }

  return pass1;
}

/**
 * Builds an Auto-Price request using projected Finished (+20% Quality + Runes)
 * DPS / Defence stats for 1-click Net Polish Profit ROI comparison.
 */
export function buildFinishedPolishAutoPriceRequest(params: {
  item: ParsedItem;
  league: string;
  statusOption: TradeStatusOption;
}): TradeSearchRequest | null {
  const fp = params.item.valuation?.craftPotential?.finishedProjection;
  if (!fp) return null;

  const baseReq = buildAutoPriceTradeRequest({ ...params });
  const hasFinishedDps = Boolean(fp.finishedTotalDps && fp.finishedTotalDps > 0);
  const physDominant =
    hasFinishedDps &&
    Boolean(
      fp.finishedPhysicalDps &&
        fp.finishedTotalDps &&
        fp.finishedPhysicalDps >= fp.finishedTotalDps * 0.78
    );
  const hasFinishedDef = Boolean(fp.finishedAr || fp.finishedEv || fp.finishedEs);

  // Strip local weapon/defence explicit filters now covered by finished equipment totals
  const strippedStatIds = new Set<string>();
  for (const m of params.item.modifiers) {
    if (!m.tradeStatId) continue;
    const n = m.normalizedText.toLowerCase();
    const isLocalDmg =
      hasFinishedDps &&
      ((n.includes("adds # to #") &&
        n.includes("damage") &&
        !n.includes("to attacks") &&
        !n.includes("to spells")) ||
        n.includes("increased physical damage"));
    const isLocalDef =
      hasFinishedDef &&
      (n.includes("to armour") ||
        n.includes("increased armour") ||
        n.includes("to evasion") ||
        n.includes("increased evasion") ||
        n.includes("to maximum energy shield") ||
        n.includes("increased energy shield"));
    if (isLocalDmg || isLocalDef) {
      strippedStatIds.add(m.tradeStatId);
    }
  }

  const nextLocalScoring: LocalScoringProfile | null = baseReq.localScoring
    ? {
        ...baseReq.localScoring,
        totalDps: fp.finishedTotalDps ?? baseReq.localScoring.totalDps,
        armour: fp.finishedAr ?? baseReq.localScoring.armour,
        evasion: fp.finishedEv ?? baseReq.localScoring.evasion,
        energyShield: fp.finishedEs ?? baseReq.localScoring.energyShield,
      }
    : null;

  return {
    ...baseReq,
    minTotalDps:
      !physDominant && fp.finishedTotalDps
        ? Math.floor(fp.finishedTotalDps * 0.9)
        : null,
    minPhysicalDps:
      physDominant && fp.finishedPhysicalDps
        ? Math.floor(fp.finishedPhysicalDps * 0.9)
        : null,
    minArmour: fp.finishedAr ? Math.floor(fp.finishedAr * 0.88) : null,
    minEvasion: fp.finishedEv ? Math.floor(fp.finishedEv * 0.88) : null,
    minEnergyShield: fp.finishedEs ? Math.floor(fp.finishedEs * 0.88) : null,
    filters: baseReq.filters.filter((f) => !strippedStatIds.has(f.statId)),
    localScoring: nextLocalScoring,
  };
}
