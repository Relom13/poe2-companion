import type { RateLimitSnapshot } from "./config";
import type { PriceEstimate } from "./valuation";

export interface TradeLeague {
  id: string;
  text: string;
  realm: string | null;
}

export interface MetadataStatus {
  leaguesCount: number;
  statsCount: number;
  leagues: TradeLeague[];
  cachedAt: string | null;
}

export interface TradeStatFilterInput {
  statId: string;
  min: number | null;
  max: number | null;
}

export type TradeStatusOption = "securable" | "online" | "any";

export interface ListingProperty {
  label: string;
  value: string;
}

export interface ListingMod {
  text: string;
  tier: string | null;
  name: string | null;
  range: string | null;
}

export interface SocketedRune {
  socketIndex: number;
  name: string;
  icon: string | null;
}

export interface TradeStatWeightedFilter {
  statId: string;
  weight: number | null;
  min: number | null;
  max: number | null;
}

export interface TradeStatGroupInput {
  groupType: "and" | "count" | "weight";
  min: number | null;
  filters: TradeStatWeightedFilter[];
}

export interface LocalScoringMod {
  normalizedText: string;
  value: number;
  weight: number;
  isBreakpoint: boolean;
  label: string;
}

export interface LocalScoringProfile {
  targetMods: LocalScoringMod[];
  totalElementalRes: number;
  totalChaosRes: number;
  totalAttributes: number;
  totalFlatAttackDamage?: number;
  totalDamageAsExtra?: number;
  totalCasterIncreasedDamage?: number;
  totalDps: number | null;
  armour: number | null;
  evasion: number | null;
  energyShield: number | null;
  spirit: number | null;
}

export interface TradeSearchRequest {
  league: string;
  itemName: string | null;
  baseType: string | null;
  categoryFilter?: string | null;
  useExactUnique: boolean;
  rarityFilter?: string | null;
  minItemLevel: number | null;
  minQuality?: number | null;
  minRuneSockets?: number | null;
  minSpirit?: number | null;
  minTotalDps: number | null;
  minPhysicalDps?: number | null;
  minElementalDps?: number | null;
  minArmour: number | null;
  minEvasion: number | null;
  minEnergyShield: number | null;
  corrupted: boolean | null;
  identified?: boolean | null;
  excludeSellerAccount?: string | null;
  statusOption: TradeStatusOption;
  minPriceDivine?: number | null;
  sortPriceDesc?: boolean;
  filters: TradeStatFilterInput[];
  extraStatGroups?: TradeStatGroupInput[];
  fetchLimit?: number;
  localScoring?: LocalScoringProfile | null;
}

export interface TradeListing {
  id: string;
  icon: string | null;
  priceAmount: number;
  priceCurrency: string;
  sellerAccount: string;
  indexedAt: string;
  itemName: string;
  baseType: string;
  itemLevel: number | null;
  quality: number | null;
  socketsCount: number;
  socketedRunes: SocketedRune[];
  corrupted: boolean;
  isInstantBuyout: boolean;
  totalDps: number | null;
  physicalDps: number | null;
  elementalDps: number | null;
  armour: number | null;
  evasion: number | null;
  energyShield: number | null;
  spirit: number | null;
  properties: ListingProperty[];
  implicitMods: ListingMod[];
  enchantMods: ListingMod[];
  runeMods: ListingMod[];
  fracturedMods: ListingMod[];
  explicitMods: ListingMod[];
  craftedMods: ListingMod[];
  desecratedMods: ListingMod[];
  exaltedEquiv: number | null;
  outlierTag:
    | "suspected_price_fix"
    | "stale_listing"
    | "fresh_snipe"
    | "duplicate_seller"
    | "low_similarity"
    | string
    | null;
  similarityScore?: number | null;
  matchedTraits?: string[];
}

export interface TradeSearchResponse {
  queryId: string;
  tradeUrl: string;
  statusOption: TradeStatusOption;
  total: number;
  cached: boolean;
  listings: TradeListing[];
  priceEstimate: PriceEstimate | null;
  rateLimit: RateLimitSnapshot;
  queryComplexityLevel?: number;
  simplificationNote?: string | null;
}

export interface FilterSelection {
  enabled: boolean;
  min: string;
}
