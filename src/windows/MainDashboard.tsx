import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  Activity,
  Archive,
  ClipboardPaste,
  Coins,
  Compass,
  Hammer,
  History,
  Layers,
  RefreshCw,
  Search,
  Settings,
  ShieldCheck,
  Sparkles,
} from "lucide-react";
import {
  api,
  onConfigUpdated,
  onCurrencyRatesUpdated,
  onItemParsed,
  onItemValued,
} from "../core/bridge/tauriBridge";
import { RateLimitBadge } from "../core/components/RateLimitBadge";
import { useTradePricing } from "../core/hooks/useTradePricing";
import { PriceCheckTab } from "../features/price-checker/PriceCheckTab";
import { PasteItemModal } from "../features/price-checker/components/PasteItemModal";
import { StashValuatorTab } from "../features/stash-valuator/StashValuatorTab";
import {
  matchStashItemsForManualPrice,
  scalePriceEstimateForStack,
} from "../features/stash-valuator/utils/stashSync";
import { CraftingTab } from "../features/crafting/CraftingTab";
import { BuildGuideTab } from "../features/build-guide/BuildGuideTab";
import { SessionTab } from "../features/session/SessionTab";
import { EconomyTab } from "../features/economy/EconomyTab";
import { HistoryTab } from "../features/history/HistoryTab";
import { SettingsTab } from "../features/settings/SettingsTab";
import type {
  AppConfig,
  CurrencyRates,
  MetadataStatus,
  ParsedItem,
  PriceEstimate,
  RateLimitSnapshot,
  StashValuationResponse,
} from "../core/types";

type TabId = "price" | "stash" | "craft" | "build" | "session" | "economy" | "history" | "settings";

