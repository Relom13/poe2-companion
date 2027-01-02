import { describe, expect, it } from "vitest";
import type { ParsedItem, TradeSearchRequest } from "../../../../core/types";
import { summarizeTradeSearchRequest } from "../searchParamsSummary";

function makeSampleItem(): ParsedItem {
  return {
    id: "clip_test",
    parsedAt: "2027-01-01T00:00:00Z",
    rawText: "",
    hasAdvancedModInfo: true,
    itemClass: "Gloves",
    rarity: "rare",
    name: "Gale Grip",
    baseType: "Intricate Gloves",
    itemLevel: 82,
    quality: 20,
    waystoneTier: null,
    socketsCount: 1,
    stackSize: null,
    prefixCount: 2,
    suffixCount: 2,
    maxPrefixes: 3,
    maxSuffixes: 3,
    openPrefixes: 1,
    openSuffixes: 1,
    weapon: {
      physicalDamage: null,
      fireDamage: null,
      coldDamage: null,
      lightningDamage: null,
      chaosDamage: null,
      criticalHitChance: null,
      attacksPerSecond: null,
      physicalDps: null,
      elementalDps: null,
      chaosDps: null,
      totalDps: null,
    },
    defences: {
      armour: null,
      evasion: 180,
      energyShield: 90,
      ward: null,
      spirit: null,
      blockChance: null,
    },
    requirements: {
      level: 65,
      str: null,
      dex: 50,
      int: 50,
    },
    flags: {
      corrupted: false,
      unidentified: false,
      mirrored: false,
      split: false,
      fractured: false,
      sanitised: false,
      sanctified: false,
    },
    modifiers: [
      {
        id: "m1",
        text: "+2 to Level of all Projectile Skills",
        normalizedText: "+# to Level of all Projectile Skills",
        values: [2],
        primaryValue: 2,
        rollMin: 2,
        rollMax: 2,
        rollPercentile: 100,
        isUnscalable: false,
        kind: "explicit",
        tier: 1,
        modName: "of Sharpshooting",
        tags: ["gem"],
        isFractured: false,
        isOverRolled: false,
        tradeStatId: "explicit.stat_proj_skills",
        tradeStatText: "+# to Level of all Projectile Skills",
      },
      {
        id: "m2",
        text: "+95 to maximum Life",
        normalizedText: "+# to maximum Life",
        values: [95],
        primaryValue: 95,
        rollMin: 80,
        rollMax: 99,
        rollPercentile: 79,
        isUnscalable: false,
        kind: "explicit",
        tier: 1,
        modName: "Prime",
        tags: ["life"],
        isFractured: false,
        isOverRolled: false,
        tradeStatId: "explicit.stat_life",
        tradeStatText: "+# to maximum Life",
      },
    ],
    valuation: {
      archetype: "rareArmour",
      archetypeLabel: "Rare Gloves",
      summaryHint: "Smart filters active",
      smartFilters: {
        categoryFilter: "armour.gloves",
        preferCategoryOverBase: true,
        rarityFilter: "nonunique",
        corruptedFilter: false,
        useExactUnique: false,
        minItemLevel: 82,
        minQuality: null,
        minRuneSockets: null,
        minSpirit: null,
        minTotalDps: null,
        minPhysicalDps: null,
        projected20qDps: null,
        minArmour: null,
        minEvasion: 155,
        minEnergyShield: 75,
        usePseudoResistances: true,
        pseudoResistanceMin: 72,
        pseudoResistanceStatId: "pseudo.pseudo_total_elemental_resistance",
        fallbackResWeights: [],
        totalElementalRes: 80,
        totalChaosRes: 0,
        usePseudoFlatAttackDamage: false,
        pseudoFlatAttackDamageMin: null,
        pseudoFlatAttackDamageStatId: null,
        totalFlatAttackDamage: 0,
        usePseudoAttributes: false,
        pseudoAttributesMin: null,
        pseudoAttributesStatId: null,
        totalAttributes: 0,
        totalDamageAsExtra: 0,
        totalCasterIncreasedDamage: 0,
        autoPrice: {
          enabled: true,
          targetScore: 0,
          minScore: 0,
          mandatoryFilters: [],
          weights: [],
        },
        modifierPlans: [
          {
            modId: "m1",
            enabled: true,
            priority: 100,
            recommendedMin: 2,
            isBreakpoint: true,
            reason: "Skill level breakpoint",
            excludedReason: null,
          },
          {
            modId: "m2",
            enabled: true,
            priority: 85,
            recommendedMin: 85,
            isBreakpoint: false,
            reason: "High life roll",
            excludedReason: null,
          },
        ],
      },
      basePotential: null,
      corruptionPotential: null,
      craftPotential: null,
    },
  };
}

