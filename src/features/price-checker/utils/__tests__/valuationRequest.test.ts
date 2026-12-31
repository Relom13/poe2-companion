import { describe, expect, it } from "vitest";
import type { ParsedItem, TradeSearchResponse } from "../../../../core/types";
import {
  buildAutoPriceTradeRequest,
  buildBroadenedTradeRequest,
  buildLocalScoringProfile,
  buildSelectionsForPreset,
  buildTradeSearchRequest,
  canAutoBroadenRequest,
  initSmartToggles,
  pickBetterProbeResponse,
  shouldRunPermutationProbe,
} from "../valuationRequest";

function makeRareGloves(): ParsedItem {
  return {
    id: "clip_1",
    rawText: "",
    isAdvancedCopy: true,
    itemClass: "Gloves",
    rarity: "rare",
    name: "Gale Grip",
    baseType: "Intricate Gloves",
    itemLevel: 82,
    quality: 20,
    socketsCount: 1,
    stackSize: 1,
    areaLevel: null,
    weapon: {
      physicalDamage: null,
      elementalDamage: null,
      attacksPerSecond: null,
      critChance: null,
      physicalDps: null,
      elementalDps: null,
      totalDps: null,
    },
    defences: {
      armour: null,
      evasion: 180,
      energyShield: 90,
      spirit: null,
      blockChance: null,
    },
    flags: {
      corrupted: false,
      unidentified: false,
      mirrored: false,
      split: false,
      fractured: false,
      sanctified: false,
    },
    modifiers: [
      {
        id: "m1",
        text: "+2 to Level of all Projectile Skills",
        normalizedText: "+# to Level of all Projectile Skills",
        values: [2],
        primaryValue: 2,
        kind: "explicit",
        tier: 1,
        affixName: "of Sharpshooting",
        tags: ["gem"],
        isFractured: false,
        isOverRolled: false,
        tradeStatId: "explicit.stat_proj_skills",
        tradeStatLabel: "+# to Level of all Projectile Skills",
      },
      {
        id: "m2",
        text: "+95 to maximum Life",
        normalizedText: "+# to maximum Life",
        values: [95],
        primaryValue: 95,
        kind: "explicit",
        tier: 1,
        affixName: "Prime",
        tags: ["life"],
        isFractured: false,
        isOverRolled: false,
        tradeStatId: "explicit.stat_life",
        tradeStatLabel: "+# to maximum Life",
      },
      {
        id: "m3",
        text: "+40% to Fire Resistance",
        normalizedText: "+#% to Fire Resistance",
        values: [40],
        primaryValue: 40,
        kind: "explicit",
        tier: 2,
        affixName: "of the Salamander",
        tags: ["elemental", "fire", "resistance"],
        isFractured: false,
        isOverRolled: false,
        tradeStatId: "explicit.stat_fire_res",
        tradeStatLabel: "+#% to Fire Resistance",
      },
      {
        id: "m4",
        text: "+38% to Cold Resistance",
        normalizedText: "+#% to Cold Resistance",
        values: [38],
        primaryValue: 38,
        kind: "explicit",
        tier: 2,
        affixName: "of the Yeti",
        tags: ["elemental", "cold", "resistance"],
        isFractured: false,
        isOverRolled: false,
        tradeStatId: "explicit.stat_cold_res",
        tradeStatLabel: "+#% to Cold Resistance",
      },
      {
        id: "m5",
        text: "+12% to Accuracy Rating",
        normalizedText: "+#% to Accuracy Rating",
        values: [12],
        primaryValue: 12,
        kind: "explicit",
        tier: 6,
        affixName: "of Precision",
        tags: ["attack"],
        isFractured: false,
        isOverRolled: false,
        tradeStatId: "explicit.stat_acc",
        tradeStatLabel: "+#% to Accuracy Rating",
      },
    ],
    valuation: {
      archetype: "rareArmor",
      archetypeLabel: "Rare Gloves",
      summaryHint: "High-tier skill gloves",
      smartFilters: {
        preferCategoryOverBase: true,
        categoryFilter: "armour.gloves",
        rarityFilter: null,
        corruptedFilter: false,
        minItemLevel: 80,
        minQuality: null,
        minRuneSockets: null,
        minTotalDps: null,
        minPhysicalDps: null,
        projected20qDps: null,
        minArmour: null,
        minEvasion: 150,
        minEnergyShield: 75,
        minSpirit: null,
        usePseudoResistances: true,
        pseudoResistanceStatId: "pseudo.pseudo_total_elemental_resistance",
        pseudoResistanceMin: 70,
        totalElementalRes: 78,
        totalChaosRes: 0,
        totalAttributes: 0,
        modifierPlans: [
          {
            modId: "m1",
            enabled: true,
            recommendedMin: 2,
            priority: 99,
            isBreakpoint: true,
            excludedReason: null,
          },
          {
            modId: "m2",
            enabled: true,
            recommendedMin: 85,
            priority: 85,
            isBreakpoint: false,
            excludedReason: null,
          },
          {
            modId: "m3",
            enabled: true,
            recommendedMin: 35,
            priority: 70,
            isBreakpoint: false,
            excludedReason: "In Pseudo Res",
          },
          {
            modId: "m4",
            enabled: true,
            recommendedMin: 35,
            priority: 70,
            isBreakpoint: false,
            excludedReason: "In Pseudo Res",
          },
          {
            modId: "m5",
            enabled: false,
            recommendedMin: 10,
            priority: 20,
            isBreakpoint: false,
            excludedReason: "Low-demand stat",
          },
        ],
      },
    },
  } as unknown as ParsedItem;
}