export function MainDashboard() {
  const [tab, setTab] = useState<TabId>("price");
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [metadata, setMetadata] = useState<MetadataStatus | null>(null);
  const [rateLimit, setRateLimit] = useState<RateLimitSnapshot | null>(null);
  const [item, setItem] = useState<ParsedItem | null>(null);
  const [history, setHistory] = useState<ParsedItem[]>([]);
  const [showPasteModal, setShowPasteModal] = useState(false);

  const [scanningStash, setScanningStash] = useState(false);
  const [stashResult, setStashResult] = useState<StashValuationResponse | null>(null);
  const [stashScannedAt, setStashScannedAt] = useState<string | null>(null);
  const [stashLivePrices, setStashLivePrices] = useState<Record<string, PriceEstimate>>({});
  const [stashManualPriceIds, setStashManualPriceIds] = useState<Record<string, boolean>>({});
  const [stashPriceTimestamps, setStashPriceTimestamps] = useState<Record<string, string>>({});
  const stashHydratedRef = useRef(false);
  const [syncingMeta, setSyncingMeta] = useState(false);
  const [syncingRates, setSyncingRates] = useState(false);
  const [currencyRates, setCurrencyRates] = useState<CurrencyRates | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  const flashStatus = useCallback((msg: string, ms = 3000) => {
    setStatusMsg(msg);
    window.setTimeout(() => setStatusMsg(null), ms);
  }, []);

  const updateStashLivePrice = useCallback(
    (listingId: string, estimate: PriceEstimate, isManual: boolean) => {
      const nowIso = new Date().toISOString();
      setStashLivePrices((prev) => ({ ...prev, [listingId]: estimate }));
      setStashPriceTimestamps((prev) => ({ ...prev, [listingId]: nowIso }));
      if (isManual) {
        setStashManualPriceIds((prev) => ({ ...prev, [listingId]: true }));
      }
    },
    []
  );

  const syncManualValuationToStash = useCallback(
    (pricedItem: ParsedItem, estimate: PriceEstimate | null, showNotice = true) => {
      if (!estimate || !stashResult) return;
      const matches = matchStashItemsForManualPrice(stashResult.items, pricedItem);
      if (matches.length === 0) return;

      const nowIso = new Date().toISOString();
      setStashLivePrices((prev) => {
        const next = { ...prev };
        for (const entry of matches) {
          next[entry.listingId] = scalePriceEstimateForStack(estimate, entry.stackSize);
        }
        return next;
      });
      setStashPriceTimestamps((prev) => {
        const next = { ...prev };
        for (const entry of matches) {
          next[entry.listingId] = nowIso;
        }
        return next;
      });
      setStashManualPriceIds((prev) => {
        const next = { ...prev };
        for (const entry of matches) {
          next[entry.listingId] = true;
        }
        return next;
      });

      if (showNotice) {
        const first = matches[0];
        const scaled = scalePriceEstimateForStack(estimate, first.stackSize);
        flashStatus(
          `Synced manual valuation to Stash Valuator: ${first.parsedItem.name} → ${scaled.recommendedLabel}`,
          3500
        );
      }
    },
    [stashResult, flashStatus]
  );

  const handleValued = useCallback(
    (valuedItem: ParsedItem, estimate: PriceEstimate) => {
      syncManualValuationToStash(valuedItem, estimate, true);
    },
    [syncManualValuationToStash]
  );

  const handleCraftPresetApplied = useCallback(
    (action: string) => {
      flashStatus(
        action === "finished_stats"
          ? "Applied Finished (+20% Q + Iron Runes) thresholds — click Search to compare!"
          : action === "fractured_only"
          ? "Isolated Fractured core modifier — click Search to price the base!"
          : "Isolated strong affix half — click Search to check Omen-craft base value!",
        3500
      );
    },
    [flashStatus]
  );

  const pricing = useTradePricing({
    item,
    league: config?.league,
    defaultStatusOption: "securable",
    onRateLimitUpdate: setRateLimit,
    onError: setErrorMsg,
    onValued: handleValued,
    onCraftPresetApplied: handleCraftPresetApplied,
  });

  const { resetForItem } = pricing;

  const selectItem = useCallback(
    (next: ParsedItem) => {
      setItem(next);
      resetForItem(next);
      setErrorMsg(null);
    },
    [resetForItem]
  );

  useEffect(() => {
    const unlistenValued = onItemValued(({ item: valuedItem, priceEstimate }) => {
      syncManualValuationToStash(valuedItem, priceEstimate, false);
    });
    return () => {
      unlistenValued.then((fn) => fn());
    };
  }, [syncManualValuationToStash]);

  useEffect(() => {
    Promise.all([
      api.getConfig(),
      api.getMetadataStatus(),
      api.getRateLimitStatus(),
      api.getHistory(),
      api.getCurrencyRates(),
      api.loadStashValuationState().catch(() => null),
    ])
      .then(([cfg, meta, rl, hist, rates, savedStash]) => {
        setConfig(cfg);
        setMetadata(meta);
        setRateLimit(rl);
        setHistory(hist);
        setCurrencyRates(rates);
        if (savedStash?.result) {
          setStashResult(savedStash.result);
          setStashLivePrices(savedStash.livePrices ?? {});
          setStashManualPriceIds(savedStash.manualPriceIds ?? {});
          setStashScannedAt(savedStash.scannedAt ?? null);
          setStashPriceTimestamps(savedStash.priceTimestamps ?? {});
        }
        stashHydratedRef.current = true;
        if (hist.length > 0) selectItem(hist[0]);
      })
      .catch((err) => {
        stashHydratedRef.current = true;
        setErrorMsg(String(err));
      });

    const unlistenItem = onItemParsed((parsed) => {
      selectItem(parsed);
      setHistory((prev) => [parsed, ...prev.filter((i) => i.id !== parsed.id)].slice(0, 25));
    });
    const unlistenCfg = onConfigUpdated((cfg) => setConfig(cfg));
    const unlistenRates = onCurrencyRatesUpdated((rates) => setCurrencyRates(rates));

    const timer = window.setInterval(() => {
      api.getRateLimitStatus().then(setRateLimit).catch(() => {});
    }, 3000);

    return () => {
      window.clearInterval(timer);
      unlistenItem.then((fn) => fn());
      unlistenCfg.then((fn) => fn());
      unlistenRates.then((fn) => fn());
    };
  }, [selectItem]);

  const handleParseSample = async (raw: string) => {
    setErrorMsg(null);
    try {
      const parsed = await api.parseItemText(raw, true);
      selectItem(parsed);
      setTab("price");
      setShowPasteModal(false);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleRefreshMetadata = async () => {
    setSyncingMeta(true);
    setErrorMsg(null);
    setStatusMsg(null);
    try {
      const res = await api.refreshTradeMetadata();
      setMetadata(res);
      if (item) {
        const refreshedItem = await api.parseItemText(item.rawText, false);
        selectItem(refreshedItem);
      }
      setStatusMsg(
        `Synced ${res.leaguesCount} PoE 2 leagues and ${res.statsCount.toLocaleString()} trade stats.`
      );
      const rl = await api.getRateLimitStatus();
      setRateLimit(rl);
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setSyncingMeta(false);
    }
  };

  const handleRefreshRates = async () => {
    if (!config) return;
    setSyncingRates(true);
    setErrorMsg(null);
    try {
      const updated = await api.refreshCurrencyRates(config.league);
      setCurrencyRates(updated);
      flashStatus(`Currency rates synced: 1 Divine = ${updated.divineToExalted} Exalted.`);
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setSyncingRates(false);
    }
  };

  const handleSaveManualRates = async (patch: Partial<CurrencyRates>) => {
    if (!currencyRates) return;
    try {
      const updated = await api.setCurrencyRates({
        ...currencyRates,
        ...patch,
        source: "manual",
      });
      setCurrencyRates(updated);
      flashStatus("Currency rates updated.", 2000);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  // Persist stash valuation snapshot whenever it changes (after initial hydration).
  useEffect(() => {
    if (!stashHydratedRef.current || !stashResult) return;
    const timer = window.setTimeout(() => {
      api
        .saveStashValuationState({
          result: stashResult,
          livePrices: stashLivePrices,
          manualPriceIds: stashManualPriceIds,
          scannedAt: stashScannedAt ?? new Date().toISOString(),
          priceTimestamps: stashPriceTimestamps,
        })
        .catch(() => {});
    }, 300);
    return () => window.clearTimeout(timer);
  }, [stashResult, stashLivePrices, stashManualPriceIds, stashScannedAt, stashPriceTimestamps]);

  const handleClearSavedStash = async () => {
    setStashResult(null);
    setStashLivePrices({});
    setStashManualPriceIds({});
    setStashScannedAt(null);
    setStashPriceTimestamps({});
    await api.clearStashValuationState().catch(() => {});
    flashStatus("Saved stash valuation cleared.", 2000);
  };

  const handleScanPublicStash = async (
    accountName: string,
    maxItems: number,
    priceFilter?: { amount: number; currency: string } | null
  ) => {
    if (!config) return;
    setScanningStash(true);
    setErrorMsg(null);
    try {
      if (accountName !== config.accountName) {
        const updated = await api.updateConfig({ ...config, accountName });
        setConfig(updated);
      }
      const res = await api.scanPublicStash({
        league: config.league,
        accountName,
        maxItems,
        priceFilter: priceFilter ?? null,
      });
      setStashLivePrices({});
      setStashManualPriceIds({});
      setStashPriceTimestamps({});
      setStashScannedAt(new Date().toISOString());
      setStashResult(res);
      setRateLimit(res.rateLimit);
      api.updateSessionStashTotal(res.totalEstimatedExalted).catch(() => {});
    } catch (err) {
      setErrorMsg(String(err));
      api.getRateLimitStatus().then(setRateLimit).catch(() => {});
    } finally {
      setScanningStash(false);
    }
  };

  const handleConfigPatch = async (patch: Partial<AppConfig>) => {
    if (!config) return;
    setErrorMsg(null);
    try {
      const updated = await api.updateConfig({ ...config, ...patch });
      setConfig(updated);
      flashStatus("Settings saved.", 2000);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleClearHistory = async () => {
    await api.clearHistory();
    setHistory([]);
  };

  const currentStashExalted = useMemo(() => {
    if (!stashResult) return null;
    let total = 0;
    for (const entry of stashResult.items) {
      const live = stashLivePrices[entry.listingId];
      if (live && Number.isFinite(live.recommendedExalted)) {
        total += live.recommendedExalted;
      } else if (
        entry.estimatedTotalExalted != null &&
        Number.isFinite(entry.estimatedTotalExalted)
      ) {
        total += entry.estimatedTotalExalted;
      }
    }
    return Math.round(total * 100) / 100;
  }, [stashResult, stashLivePrices]);

  return (
    <div className="flex h-screen flex-col bg-surface text-on-surface select-none">
      {/* Top Bar */}
      <header className="flex flex-wrap items-center justify-between gap-2 border-b border-outline-variant bg-surface-container-lowest px-4 py-2">
        <div className="flex items-center gap-2.5 min-w-0">
          <div className="flex h-6 w-6 shrink-0 items-center justify-center border border-primary/40 bg-surface-container">
            <Sparkles className="h-3.5 w-3.5 text-primary" />
          </div>
          <h1 className="truncate font-display text-lg font-medium tracking-tight text-primary">
            PoE 2 Companion
          </h1>
          <span
            className="hidden sm:inline-flex items-center gap-1 pl-1 font-mono text-[10px] uppercase tracking-wider text-outline"
            title="Zero-Ban Architecture — read-only clipboard & official public APIs only"
          >
            <ShieldCheck className="h-3 w-3 text-outline" />
            <span>Zero-Ban</span>
          </span>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          {config && metadata && (
            <select
              value={config.league}
              onChange={(e) => handleConfigPatch({ league: e.target.value })}
              className="border border-outline-variant bg-surface-container-low px-2.5 py-1 text-xs text-on-surface focus:border-primary focus:outline-none"
            >
              {metadata.leagues.map((lg) => (
                <option key={lg.id} value={lg.id}>
                  {lg.text}
                </option>
              ))}
            </select>
          )}

          <RateLimitBadge snapshot={rateLimit} />

          <button
            onClick={() => setShowPasteModal(true)}
            className="inline-flex items-center gap-1.5 border border-transparent px-2.5 py-1 text-xs font-medium text-on-surface-variant hover:border-outline-variant hover:bg-surface-container-low hover:text-on-surface transition-colors cursor-pointer"
          >
            <ClipboardPaste className="h-3.5 w-3.5" />
            <span>Paste / Test Item</span>
          </button>

          <button
            onClick={() => api.toggleOverlayWindow()}
            title={`Toggle Overlay (${config?.overlayShortcut ?? "Alt+Q"})`}
            className="inline-flex items-center gap-1.5 border border-primary/50 bg-transparent px-2.5 py-1 text-xs font-medium text-primary hover:bg-primary/10 transition-colors cursor-pointer"
          >
            <Layers className="h-3.5 w-3.5" />
            <span>Overlay ({config?.overlayShortcut ?? "Alt+Q"})</span>
          </button>
        </div>
      </header>

      <div className="flex min-h-0 flex-1">
        {/* Sidebar */}
        <aside className="flex w-52 flex-col justify-between border-r border-outline-variant bg-surface-container-lowest px-2.5 py-3">
          <nav className="space-y-4">
            <div>
              <p className="px-2.5 pb-1 font-mono text-[10px] font-medium uppercase tracking-widest text-outline">
                Core
              </p>
              <div className="space-y-0.5">
                <NavButton active={tab === "price"} onClick={() => setTab("price")} icon={Search} label="Price Checker" />
                <NavButton active={tab === "stash"} onClick={() => setTab("stash")} icon={Archive} label="Stash Valuator" />
                <NavButton active={tab === "craft"} onClick={() => setTab("craft")} icon={Hammer} label="Crafting" />
                <NavButton active={tab === "build"} onClick={() => setTab("build")} icon={Compass} label="Build Guide" />
              </div>
            </div>

            <div>
              <p className="px-2.5 pb-1 font-mono text-[10px] font-medium uppercase tracking-widest text-outline">
                Tools
              </p>
              <div className="space-y-0.5">
                <NavButton active={tab === "session"} onClick={() => setTab("session")} icon={Activity} label="Session & Sales" />
                <NavButton active={tab === "economy"} onClick={() => setTab("economy")} icon={Coins} label="Economy" />
                <NavButton active={tab === "history"} onClick={() => setTab("history")} icon={History} label="History" count={history.length} />
                <NavButton active={tab === "settings"} onClick={() => setTab("settings")} icon={Settings} label="Settings" />
              </div>
            </div>
          </nav>

          <div className="flex items-center justify-between gap-2 border-t border-outline-variant/60 px-1.5 pt-2.5 text-[11px] text-outline">
            <button
              onClick={handleRefreshMetadata}
              disabled={syncingMeta}
              title={
                metadata?.statsCount
                  ? `Trade2 dictionary synced (${metadata.statsCount.toLocaleString()} stats across ${metadata.leaguesCount} leagues) — click to refresh`
                  : "Sync PoE 2 Trade leagues and stat dictionary"
              }
              className="inline-flex items-center gap-1.5 text-on-surface-variant hover:text-primary disabled:opacity-50 transition-colors cursor-pointer"
            >
              <RefreshCw className={`h-3 w-3 ${syncingMeta ? "animate-spin text-primary" : ""}`} />
              <span>{syncingMeta ? "Syncing..." : "Sync Trade2"}</span>
            </button>
            <span
              className="font-mono text-[10px] text-outline"
              title={
                metadata?.statsCount
                  ? `${metadata.statsCount.toLocaleString()} Trade2 stats loaded`
                  : "Trade2 stats not synced yet"
              }
            >
              {metadata?.statsCount ? metadata.statsCount.toLocaleString() : "—"}
            </span>
          </div>
        </aside>

        {/* Main Content */}
        <main className="min-w-0 flex-1 overflow-y-auto p-5 select-text">
          {errorMsg && (
            <div className="mb-4 rounded-lg border border-rose-500/40 bg-rose-950/50 px-3.5 py-2.5 text-xs text-rose-200">
              {errorMsg}
            </div>
          )}
          {statusMsg && (
            <div className="mb-4 rounded-lg border border-emerald-500/40 bg-emerald-950/40 px-3.5 py-2 text-xs text-emerald-200">
              {statusMsg}
            </div>
          )}

          {tab === "price" && (
            <PriceCheckTab
              item={item}
              metadata={metadata}
              rateLimit={rateLimit}
              selections={pricing.selections}
              setSelections={pricing.setSelections}
              presetMode={pricing.presetMode}
              toggles={pricing.toggles}
              setToggles={pricing.setToggles}
              statusOption={pricing.statusOption}
              setStatusOption={pricing.setStatusOption}
              modPlanMap={pricing.modPlanMap}
              selectedFilterCount={pricing.selectedFilterCount}
              lastSearchRequest={pricing.lastSearchRequest}
              lastSearchMode={pricing.lastSearchMode}
              tradeResult={pricing.tradeResult}
              economyHint={pricing.economyHint}
              minSellValueExalted={config?.minStashValueExalted ?? 5}
              jackpotInspection={pricing.jackpotInspection}
              searching={pricing.searching}
              broadening={pricing.broadening}
              inspectingJackpots={pricing.inspectingJackpots}
              polishRoi={pricing.polishRoi}
              checkingPolishRoi={pricing.checkingPolishRoi}
              onParseSample={handleParseSample}
              onRefreshMetadata={handleRefreshMetadata}
              onApplyPreset={pricing.handleApplyPreset}
              onApplyCraftPreset={pricing.handleApplyCraftPreset}
              onSetAllMatchedFilters={pricing.setAllMatchedFilters}
              onAutoPrice={pricing.handleAutoPrice}
              onSearchTrade={pricing.handleSearchTrade}
              onBroadenSearch={pricing.handleBroadenSearch}
              onInspectCorruptedJackpots={pricing.handleInspectCorruptedJackpots}
              onComparePolishRoi={pricing.handleComparePolishRoi}
            />
          )}

          {config && (
            <div className={tab === "stash" ? "block" : "hidden"}>
              <StashValuatorTab
                league={config.league}
                accountName={config.accountName}
                minSellValueExalted={config.minStashValueExalted ?? 5}
                staleWarningHours={config.stashStaleWarningHours ?? 6}
                onMinSellValueChange={(val) =>
                  handleConfigPatch({ minStashValueExalted: val })
                }
                rateLimit={rateLimit}
                onRateLimitUpdate={setRateLimit}
                scanning={scanningStash}
                result={stashResult}
                scannedAt={stashScannedAt}
                livePrices={stashLivePrices}
                manualPriceIds={stashManualPriceIds}
                priceTimestamps={stashPriceTimestamps}
                onUpdateLivePrice={updateStashLivePrice}
                onScan={handleScanPublicStash}
                onClearSaved={handleClearSavedStash}
                onInspectInPriceChecker={(stashItem) => {
                  selectItem(stashItem);
                  setTab("price");
                }}
              />
            </div>
          )}

          {tab === "craft" && (
            <CraftingTab
              item={item}
              history={history}
              league={config?.league ?? "Standard"}
              onSelectItem={selectItem}
              onOpenPasteModal={() => setShowPasteModal(true)}
              onParseSample={async (raw) => {
                setErrorMsg(null);
                try {
                  const parsed = await api.parseItemText(raw, true);
                  selectItem(parsed);
                } catch (err) {
                  setErrorMsg(String(err));
                }
              }}
            />
          )}
          {tab === "build" && (
            <BuildGuideTab config={config} onConfigPatch={handleConfigPatch} />
          )}

          <div className={tab === "session" ? "block" : "hidden"}>
            <SessionTab
              config={config}
              onConfigPatch={handleConfigPatch}
              currencyRates={currencyRates}
              currentStashExalted={currentStashExalted}
              availableStashTabs={stashResult?.availableTabs ?? []}
              onRateLimitUpdate={setRateLimit}
            />
          </div>

          {tab === "economy" && (
            <EconomyTab
              league={config?.league ?? "Standard"}
              currencyRates={currencyRates}
              onRefreshRates={handleRefreshRates}
            />
          )}

          {tab === "history" && (
            <HistoryTab
              history={history}
              onClearHistory={handleClearHistory}
              onSelectItem={(h) => {
                selectItem(h);
                setTab("price");
              }}
              onCraftItem={(h) => {
                selectItem(h);
                setTab("craft");
              }}
            />
          )}

          {tab === "settings" && config && (
            <SettingsTab
              config={config}
              currencyRates={currencyRates}
              syncingRates={syncingRates}
              onConfigPatch={handleConfigPatch}
              onRefreshRates={handleRefreshRates}
              onSaveManualRates={handleSaveManualRates}
            />
          )}
        </main>
      </div>

      {/* Mandatory GGG Disclaimer Footer */}
      <footer className="border-t border-outline-variant bg-surface-container-lowest px-4 py-1.5 text-center font-mono text-[10px] tracking-wide text-outline">
        This product isn&apos;t affiliated with or endorsed by Grinding Gear Games in any way.
      </footer>

      <PasteItemModal
        open={showPasteModal}
        onClose={() => setShowPasteModal(false)}
        onParse={handleParseSample}
      />
    </div>
  );
}

function NavButton({
  active,
  onClick,
  icon: Icon,
  label,
  count,
}: {
  active: boolean;
  onClick: () => void;
  icon: typeof Search;
  label: string;
  count?: number;
}) {
  return (
    <button
      onClick={onClick}
      className={`flex w-full items-center justify-between border-l-2 px-2.5 py-2 text-xs font-medium transition-colors cursor-pointer ${
        active
          ? "border-l-primary bg-surface-container text-primary"
          : "border-l-transparent text-on-surface-variant hover:bg-surface-container-low hover:text-on-surface"
      }`}
    >
      <span className="flex items-center gap-2">
        <Icon className="h-3.5 w-3.5 shrink-0" />
        <span>{label}</span>
      </span>
      {count !== undefined && (
        <span
          className={`font-mono text-[11px] ${
            active ? "text-on-surface-variant" : "text-outline"
          }`}
        >
          {count}
        </span>
      )}
    </button>
  );
}
