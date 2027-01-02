import type { CraftPotentialReport } from "./valuation";

export type ModSide = "prefix" | "suffix";

export interface CraftingModTier {
  tier: number;
  name: string;
  minIlvl: number;
  weight: number;
  rollRange: string;
}

export type ModAvailability =
  | "available"
  | "alreadyOnItem"
  | "blockedByIlvl"
  | "slotsFull";

export interface CraftingModGroupView {
  id: string;
  side: ModSide;
  label: string;
  statTemplate: string;
  tags: string[];
  tiers: CraftingModTier[];
  availableTiersCount: number;
  bestAvailableTier?: number | null;
  minIlvlRequired: number;
  essenceName?: string | null;
  greaterEssenceName?: string | null;
  availability: ModAvailability;
  blockedReason?: string | null;
  existingModId?: string | null;
  existingModText?: string | null;
  existingTier?: number | null;
  existingIsFractured: boolean;
  anyTierChancePct: number;
  topTierChancePct: number;
  desirabilityScore: number;
  isDesecrated: boolean;
}

export type RecommendationKind = "add" | "remove" | "keep";
export type RecommendationPriority = "high" | "medium" | "low";

export interface CraftingRecommendation {
  kind: RecommendationKind;
  priority: RecommendationPriority;
  side?: ModSide | null;
  modGroupId?: string | null;
  existingModId?: string | null;
  modLabel: string;
  reason: string;
  bestRouteSummary?: string | null;
  estimatedCostLabel?: string | null;
  estimatedChancePct?: number | null;
  isFractured: boolean;
}

export interface ExistingModAssessment {
  modId: string;
  text: string;
  side?: ModSide | null;
  tier?: number | null;
  matchedGroupId?: string | null;
  estimatedIlvlReq?: number | null;
  isFractured: boolean;
  isDesecrated: boolean;
  isLowestIlvlTarget: boolean;
  verdict: "keep" | "neutral" | "remove";
  verdictReason: string;
}

export type StarterUpgradeVerdict =
  | "augmentFirst"
  | "regalKeep"
  | "upgradedRegalKeep"
  | "greaterEssenceKeep"
  | "alchemyWipe"
  | "rareExaltContinue"
  | "rareCleanThenSlam"
  | "rareChaosOrFreshBase";

export interface StarterModScore {
  modId: string;
  text: string;
  side?: ModSide | null;
  tier?: number | null;
  qualityScore: number;
  role: "anchor" | "strong" | "usable" | "dead";
  note: string;
}

export interface StarterUpgradeOption {
  id: string;
  label: string;
  simActionId?: string | null;
  simEssenceName?: string | null;
  recommended: boolean;
  costExalted: number;
  costLabel: string;
  goodOutcomeChancePct: number;
  resultingState: string;
  pros: string;
  riskOrTradeoff: string;
}

export interface StarterUpgradeReport {
  itemStage: "magic_0mod" | "magic_1mod" | "magic_2mod" | "rare_2mod" | string;
  verdict: StarterUpgradeVerdict;
  badge: string;
  headline: string;
  rationale: string;
  retentionScore: number;
  alchemyMatchOrBeatPct?: number | null;
  slamGoodModPct: number;
  fourModCostComparison?: string | null;
  evaluatedMods: StarterModScore[];
  options: StarterUpgradeOption[];
}

export interface CraftingAnalysis {
  canCraft: boolean;
  craftBlockReason?: string | null;
  detectedArchetype: string;
  itemClassLabel: string;
  defenceProfile: string;
  effectiveIlvl: number;
  openPrefixes: number;
  openSuffixes: number;
  maxPrefixes: number;
  maxSuffixes: number;
  economySource: string;
  economyUpdatedAt?: string | null;
  divineToExalted: number;
  existingMods: ExistingModAssessment[];
  recommendations: CraftingRecommendation[];
  modPool: CraftingModGroupView[];
  craftPotential?: CraftPotentialReport | null;
  starterUpgrade?: StarterUpgradeReport | null;
  ilvlReport: IlvlBreakpointReport;
  polishReport: EndgamePolishReport;
  buildFocus: string;
}

export type BuildFocusOption =
  | "auto"
  | "life"
  | "es_ci"
  | "phys_attack"
  | "ele_attack"
  | "spellcaster"
  | "minions";

export interface CatalystSuggestion {
  name: string;
  scalesTag: string;
  matchedModsCount: number;
  matchedMods: string[];
  costFor20Exalted: number;
  costFor20Label: string;
  note: string;
}

