import type { ParsedItem, PriceEstimate, StashValuedItem } from "../../../core/types";

export function formatExaltedEquivalent(exalted: number, divineToExalted: number): string {
  if (divineToExalted > 0 && exalted >= divineToExalted) {
    const divs = exalted / divineToExalted;
    return divs >= 10 ? `${divs.toFixed(0)} Divine` : `${divs.toFixed(1)} Divine`;
  }
  if (exalted >= 10) {
    return `${exalted.toFixed(0)} Exalted`;
  }
  if (exalted >= 1) {
    return `${exalted.toFixed(1)} Exalted`;
  }
  return `${exalted.toFixed(2)} Exalted`;
}

/**
 * Scales a per-unit Trade2 `PriceEstimate` by `stackSize` so stacked stash entries
 * reflect total stack value in Exalted / Divine equivalents.
 */
export function scalePriceEstimateForStack(
  estimate: PriceEstimate,
  stackSize: number
): PriceEstimate {
  const mult = Math.max(1, Math.floor(stackSize || 1));
  if (mult === 1) return estimate;

  const round2 = (n: number) => Math.round(n * 100) / 100;
  const divRate = estimate.divineRateUsed > 0 ? estimate.divineRateUsed : 100;

  const quickSellExalted = round2(estimate.quickSellExalted * mult);
  const recommendedExalted = round2(estimate.recommendedExalted * mult);
  const patientSellExalted = round2(estimate.patientSellExalted * mult);
  const p25Exalted = round2(estimate.p25Exalted * mult);
  const medianExalted = round2(estimate.medianExalted * mult);
  const p75Exalted = round2(estimate.p75Exalted * mult);

  const quickSellLabel = formatExaltedEquivalent(quickSellExalted, divRate);
  const recommendedLabel = formatExaltedEquivalent(recommendedExalted, divRate);
  const patientSellLabel = formatExaltedEquivalent(patientSellExalted, divRate);

  return {
    ...estimate,
    quickSellExalted,
    recommendedExalted,
    patientSellExalted,
    p25Exalted,
    medianExalted,
    p75Exalted,
    quickSellLabel,
    recommendedLabel,
    patientSellLabel,
    fairRangeLabel: `${quickSellLabel} – ${patientSellLabel}`,
  };
}

function buildModifierSignature(item: ParsedItem): string {
  return item.modifiers
    .map((m) => {
      const norm = m.normalizedText.trim().toLowerCase();
      const vals = m.values.map((v) => Number(v.toFixed(2))).join(",");
      return `${norm}|${vals}`;
    })
    .sort()
    .join(";;");
}

/**
 * Matches a manually priced `ParsedItem` (either opened from Stash Valuator via `Price Check`
 * or copied in-game with `Ctrl+C` / `Ctrl+Alt+C`) to its corresponding entry/entries in the
 * scanned public stash.
 */
export function matchStashItemsForManualPrice(
  stashItems: StashValuedItem[],
  pricedItem: ParsedItem
): StashValuedItem[] {
  if (stashItems.length === 0) return [];

  // 1. Direct ID match when opened from Stash Valuator ("stash_<listingId>")
  if (pricedItem.id.startsWith("stash_")) {
    const targetListingId = pricedItem.id.slice("stash_".length);
    const exact = stashItems.find((it) => it.listingId === targetListingId);
    if (exact) return [exact];
  }

  const targetName = pricedItem.name.trim().toLowerCase();
  const targetBase = pricedItem.baseType.trim().toLowerCase();

  const baseCandidates = stashItems.filter((it) => {
    const p = it.parsedItem;
    if (p.rarity !== pricedItem.rarity) return false;
    if (p.name.trim().toLowerCase() !== targetName) return false;
    if (p.baseType.trim().toLowerCase() !== targetBase) return false;
    if (p.flags.corrupted !== pricedItem.flags.corrupted) return false;
    if (
      p.itemLevel !== null &&
      pricedItem.itemLevel !== null &&
      p.itemLevel !== pricedItem.itemLevel
    ) {
      return false;
    }
    return true;
  });

  if (baseCandidates.length === 0) return [];

  // 2. Exact modifier signature match (handles both Ctrl+C and Ctrl+Alt+C copies)
  const targetSig = buildModifierSignature(pricedItem);
  const sigMatches = baseCandidates.filter(
    (it) => buildModifierSignature(it.parsedItem) === targetSig
  );
  if (sigMatches.length > 0) {
    // For equipment/rares, update all identical copies (usually 1); for currency/bases, update all matching stacks
    return sigMatches;
  }

  // 3. Fallback for Rare items: Rare two-word generated name + baseType + iLvl + corrupted + mod count
  // is practically unique inside a player's stash even if a rune/local mod formatted slightly differently.
  if (pricedItem.rarity === "rare" && baseCandidates.length === 1) {
    return baseCandidates;
  }
  const sameModCount = baseCandidates.filter(
    (it) => it.parsedItem.modifiers.length === pricedItem.modifiers.length
  );
  if (pricedItem.rarity === "rare" && sameModCount.length === 1) {
    return sameModCount;
  }

  return [];
}

export function isRateLimitErrorMessage(msg: string): boolean {
  const lower = msg.toLowerCase();
  return (
    lower.includes("rate limit") ||
    lower.includes("http 429") ||
    lower.includes("status 429") ||
    lower.includes("too many requests") ||
    /wait\s+\d+\s*s/i.test(msg)
  );
}
