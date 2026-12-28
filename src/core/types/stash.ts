import type { RateLimitSnapshot } from "./config";
import type { ParsedItem } from "./item";
import type { PriceEstimate } from "./valuation";

export type StashItemStatus =
  | "instantPriced"
  | "needsTradeCheck"
  | "highValueAlert"
  | "unpriced";

export interface StashValuedItem {
  listingId: string;
  stashName: string;
  x: number;
  y: number;
  w: number;
  h: number;
  icon: string | null;
  stackSize: number;
  listedPriceLabel: string | null;
  estimatedUnitExalted: number | null;
  estimatedTotalExalted: number | null;
  estimatedTotalLabel: string | null;
  status: StashItemStatus;
  potentialScore: number;
  badge: string | null;
  valuationNote: string;
  parsedItem: ParsedItem;
}

export interface StashValuationResponse {
  accountName: string;
  league: string;
  totalIndexedInAccount: number;
  scannedCount: number;
  availableTabs: string[];
  totalEstimatedExalted: number;
  totalEstimatedLabel: string;
  instantPricedCount: number;
  actionNeededCount: number;
  highValueAlertsCount: number;
  cached: boolean;
  economySnapshotLoaded: boolean;
  items: StashValuedItem[];
  rateLimit: RateLimitSnapshot;
}

export interface OverlayPickListItem {
  listingId: string;
  name: string;
  baseType: string;
  stashName: string;
  x: number;
  y: number;
  w: number;
  h: number;
  icon: string | null;
  valueExalted: number;
  valueLabel: string;
  badge: string | null;
  isAlert: boolean;
}

export interface OverlayPickListPayload {
  tabName: string;
  minSellExalted: number;
  gridSize: number;
  items: OverlayPickListItem[];
}

export interface SavedStashValuationState {
  result: StashValuationResponse;
  livePrices: Record<string, PriceEstimate>;
  manualPriceIds: Record<string, boolean>;
  scannedAt: string;
  priceTimestamps: Record<string, string>;
}