export interface SocketableSuggestion {
  name: string;
  effect: string;
  unitCostExalted: number;
  unitCostLabel: string;
  bestFor: string;
}

export interface VaalOutcome {
  label: string;
  chancePct: number;
  sentiment: "positive" | "neutral" | "negative";
  detail: string;
}

export interface VaalRiskReport {
  readyToVaal: boolean;
  recommendation: string;
  preVaalChecklist: string[];
  vaalCostExalted: number;
  vaalCostLabel: string;
  omenCorruptionCostExalted: number;
  omenCorruptionCostLabel: string;
  standardOutcomes: VaalOutcome[];
  omenOutcomes: VaalOutcome[];
}

export interface EndgamePolishReport {
  catalysts: CatalystSuggestion[];
  socketables: SocketableSuggestion[];
  vaalRisk: VaalRiskReport;
}

export interface MissingIlvlBreakpoint {
  modGroupId: string;
  modLabel: string;
  side: ModSide;
  tierLabel: string;
  rollRange: string;
  requiredIlvl: number;
  missingLevels: number;
  desirabilityScore: number;
}

export interface IlvlBreakpointReport {
  currentIlvl: number;
  recommendedEndgameIlvl: number;
  verdict: "endgame_ready" | "partial_t1" | "low_ilvl_warning" | "unsupported_pool";
  headline: string;
  detail: string;
  unlockedT1Count: number;
  totalT1Count: number;
  missedT1Mods: MissingIlvlBreakpoint[];
}

export type PriceSource = "liveMarket" | "currencyRate" | "fallbackEstimate";

export interface CraftingMaterial {
  name: string;
  quantity: number;
  unitPriceExalted: number;
  totalPriceExalted: number;
  priceSource: PriceSource;
}

export interface CraftingStep {
  order: number;
  action: string;
  materials: CraftingMaterial[];
  note: string;
}

export type EaseRating = "deterministic" | "easy" | "moderate" | "hard" | "veryHard";
export type RiskLevel = "safe" | "low" | "medium" | "high";

export interface CraftingRoute {
  id: string;
  name: string;
  strategyTag: string;
  ease: EaseRating;
  riskLevel: RiskLevel;
  riskNote: string;
  successChancePct: number;
  expectedAttempts: number;
  costPerAttemptExalted: number;
  costPerAttemptLabel: string;
  expectedCostExalted: number;
  expectedCostLabel: string;
  repeatable: boolean;
  retryNote?: string | null;
  steps: CraftingStep[];
  pros: string[];
  cons: string[];
  badges: string[];
}

export type CraftRouteMode = "add" | "remove";

export interface CraftingRoutePlan {
  mode: CraftRouteMode;
  targetLabel: string;
  targetSide?: ModSide | null;
  targetGroupId?: string | null;
  minTierFilter?: number | null;
  availableTiersInFilter: number;
  marketSource: string;
  warnings: string[];
  routes: CraftingRoute[];
}

export interface CraftingEconomyStatus {
  league: string;
  itemsLoaded: number;
  updatedAt?: string | null;
}

export interface CraftSimAction {
  actionId: string;
  essenceName?: string | null;
}

export interface CraftSimStepOutcome {
  stepIndex: number;
  actionLabel: string;
  materials: CraftingMaterial[];
  stepCostExalted: number;
  stepCostLabel: string;
  addedMods: string[];
  removedMods: string[];
  summary: string;
  succeeded: boolean;
}

export interface CraftSimResponse {
  updatedItem: import("./item").ParsedItem;
  outcome: CraftSimStepOutcome;
  totalCostExalted: number;
  totalCostLabel: string;
}

export interface MonteCarloTarget {
  modGroupId: string;
  maxTier?: number | null;
}

export interface MonteCarloRequest {
  targets: MonteCarloTarget[];
  strategy: "standard" | "greater_orbs" | "perfect_orbs" | "omen_assisted" | "essence_starter";
  trials?: number | null;
}

export interface CostBucket {
  label: string;
  count: number;
  pct: number;
}

export interface MonteCarloResult {
  trialsRun: number;
  successes: number;
  successRatePct: number;
  strategyLabel: string;
  targetSummaries: string[];
  medianCostExalted: number;
  medianCostLabel: string;
  meanCostExalted: number;
  meanCostLabel: string;
  p25CostExalted: number;
  p25CostLabel: string;
  p90CostExalted: number;
  p90CostLabel: string;
  medianSteps: number;
  meanSteps: number;
  distribution: CostBucket[];
  warnings: string[];
}
