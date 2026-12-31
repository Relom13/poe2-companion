import type { RateLimitSnapshot } from "./config";
import type { CurrencyRates } from "./valuation";

export type SaleStatus = "pending" | "sold" | "dismissed";

export interface TradeSaleEntry {
  id: string;
  receivedAt: string;
  buyer: string;
  itemName: string;
  priceAmount: string;
  priceCurrency: string;
  exaltedValue: number | null;
  stashTab: string;
  left: number;
  top: number;
  league: string;
  status: SaleStatus;
}

export interface ActiveZoneRun {
  zone: string;
  enteredAt: string;
  isHideoutOrTown: boolean;
  deaths: number;
  levelUps: number;
}

export interface MapRunEntry {
  id: string;
  zone: string;
  enteredAt: string;
  endedAt: string;
  durationSecs: number;
  isHideoutOrTown: boolean;
  deaths: number;
  levelUps: number;
}

export interface SessionState {
  id: string;
  startedAt: string;
  league: string;
  currentRun: ActiveZoneRun | null;
  completedRuns: MapRunEntry[];
  totalDeaths: number;
  totalLevelUps: number;
  baselineStashExalted: number | null;
  baselineCapturedAt: string | null;
  latestStashExalted: number | null;
  latestStashCapturedAt: string | null;
  sales: TradeSaleEntry[];
}

export interface EconomyItemEntry {
  name: string;
  category: string;
  exaltedValue: number;
}

export interface EconomySnapshotView {
  league: string;
  updatedAt: string | null;
  divineToExalted: number;
  rates: CurrencyRates;
  items: EconomyItemEntry[];
}

export interface OAuthCharacterSummary {
  id: string;
  name: string;
  className: string;
  league: string;
  level: number;
  current: boolean;
}

export interface SessionStashScanResult {
  session: SessionState;
  totalExalted: number;
  matchedItemsCount: number;
  availableTabs: string[];
  trackedTab: string;
  cached: boolean;
  rateLimit: RateLimitSnapshot;
}
