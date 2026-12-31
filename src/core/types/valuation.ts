import type { ParsedItem } from "./item";

export type ItemArchetype =
  | "normalChanceBase"
  | "normalCraftingBase"
  | "magicCraftingBase"
  | "rareWeapon"
  | "rareCasterWeapon"
  | "rareArmour"
  | "rareAccessory"
  | "rareJewel"
  | "uniqueClean"
  | "uniqueCorrupted"
  | "uniqueVariant"
  | "endgameWaystone"
  | "endgameTablet"
  | "other";

export type BaseAlertTier =
  | "chaseChanceBase"
  | "exceptionalBase"
  | "endgameCraftingBase"
  | "corruptedBaseWarning"
  | "standardBase";

export interface BasePotentialReport {
  tier: BaseAlertTier;
  badge: string;
  score: number;
  chanceTargetUnique: string | null;
  ilvlBreakpoint: number | null;
  isExceptionalQuality: boolean;
  isExceptionalSockets: boolean;
  highlights: string[];
  craftingTips: string[];
}

export interface OverRollTarget {
  modText: string;
  currentValue: number;
  normalMax: number | null;
  vaalOverRollMax: number;
  alreadyOverRolled: boolean;
}

export interface CorruptionPotentialReport {
  isCorrupted: boolean;
  hasHighUpside: boolean;
  badge: string;
  alreadyHitJackpots: string[];
  extraSocketTarget: string | null;
  overRollTargets: OverRollTarget[];
  slotEnchants: string[];
  guidanceNote: string;
}

export interface CorruptedTraitSummary {
  traitLabel: string;
  category: string;
  matchCount: number;
  sampleSize: number;
  minPriceLabel: string;
  maxPriceLabel: string;
}

export interface CorruptedJackpotInspection {
  itemName: string;
  totalCorruptedHighTier: number;
  sampledCount: number;
  tradeUrl: string;
  priceRangeLabel: string | null;
  topTraits: CorruptedTraitSummary[];
  cached: boolean;
}

export interface ModifierFilterPlan {
  modId: string;
  enabled: boolean;
  recommendedMin: number | null;
  isBreakpoint: boolean;
  priority?: number;
  reason: string | null;
  excludedReason: string | null;
}

export interface WeightedResistanceStat {
  statId: string;
  weight: number;
}

export interface AutoPriceWeightEntry {
  statId: string;
  weight: number;
  label: string;
}

export interface AutoPriceMandatoryFilter {
  statId: string;
  min: number;
}

export interface AutoPricePlan {
  enabled: boolean;
  targetScore: number;
  minScore: number;
  mandatoryFilters: AutoPriceMandatoryFilter[];
  weights: AutoPriceWeightEntry[];
}

export interface SmartFilterPlan {
  categoryFilter: string | null;
  preferCategoryOverBase: boolean;
  rarityFilter: string | null;
  corruptedFilter: boolean | null;
  useExactUnique: boolean;
  minItemLevel: number | null;
  minQuality: number | null;
  minRuneSockets: number | null;
  minTotalDps: number | null;
  minPhysicalDps: number | null;
  projected20qDps: number | null;
  minArmour: number | null;
  minEvasion: number | null;
  minEnergyShield: number | null;
  minSpirit: number | null;
  usePseudoResistances: boolean;
  pseudoResistanceStatId: string | null;
  pseudoResistanceMin: number | null;
  usePseudoFlatAttackDamage?: boolean;
  pseudoFlatAttackDamageStatId?: string | null;
  pseudoFlatAttackDamageMin?: number | null;
  usePseudoAttributes?: boolean;
  pseudoAttributesStatId?: string | null;
  pseudoAttributesMin?: number | null;
  totalElementalRes: number;
  totalChaosRes: number;
  totalAttributes: number;
  totalFlatAttackDamage?: number;
  totalDamageAsExtra?: number;
  totalCasterIncreasedDamage?: number;
  fallbackResWeights: WeightedResistanceStat[];
  modifierPlans: ModifierFilterPlan[];
  autoPrice: AutoPricePlan;
}

