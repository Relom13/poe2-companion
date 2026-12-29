import { describe, expect, it } from "vitest";
import type { ParsedItem, PriceEstimate, StashValuedItem } from "../../../../core/types";
import {
  formatExaltedEquivalent,
  isRateLimitErrorMessage,
  matchStashItemsForManualPrice,
  scalePriceEstimateForStack,
} from "../stashSync";

function makeParsedItem(overrides: Partial<ParsedItem> = {}): ParsedItem {
  return {
    id: "item_1",
    parsedAt: "2026-12-29T00:00:00Z",
    rawText: "",
    itemClass: "Rings",
    rarity: "rare",
    name: "Storm Coil",
    baseType: "Ruby Ring",
    itemLevel: 80,
    quality: null,
    waystoneTier: null,
    stackSize: null,
    socketsCount: 0,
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
      evasion: null,
      energyShield: null,
      ward: null,
      blockChance: null,
      spirit: null,
    },
    requirements: {
      level: null,
      str: null,
      dex: null,
      int: null,
    },
    flags: {
      corrupted: false,
      unidentified: false,
      mirrored: false,
      fractured: false,
      sanitised: false,
      sanctified: false,
      split: false,
    },
    modifiers: [
      {
        id: "m1",
        kind: "explicit",
        text: "+70 to maximum Life",
        normalizedText: "+# to maximum Life",
        values: [70],
        primaryValue: 70,
        rollMin: 60,
        rollMax: 79,
        rollPercentile: 53,
        isOverRolled: false,
        isUnscalable: false,
        tier: 2,
        modName: "Virile",
        tags: ["life"],
        isFractured: false,
        tradeStatId: "explicit.stat_life",
        tradeStatText: "+# to maximum Life",
      },
    ],
    prefixCount: 1,
    suffixCount: 0,
    maxPrefixes: 3,
    maxSuffixes: 3,
    openPrefixes: 2,
    openSuffixes: 3,
    hasAdvancedModInfo: true,
    valuation: null,
    ...overrides,
  };
}

function makeEstimate(overrides: Partial<PriceEstimate> = {}): PriceEstimate {
  return {
    quickSellExalted: 10,
    recommendedExalted: 12,
    patientSellExalted: 15,
    p25Exalted: 12,
    medianExalted: 14,
    p75Exalted: 18,
    quickSellLabel: "10 Exalted",
    recommendedLabel: "12 Exalted",
    patientSellLabel: "15 Exalted",
    fairRangeLabel: "10 Exalted – 15 Exalted",
    divineRateUsed: 100,
    uniqueSellers: 5,
    sampleSize: 8,
    confidence: "high",
    ...overrides,
  } as PriceEstimate;
}

function makeStashItem(
  listingId: string,
  parsedOverrides: Partial<ParsedItem> = {}
): StashValuedItem {
  return {
    listingId,
    stashName: "Dump",
    x: 0,
    y: 0,
    w: 1,
    h: 1,
    icon: null,
    status: "needsTradeCheck",
    badge: null,
    estimatedTotalExalted: null,
    estimatedTotalLabel: null,
    parsedItem: makeParsedItem({ id: `stash_${listingId}`, ...parsedOverrides }),
  } as StashValuedItem;
}

describe("formatExaltedEquivalent", () => {
  it("formats sub-1, single-digit, and double-digit Exalted values", () => {
    expect(formatExaltedEquivalent(0.456, 100)).toBe("0.46 Exalted");
    expect(formatExaltedEquivalent(3.24, 100)).toBe("3.2 Exalted");
    expect(formatExaltedEquivalent(45.8, 100)).toBe("46 Exalted");
  });

  it("converts to Divine equivalents when threshold is reached", () => {
    expect(formatExaltedEquivalent(150, 100)).toBe("1.5 Divine");
    expect(formatExaltedEquivalent(1250, 100)).toBe("13 Divine");
  });

  it("stays in Exalted when divine rate is 0 or negative", () => {
    expect(formatExaltedEquivalent(250, 0)).toBe("250 Exalted");
  });
});

describe("scalePriceEstimateForStack", () => {
  it("returns original reference when stack size is 1 or invalid", () => {
    const est = makeEstimate();
    expect(scalePriceEstimateForStack(est, 1)).toBe(est);
    expect(scalePriceEstimateForStack(est, 0)).toBe(est);
  });

  it("scales all numeric fields and formats labels including Divine conversion", () => {
    const est = makeEstimate({
      quickSellExalted: 10,
      recommendedExalted: 12,
      patientSellExalted: 15,
      p25Exalted: 12,
      medianExalted: 14,
      p75Exalted: 18,
      divineRateUsed: 100,
    });

    const scaled = scalePriceEstimateForStack(est, 10);
    expect(scaled.quickSellExalted).toBe(100);
    expect(scaled.recommendedExalted).toBe(120);
    expect(scaled.patientSellExalted).toBe(150);
    expect(scaled.p25Exalted).toBe(120);
    expect(scaled.medianExalted).toBe(140);
    expect(scaled.p75Exalted).toBe(180);
    expect(scaled.quickSellLabel).toBe("1.0 Divine");
    expect(scaled.patientSellLabel).toBe("1.5 Divine");
    expect(scaled.fairRangeLabel).toBe("1.0 Divine – 1.5 Divine");
  });
});

describe("matchStashItemsForManualPrice", () => {
  it("matches directly by stash_ listing ID prefix", () => {
    const stash = [makeStashItem("abc"), makeStashItem("def")];
    const priced = makeParsedItem({ id: "stash_def", name: "Completely Different" });
    expect(matchStashItemsForManualPrice(stash, priced)).toEqual([stash[1]]);
  });

  it("matches by exact modifier signature regardless of ID", () => {
    const stash = [
      makeStashItem("a1"),
      makeStashItem("a2", {
        modifiers: [
          {
            ...makeParsedItem().modifiers[0],
            values: [85],
            primaryValue: 85,
          },
        ],
      }),
    ];
    const priced = makeParsedItem({ id: "clip_99" });
    expect(matchStashItemsForManualPrice(stash, priced)).toEqual([stash[0]]);
  });

  it("uses rare single-candidate fallback when formatting differs slightly", () => {
    const stash = [makeStashItem("r1")];
    const priced = makeParsedItem({ id: "clip_100", modifiers: [] });
    expect(matchStashItemsForManualPrice(stash, priced)).toEqual([stash[0]]);
  });

  it("returns empty array for corrupted or itemLevel mismatch", () => {
    const stash = [makeStashItem("r1", { itemLevel: 80 })];
    const wrongIlvl = makeParsedItem({ id: "clip_101", itemLevel: 82 });
    const wrongCorrupt = makeParsedItem({
      id: "clip_102",
      flags: { ...makeParsedItem().flags, corrupted: true },
    });
    expect(matchStashItemsForManualPrice(stash, wrongIlvl)).toEqual([]);
    expect(matchStashItemsForManualPrice(stash, wrongCorrupt)).toEqual([]);
  });
});

describe("isRateLimitErrorMessage", () => {
  it("detects standard rate limit and 429 messages", () => {
    expect(isRateLimitErrorMessage("Rate limit exceeded")).toBe(true);
    expect(isRateLimitErrorMessage("HTTP 429 Too Many Requests")).toBe(true);
    expect(isRateLimitErrorMessage("Please wait 12s before retrying")).toBe(true);
  });

  it("returns false for unrelated errors", () => {
    expect(isRateLimitErrorMessage("Network timeout")).toBe(false);
    expect(isRateLimitErrorMessage("Invalid query payload")).toBe(false);
  });
});