function makeSampleRequest(): TradeSearchRequest {
  return {
    league: "Standard",
    itemName: null,
    baseType: null,
    categoryFilter: "armour.gloves",
    useExactUnique: false,
    rarityFilter: "nonunique",
    minItemLevel: 82,
    minQuality: null,
    minRuneSockets: 1,
    minSpirit: null,
    minTotalDps: null,
    minPhysicalDps: null,
    minElementalDps: null,
    minArmour: null,
    minEvasion: 155,
    minEnergyShield: 75,
    corrupted: false,
    identified: null,
    statusOption: "securable",
    filters: [
      { statId: "explicit.stat_proj_skills", min: 2, max: null },
      { statId: "pseudo.pseudo_total_elemental_resistance", min: 72, max: null },
      { statId: "explicit.stat_life", min: 85, max: null },
    ],
    extraStatGroups: [],
    fetchLimit: 20,
    localScoring: {
      targetMods: [
        {
          normalizedText: "+# to Level of all Projectile Skills",
          value: 2,
          weight: 2.5,
          isBreakpoint: true,
          label: "+2 to Level of all Projec…",
        },
      ],
      totalElementalRes: 80,
      totalChaosRes: 0,
      totalAttributes: 0,
      totalDps: null,
      armour: null,
      evasion: 180,
      energyShield: 90,
      spirit: null,
    },
  };
}

describe("summarizeTradeSearchRequest", () => {
  it("resolves slot, equipment, stat labels, breakpoints, and local scoring at level 0", () => {
    const summary = summarizeTradeSearchRequest({
      request: makeSampleRequest(),
      item: makeSampleItem(),
      complexityLevel: 0,
    });

    expect(summary.statusLabel).toBe("Instant Buyout");
    expect(summary.fetchLimit).toBe(20);
    expect(summary.sentStatCount).toBe(3);
    expect(summary.droppedStatCount).toBe(0);

    expect(summary.identityChips.map((c) => `${c.label}:${c.value ?? ""}`)).toEqual([
      "Slot:Gloves",
      "Rarity:Non-Unique",
      "Corrupted:No",
      "iLvl:≥ 82",
      "Sockets:≥ 1",
    ]);

    expect(summary.equipmentChips.map((c) => `${c.label}:${c.value}`)).toEqual([
      "Evasion:≥ 155",
      "ES:≥ 75",
    ]);

    expect(summary.statFilters[0]).toMatchObject({
      label: "+# to Level of all Projectile Skills",
      min: 2,
      isBreakpoint: true,
      sentToApi: true,
    });
    expect(summary.statFilters[1]).toMatchObject({
      label: "Pseudo Total Elemental Resistance",
      min: 72,
      unit: "%",
      isPseudo: true,
      sentToApi: true,
    });
    expect(summary.localScoring?.totals).toContain("Ele Res 80%");
  });

  it("marks pseudo stats and optional misc as dropped at higher complexity levels", () => {
    const summary = summarizeTradeSearchRequest({
      request: makeSampleRequest(),
      item: makeSampleItem(),
      complexityLevel: 2,
    });

    expect(summary.sentStatCount).toBe(1);
    expect(summary.droppedStatCount).toBe(2);

    const pseudoFilter = summary.statFilters.find((f) => f.isPseudo);
    expect(pseudoFilter?.sentToApi).toBe(false);
    expect(pseudoFilter?.dropReason).toContain("Pseudo stripped");

    const ilvlChip = summary.identityChips.find((c) => c.label === "iLvl");
    expect(ilvlChip?.dropped).toBe(true);
  });
});
