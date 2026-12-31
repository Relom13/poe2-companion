export type DisplayMode = "desktop" | "overlay" | "dual";

export interface WindowBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface AppConfig {
  league: string;
  overlayShortcut: string;
  displayMode: DisplayMode;
  clipboardEnabled: boolean;
  autoShowOverlayOnCopy: boolean;
  contactInfo: string;
  accountName: string;
  minStashValueExalted: number;
  stashStaleWarningHours: number;
  clientLogPath: string;
  clientLogEnabled: boolean;
  minimizeToTray?: boolean;
  overlayPinned?: boolean;
  overlayBounds?: WindowBounds | null;
  autoShowOverlayOnWhisper?: boolean;
  waystoneHazardProfile?: string[];
  oauthClientId?: string;
  sessionTrackedTab?: string;
  sessionPriceFilterAmount?: number | null;
  sessionPriceFilterCurrency?: string;
  sessionAutoSyncOnHideout?: boolean;
  sessionCoreCurrencyOnly?: boolean;
}

export interface RateRule {
  scope: string;
  maxHits: number;
  periodSecs: number;
  penaltySecs: number;
  currentHits: number;
  activePenaltySecs: number;
}

export interface RateLimitSnapshot {
  policy: string;
  status: "ready" | "throttled" | "circuit_open";
  waitSeconds: number;
  consecutiveErrors: number;
  rules: RateRule[];
  lastUpdated: string | null;
}