describe("initSmartToggles & buildSelectionsForPreset", () => {
  it("initializes smart toggles from valuation.smartFilters", () => {
    const item = makeRareGloves();
    const toggles = initSmartToggles(item);
    expect(toggles.useCategorySearch).toBe(true);
    expect(toggles.useMinIlvl).toBe(true);
    expect(toggles.minIlvlValue).toBe(80);
    expect(toggles.useMinDefence).toBe(true);
    expect(toggles.usePseudoRes).toBe(true);
    expect(toggles.corruptedFilter).toBe(false);
  });

  it("supports smart, strict, and base presets", () => {
    const item = makeRareGloves();
    const base = buildSelectionsForPreset(item, "base");
    expect(Object.values(base).every((s) => !s.enabled)).toBe(true);

    const smart = buildSelectionsForPreset(item, "smart");
    expect(smart.m1.enabled).toBe(true);
    expect(smart.m1.min).toBe("2");
    expect(smart.m5.enabled).toBe(false);

    const strict = buildSelectionsForPreset(item, "strict");
    expect(strict.m1.enabled).toBe(true);
    expect(strict.m5.enabled).toBe(false);
  });
});

describe("buildLocalScoringProfile", () => {
  it("excludes low-demand stats and assigns higher weight to breakpoints", () => {
    const item = makeRareGloves();
    const profile = buildLocalScoringProfile(item);
    expect(profile).not.toBeNull();
    expect(profile?.targetMods.some((m) => m.label.includes("Accuracy"))).toBe(false);
    const bp = profile?.targetMods.find((m) => m.isBreakpoint);
    expect(bp?.weight).toBe(2.5);
    expect(bp?.value).toBe(2);
    expect(profile?.totalElementalRes).toBe(78);
  });
});

describe("buildAutoPriceTradeRequest", () => {
  it("caps anonymous Trade2 filters to 3 and prioritizes breakpoints + pseudo res without double-counting", () => {
    const item = makeRareGloves();
    const req = buildAutoPriceTradeRequest({
      item,
      league: "Standard",
      statusOption: "securable",
    });

    expect(req.filters.length).toBeLessThanOrEqual(3);
    expect(req.filters.some((f) => f.statId === "explicit.stat_proj_skills")).toBe(true);
    expect(
      req.filters.some((f) => f.statId === "pseudo.pseudo_total_elemental_resistance")
    ).toBe(true);
    expect(req.filters.some((f) => f.statId === "explicit.stat_fire_res")).toBe(false);
    expect(req.filters.some((f) => f.statId === "explicit.stat_cold_res")).toBe(false);
    expect(req.fetchLimit).toBe(20);
    expect(req.localScoring).not.toBeNull();
  });
});

describe("canAutoBroadenRequest & buildBroadenedTradeRequest", () => {
  it("keeps breakpoint filters locked while relaxing flexible filters and dropping lowest priority", () => {
    const item = makeRareGloves();
    const req = buildAutoPriceTradeRequest({
      item,
      league: "Standard",
      statusOption: "securable",
    });
    expect(canAutoBroadenRequest(req)).toBe(true);

    const priorityMap = new Map<string, number>([
      ["explicit.stat_proj_skills", 100],
      ["pseudo.pseudo_total_elemental_resistance", 88],
      ["explicit.stat_life", 85],
    ]);
    const broadened = buildBroadenedTradeRequest(
      req,
      new Set(["explicit.stat_proj_skills"]),
      priorityMap
    );

    const bp = broadened.filters.find((f) => f.statId === "explicit.stat_proj_skills");
    expect(bp?.min).toBe(2);
    expect(broadened.filters.length).toBe(2);
    expect(broadened.minEvasion).toBe(Math.floor(150 * 0.85));
    expect(broadened.minItemLevel).toBe(79);
  });
});