export type CraftSignalKind =
  | "finishBeforeSelling"
  | "fracturedCoreBase"
  | "openSlotSynergy"
  | "sinistralOmenTarget"
  | "dextralOmenTarget"
  | "greaterEssenceMagic";

export interface FinishedStatProjection {
  currentTotalDps: number | null;
  finishedTotalDps: number | null;
  finishedPhysicalDps: number | null;
  currentAr: number | null;
  finishedAr: number | null;
  currentEv: number | null;
  finishedEv: number | null;
  currentEs: number | null;
  finishedEs: number | null;
  gainPct: number;
  targetSockets: number;
  estimatedPolishCostNote: string;
}

export type CraftActionTier =
  | "doItYourselfCheap"
  | "sellAsCraftingBase"
  | "highBudgetOmenCraft";

export interface CraftSignal {
  kind: CraftSignalKind;
  badge: string;
  headline: string;
  detail: string;
  presetAction: "finished_stats" | "fractured_only" | "prefixes_only" | "suffixes_only" | string | null;
  actionTier?: CraftActionTier;
  costNote?: string;
  estimatedCostExalted?: number | null;
  estimatedCostLabel?: string | null;
}

export interface PolishRoiComparison {
  baseQuickSellExalted: number;
  baseQuickSellLabel: string;
  finishedQuickSellExalted: number;
  finishedQuickSellLabel: string;
  polishCostExalted: number;
  polishCostLabel: string;
  netProfitExalted: number;
  netProfitLabel: string;
  worthPolishing: boolean;
}

export interface CraftPotentialReport {
  hasHiddenPotential: boolean;
  score: number;
  primaryBadge: string;
  signals: CraftSignal[];
  finishedProjection: FinishedStatProjection | null;
}

export type OfflineTriageVerdict =
  | "vendorOrSkip"
  | "cheapCraftFirst"
  | "sellAsCraftBase"
  | "priceCheckRecommended";

export interface ItemValuationPlan {
  archetype: ItemArchetype;
  archetypeLabel: string;
  summaryHint: string;
  smartFilters: SmartFilterPlan;
  basePotential: BasePotentialReport | null;
  corruptionPotential: CorruptionPotentialReport | null;
  craftPotential: CraftPotentialReport | null;
  offlineScore?: number;
  offlineReasons?: string[];
  triageVerdict?: OfflineTriageVerdict;
  triageLabel?: string;
  triageDetail?: string;
}

export interface CurrencyRates {
  divineToExalted: number;
  chaosToExalted: number;
  regalToExalted: number;
  alchemyToExalted: number;
  vaalToExalted: number;
  chanceToExalted: number;
  augToExalted: number;
  transmuteToExalted: number;
  mirrorToExalted?: number;
  annulToExalted?: number;
  artificerToExalted?: number;
  gcpToExalted?: number;
  updatedAt: string | null;
  source: string;
}

export interface EconomyPriceHint {
  unitExalted: number;
  unitLabel: string;
  source: string;
  updatedAt: string | null;
}

export type ValuationConfidence = "high" | "medium" | "low";

export interface PriceEstimate {
  quickSellExalted: number;
  recommendedExalted: number;
  patientSellExalted: number;
  p25Exalted: number;
  medianExalted: number;
  p75Exalted: number;
  quickSellLabel: string;
  recommendedLabel: string;
  patientSellLabel: string;
  fairRangeLabel: string;
  confidence: ValuationConfidence;
  confidenceReason: string;
  sampleSize: number;
  uniqueSellers: number;
  outliersFiltered: number;
  divineRateUsed: number;
  highMatchCount?: number;
  avgSimilarityPct?: number | null;
  priceFixSuspectsCount?: number;
  duplicateSellerSkippedCount?: number;
  freshSnipesCount?: number;
}

export interface ManualItemValuationPayload {
  item: ParsedItem;
  priceEstimate: PriceEstimate;
  source?: "auto" | "custom";
}
