import { invoke } from "@tauri-apps/api/core";
import { emit, listen, UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type {
  AppConfig,
  BuildLibraryState,
  CampaignMilestone,
  CorruptedJackpotInspection,
  CraftingAnalysis,
  CraftingEconomyStatus,
  CraftingRoutePlan,
  CraftRouteMode,
  CraftSimAction,
  CraftSimResponse,
  CurrencyRates,
  DisplayMode,
  EconomyPriceHint,
  EconomySnapshotView,
  ManualItemValuationPayload,
  MetadataStatus,
  MonteCarloRequest,
  MonteCarloResult,
  OAuthCharacterSummary,
  OverlayPickListPayload,
  ParsedItem,
  RateLimitSnapshot,
  SaleStatus,
  SavedStashValuationState,
  SessionStashScanResult,
  SessionState,
  StashValuationResponse,
  TradeSearchRequest,
  TradeSearchResponse,
  TradeWhisperEvent,
  ZoneTrackerState,
} from "../types";
import type { BuildUpgradeReport } from "../../features/build-guide/components/BuildCompareCard";
import type { WaystoneSafetyReport } from "../../features/price-checker/components/WaystoneSafetyCard";

export interface ModPoolStatus {
  schemaVersion: number;
  patchLabel: string;
  source: string;
  overridePath: string;
  totalGroups: number;
}

export interface OAuthStatus {
  connected: boolean;
  accountName: string | null;
  scopes: string[];
  expiresAt: string | null;
  hasClientId: boolean;
}

export interface PrivateStashTab {
  id: string;
  name: string;
  tabType: string;
  index: number;
  itemsCount?: number | null;
}

export const api = {
  getConfig: () => invoke<AppConfig>("get_config"),
  updateConfig: (newConfig: AppConfig) =>
    invoke<AppConfig>("update_config", { newConfig }),
  parseItemText: (rawText: string, emitEvent = true) =>
    invoke<ParsedItem>("parse_item_text", { rawText, emitEvent }),
  getHistory: () => invoke<ParsedItem[]>("get_history"),
  clearHistory: () => invoke<void>("clear_history"),
  getMetadataStatus: () => invoke<MetadataStatus>("get_metadata_status"),
  refreshTradeMetadata: () => invoke<MetadataStatus>("refresh_trade_metadata"),
  getRateLimitStatus: () => invoke<RateLimitSnapshot>("get_rate_limit_status"),
  searchTradePrice: (request: TradeSearchRequest) =>
    invoke<TradeSearchResponse>("search_trade_price", { request }),
  inspectCorruptedJackpots: (params: {
    league: string;
    itemName: string;
    itemClass: string;
    baseType: string;
    statusOption: string;
  }) => invoke<CorruptedJackpotInspection>("inspect_corrupted_jackpots", params),
  getCurrencyRates: () => invoke<CurrencyRates>("get_currency_rates"),
  setCurrencyRates: (rates: CurrencyRates) =>
    invoke<CurrencyRates>("set_currency_rates", { rates }),
  refreshCurrencyRates: (league: string) =>
    invoke<CurrencyRates>("refresh_currency_rates", { league }),
  lookupEconomyPrice: (params: { league: string; itemName: string; baseType: string }) =>
    invoke<EconomyPriceHint | null>("lookup_economy_price", params),
  getEconomySnapshot: (league: string, forceRefresh = false) =>
    invoke<EconomySnapshotView>("get_economy_snapshot", { league, forceRefresh }),
  scanPublicStash: (params: {
    league: string;
    accountName: string;
    maxItems?: number;
    priceFilter?: { amount: number; currency: string } | null;
  }) => invoke<StashValuationResponse>("scan_public_stash", params),
  loadStashValuationState: () =>
    invoke<SavedStashValuationState | null>("load_stash_valuation_state"),
  saveStashValuationState: (snapshot: SavedStashValuationState) =>
    invoke<void>("save_stash_valuation_state", { snapshot }),
  clearStashValuationState: () => invoke<void>("clear_stash_valuation_state"),
  toggleOverlayWindow: () => invoke<boolean>("toggle_overlay_window"),
  showOverlayWindow: () => invoke<void>("show_overlay_window"),
  showMainWindow: () => invoke<void>("show_main_window"),
  setDisplayMode: (mode: DisplayMode) => invoke<void>("set_display_mode", { mode }),
  openOfficialTradeUrl: (url: string) =>
    invoke<void>("open_official_trade_url", { url }),
  openExternalUrl: (url: string) =>
    invoke<void>("open_external_url", { url }),
  analyzeItemCrafting: (item: ParsedItem, league: string, buildFocus?: string) =>
    invoke<CraftingAnalysis>("analyze_item_crafting", { item, league, buildFocus }),
  planCraftingRoutes: (params: {
    item: ParsedItem;
    league: string;
    mode: CraftRouteMode;
    targetGroupId?: string;
    minTier?: number;
    existingModId?: string;
  }) => invoke<CraftingRoutePlan>("plan_crafting_routes", params),
  refreshCraftingEconomy: (league: string) =>
    invoke<CraftingEconomyStatus>("refresh_crafting_economy", { league }),
  simulateCraftStep: (params: {
    item: ParsedItem;
    league: string;
    action: CraftSimAction;
    stepIndex: number;
    previousTotalCostExalted: number;
  }) => invoke<CraftSimResponse>("simulate_craft_step", params),
  runMonteCarloCraft: (params: {
    item: ParsedItem;
    league: string;
    request: MonteCarloRequest;
  }) => invoke<MonteCarloResult>("run_monte_carlo_craft", params),
  checkFinishedCraftMarket: (params: {
    item: ParsedItem;
    league: string;
    targetGroupIds: string[];
    minTier?: number | null;
  }) => invoke<TradeSearchResponse>("check_finished_craft_market", params),
  importPob2Code: (code: string, title?: string) =>
    invoke<BuildLibraryState>("import_pob2_code", { code, title }),
  getBuildLibrary: () => invoke<BuildLibraryState>("get_build_library"),
  setActiveBuild: (buildId: string) =>
    invoke<BuildLibraryState>("set_active_build", { buildId }),
  deleteSavedBuild: (buildId: string) =>
    invoke<BuildLibraryState>("delete_saved_build", { buildId }),
  toggleBuildMilestone: (buildId: string, milestoneId: string) =>
    invoke<BuildLibraryState>("toggle_build_milestone", { buildId, milestoneId }),
  getCampaignMilestones: () => invoke<CampaignMilestone[]>("get_campaign_milestones"),
  detectClientLogPath: () => invoke<string | null>("detect_client_log_path"),
  getZoneTrackerState: () => invoke<ZoneTrackerState>("get_zone_tracker_state"),
  resolveGemIcons: (gemNames: string[]) =>
    invoke<Record<string, string>>("resolve_gem_icons", { gemNames }),
  resolveItemIcons: (
    items: Array<{ key: string; name: string; baseType: string; rarity: string }>
  ) => invoke<Record<string, string>>("resolve_item_icons", { items }),
  loadPassiveTreeData: (treeVersion?: string, forceRefresh?: boolean) =>
    invoke<import("../types").PassiveTreeDataset>("load_passive_tree_data", {
      treeVersion,
      forceRefresh,
    }),
  compareItemWithActiveBuild: (item: ParsedItem) =>
    invoke<BuildUpgradeReport | null>("compare_item_with_active_build", { item }),
  evaluateWaystoneSafety: (item: ParsedItem) =>
    invoke<WaystoneSafetyReport | null>("evaluate_waystone_safety", { item }),
  getModPoolStatus: () => invoke<ModPoolStatus>("get_mod_pool_status"),
  reloadModPoolOverride: () => invoke<ModPoolStatus>("reload_mod_pool_override"),
  getOAuthStatus: () => invoke<OAuthStatus>("get_oauth_status"),
  connectGggOauth: () => invoke<OAuthStatus>("connect_ggg_oauth"),
  disconnectGggOauth: () => invoke<OAuthStatus>("disconnect_ggg_oauth"),
  fetchOauthPrivateStashTabs: (league: string) =>
    invoke<PrivateStashTab[]>("fetch_oauth_private_stash_tabs", { league }),
  fetchOauthCharacters: () => invoke<OAuthCharacterSummary[]>("fetch_oauth_characters"),
  syncOauthCharacterToBuild: (
    characterName: string,
    mode?: "merge_active" | "new_build"
  ) => invoke<BuildLibraryState>("sync_oauth_character_to_build", { characterName, mode }),
  getSessionState: () => invoke<SessionState>("get_session_state"),
  startNewSession: (baselineStashExalted?: number | null) =>
    invoke<SessionState>("start_new_session", { baselineStashExalted }),
  setSessionStashBaseline: (exaltedTotal: number) =>
    invoke<SessionState>("set_session_stash_baseline", { exaltedTotal }),
  updateSessionStashTotal: (exaltedTotal: number) =>
    invoke<SessionState>("update_session_stash_total", { exaltedTotal }),
  updateSaleStatus: (saleId: string, status: SaleStatus) =>
    invoke<SessionState>("update_sale_status", { saleId, status }),
  clearSessionSales: () => invoke<SessionState>("clear_session_sales"),
  scanSessionTrackedTab: (setAsBaseline = false) =>
    invoke<SessionStashScanResult>("scan_session_tracked_tab", { setAsBaseline }),
  hideCurrentWindow: () => getCurrentWindow().hide(),
};

export function onItemParsed(handler: (item: ParsedItem) => void): Promise<UnlistenFn> {
  return listen<ParsedItem>("poe2://item-parsed", (event) => handler(event.payload));
}

export function onConfigUpdated(handler: (cfg: AppConfig) => void): Promise<UnlistenFn> {
  return listen<AppConfig>("poe2://config-updated", (event) => handler(event.payload));
}

export function onCurrencyRatesUpdated(
  handler: (rates: CurrencyRates) => void
): Promise<UnlistenFn> {
  return listen<CurrencyRates>("poe2://currency-rates-updated", (event) =>
    handler(event.payload)
  );
}

export function emitStashPickList(payload: OverlayPickListPayload): Promise<void> {
  return emit("poe2://stash-picklist", payload);
}

export function onStashPickList(
  handler: (payload: OverlayPickListPayload) => void
): Promise<UnlistenFn> {
  return listen<OverlayPickListPayload>("poe2://stash-picklist", (event) =>
    handler(event.payload)
  );
}

export function emitItemValued(payload: ManualItemValuationPayload): Promise<void> {
  return emit("poe2://item-valued", payload);
}

export function onItemValued(
  handler: (payload: ManualItemValuationPayload) => void
): Promise<UnlistenFn> {
  return listen<ManualItemValuationPayload>("poe2://item-valued", (event) =>
    handler(event.payload)
  );
}

export function onZoneChanged(
  handler: (state: ZoneTrackerState) => void
): Promise<UnlistenFn> {
  return listen<ZoneTrackerState>("poe2://zone-changed", (event) =>
    handler(event.payload)
  );
}

export function onBuildLibraryUpdated(
  handler: (lib: BuildLibraryState) => void
): Promise<UnlistenFn> {
  return listen<BuildLibraryState>("poe2://build-library-updated", (event) =>
    handler(event.payload)
  );
}

export function emitOverlayBuildFocus(): Promise<void> {
  return emit("poe2://overlay-focus-build", {});
}

export function onOverlayBuildFocus(handler: () => void): Promise<UnlistenFn> {
  return listen("poe2://overlay-focus-build", () => handler());
}

export function onTradeWhisper(
  handler: (whisper: TradeWhisperEvent) => void
): Promise<UnlistenFn> {
  return listen<TradeWhisperEvent>("poe2://trade-whisper", (event) =>
    handler(event.payload)
  );
}

export function onSessionUpdated(
  handler: (state: SessionState) => void
): Promise<UnlistenFn> {
  return listen<SessionState>("poe2://session-updated", (event) =>
    handler(event.payload)
  );
}