describe("shouldRunPermutationProbe & pickBetterProbeResponse", () => {
  it("triggers permutation probe when 100+ cheap low-similarity listings return for a rare", () => {
    const item = makeRareGloves();
    const req = buildAutoPriceTradeRequest({
      item,
      league: "Standard",
      statusOption: "securable",
    });
    const res = {
      total: 140,
      rateLimit: { status: "ready" },
      priceEstimate: { avgSimilarityPct: 50, highMatchCount: 1, quickSellExalted: 10 },
    } as unknown as TradeSearchResponse;

    expect(shouldRunPermutationProbe(item, req, res)).toBe(true);
  });

  it("prefers pass 2 when it yields higher similarity and meaningfully higher price", () => {
    const pass1 = {
      priceEstimate: {
        uniqueSellers: 5,
        quickSellExalted: 20,
        avgSimilarityPct: 52,
        highMatchCount: 1,
      },
    } as unknown as TradeSearchResponse;
    const pass2 = {
      priceEstimate: {
        uniqueSellers: 4,
        quickSellExalted: 45,
        avgSimilarityPct: 68,
        highMatchCount: 3,
      },
    } as unknown as TradeSearchResponse;

    const picked = pickBetterProbeResponse(pass1, pass2);
    expect(picked.priceEstimate?.quickSellExalted).toBe(45);
    expect(picked.simplificationNote).toContain("2-Pass");
  });

  it("wires pseudo flat attack damage without double-filtering individual flat attack mods", () => {
    const item = makeRareGloves();
    item.modifiers.push(
      {
        id: "m_fire_atk",
        kind: "prefix",
        text: "Adds 13 to 24 Fire damage to Attacks",
        normalizedText: "Adds # to # Fire damage to Attacks",
        values: [13, 24],
        primaryValue: 18.5,
        tier: 4,
        isFractured: false,
        rollMin: null,
        rollMax: null,
        rollPercentile: null,
        isOverRolled: false,
        isUnscalable: false,
        modName: null,
        tags: [],
        tradeStatId: "explicit.stat_fire_atk",
        tradeStatText: "Adds # to # Fire damage to Attacks",
      },
      {
        id: "m_cold_atk",
        kind: "prefix",
        text: "Adds 10 to 18 Cold damage to Attacks",
        normalizedText: "Adds # to # Cold damage to Attacks",
        values: [10, 18],
        primaryValue: 14,
        tier: 5,
        isFractured: false,
        rollMin: null,
        rollMax: null,
        rollPercentile: null,
        isOverRolled: false,
        isUnscalable: false,
        modName: null,
        tags: [],
        tradeStatId: "explicit.stat_cold_atk",
        tradeStatText: "Adds # to # Cold damage to Attacks",
      }
    );
    item.valuation!.smartFilters.usePseudoFlatAttackDamage = true;
    item.valuation!.smartFilters.pseudoFlatAttackDamageStatId =
      "pseudo.pseudo_adds_damage_to_attacks";
    item.valuation!.smartFilters.pseudoFlatAttackDamageMin = 27;
    item.valuation!.smartFilters.totalFlatAttackDamage = 32.5;

    const toggles = initSmartToggles(item);
    expect(toggles.usePseudoFlatAttackDmg).toBe(true);

    const selections = buildSelectionsForPreset(item, "smart");
    selections["m_fire_atk"] = { enabled: true, min: "16" };
    selections["m_cold_atk"] = { enabled: true, min: "12" };

    const req = buildTradeSearchRequest({
      item,
      league: "Standard",
      statusOption: "securable",
      selections,
      toggles,
    });

    expect(
      req.filters.some((f) => f.statId === "pseudo.pseudo_adds_damage_to_attacks" && f.min === 27)
    ).toBe(true);
    expect(req.filters.some((f) => f.statId === "explicit.stat_fire_atk")).toBe(false);
    expect(req.filters.some((f) => f.statId === "explicit.stat_cold_atk")).toBe(false);
    expect(req.localScoring?.totalFlatAttackDamage).toBe(32.5);
  });

  it("wires pseudo attributes and passes extra/caster damage totals into localScoring", () => {
    const item = makeRareGloves();
    item.modifiers.push({
      id: "m_str",
      kind: "suffix",
      text: "+30 to Strength",
      normalizedText: "+# to Strength",
      values: [30],
      primaryValue: 30,
      tier: 1,
      isFractured: false,
      rollMin: null,
      rollMax: null,
      rollPercentile: null,
      isOverRolled: false,
      isUnscalable: false,
      modName: null,
      tags: [],
      tradeStatId: "explicit.stat_str",
      tradeStatText: "+# to Strength",
    });
    item.valuation!.smartFilters.usePseudoAttributes = true;
    item.valuation!.smartFilters.pseudoAttributesStatId = "pseudo.pseudo_total_attributes";
    item.valuation!.smartFilters.pseudoAttributesMin = 50;
    item.valuation!.smartFilters.totalAttributes = 60;
    item.valuation!.smartFilters.totalDamageAsExtra = 46;
    item.valuation!.smartFilters.totalCasterIncreasedDamage = 150;

    const toggles = initSmartToggles(item);
    expect(toggles.usePseudoAttr).toBe(true);

    const selections = buildSelectionsForPreset(item, "smart");
    selections["m_str"] = { enabled: true, min: "25" };

    const req = buildTradeSearchRequest({
      item,
      league: "Standard",
      statusOption: "securable",
      selections,
      toggles,
    });

    expect(
      req.filters.some((f) => f.statId === "pseudo.pseudo_total_attributes" && f.min === 50)
    ).toBe(true);
    expect(req.filters.some((f) => f.statId === "explicit.stat_str")).toBe(false);
    expect(req.localScoring?.totalDamageAsExtra).toBe(46);
    expect(req.localScoring?.totalCasterIncreasedDamage).toBe(150);
  });
});
