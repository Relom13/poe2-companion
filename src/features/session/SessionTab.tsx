import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  Activity,
  Check,
  Clock,
  Coins,
  Map as MapIcon,
  MessageSquare,
  RefreshCw,
  RotateCcw,
  Skull,
  TrendingUp,
  X,
} from "lucide-react";
import { api, onSessionUpdated } from "../../core/bridge/tauriBridge";
import type {
  AppConfig,
  CurrencyRates,
  RateLimitSnapshot,
  SaleStatus,
  SessionState,
} from "../../core/types";

interface Props {
  config: AppConfig | null;
  onConfigPatch: (patch: Partial<AppConfig>) => void;
  currencyRates: CurrencyRates | null;
  currentStashExalted: number | null;
  availableStashTabs: string[];
  onRateLimitUpdate: (rl: RateLimitSnapshot) => void;
}

function formatDuration(totalSecs: number): string {
  const s = Math.max(0, Math.floor(totalSecs));
  const hrs = Math.floor(s / 3600);
  const mins = Math.floor((s % 3600) / 60);
  const secs = s % 60;
  if (hrs > 0) {
    return `${hrs}h ${String(mins).padStart(2, "0")}m ${String(secs).padStart(2, "0")}s`;
  }
  return `${String(mins).padStart(2, "0")}m ${String(secs).padStart(2, "0")}s`;
}

function formatExAndDiv(exalted: number, divRate: number): string {
  const sign = exalted < 0 ? "-" : "";
  const abs = Math.abs(exalted);
  const exLabel = abs >= 10 ? `${Math.round(abs).toLocaleString()} ex` : `${abs.toFixed(1)} ex`;
  if (divRate > 0 && abs >= divRate * 0.25) {
    return `${sign}${exLabel} (${sign}${(abs / divRate).toFixed(2)} div)`;
  }
  return `${sign}${exLabel}`;
}

const AUTO_SYNC_COOLDOWN_MS = 240_000; // 4 minutes minimum between auto-scans

export function SessionTab({
  config,
  onConfigPatch,
  currencyRates,
  currentStashExalted,
  availableStashTabs,
  onRateLimitUpdate,
}: Props) {
  const league = config?.league ?? "Standard";
  const clientLogEnabled = config?.clientLogEnabled ?? false;

  const [session, setSession] = useState<SessionState | null>(null);
  const [nowMs, setNowMs] = useState(() => Date.now());
  const [subTab, setSubTab] = useState<"runs" | "sales">("runs");
  const [hideTowns, setHideTowns] = useState(true);
  const [saleStatusFilter, setSaleStatusFilter] = useState<"all" | SaleStatus>("all");
  const [minSaleExalted, setMinSaleExalted] = useState<string>("0");
  const [manualStashInput, setManualStashInput] = useState<string>("");
  const [trackedTabDraft, setTrackedTabDraft] = useState<string>(
    config?.sessionTrackedTab ?? ""
  );
  const [priceAmountDraft, setPriceAmountDraft] = useState<string>(
    config?.sessionPriceFilterAmount != null ? String(config.sessionPriceFilterAmount) : ""
  );
  const [priceCurrencyDraft, setPriceCurrencyDraft] = useState<string>(
    config?.sessionPriceFilterCurrency ?? "mirror"
  );
  const [scanningTab, setScanningTab] = useState(false);
  const [scanNotice, setScanNotice] = useState<string | null>(null);
  const [knownTabs, setKnownTabs] = useState<string[]>(availableStashTabs);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const prevRunWasMapRef = useRef<boolean>(false);
  const lastAutoSyncAtRef = useRef<number>(0);

  const divRate = currencyRates?.divineToExalted ?? 100;

  useEffect(() => {
    setTrackedTabDraft(config?.sessionTrackedTab ?? "");
    setPriceAmountDraft(
      config?.sessionPriceFilterAmount != null ? String(config.sessionPriceFilterAmount) : ""
    );
    setPriceCurrencyDraft(config?.sessionPriceFilterCurrency ?? "mirror");
  }, [
    config?.sessionTrackedTab,
    config?.sessionPriceFilterAmount,
    config?.sessionPriceFilterCurrency,
  ]);

  useEffect(() => {
    if (availableStashTabs.length > 0) {
      setKnownTabs((prev) => Array.from(new Set([...availableStashTabs, ...prev])));
    }
  }, [availableStashTabs]);

  const handleScanTrackedTab = useCallback(
    async (setAsBaseline: boolean) => {
      setScanningTab(true);
      setErrorMsg(null);
      try {
        const res = await api.scanSessionTrackedTab(setAsBaseline);
        setSession(res.session);
        onRateLimitUpdate(res.rateLimit);
        if (res.availableTabs.length > 0) {
          setKnownTabs((prev) => Array.from(new Set([...res.availableTabs, ...prev])));
        }
        const tabLabel = res.trackedTab ? `"${res.trackedTab}"` : "all public tabs";
        const modeLabel = setAsBaseline ? "Baseline set" : "Updated";
        setScanNotice(
          `${modeLabel} from ${tabLabel}: ${res.matchedItemsCount} items = ${formatExAndDiv(
            res.totalExalted,
            divRate
          )}${res.cached ? " (cached)" : ""}`
        );
      } catch (err) {
        setErrorMsg(String(err));
      } finally {
        setScanningTab(false);
      }
    },
    [divRate, onRateLimitUpdate]
  );

  // Optional, rate-limited auto-sync when returning to Hideout after completing a map.
  useEffect(() => {
    const cur = session?.currentRun;
    if (!cur) return;
    const isNowHideout = cur.isHideoutOrTown;
    const wasInMap = prevRunWasMapRef.current;
    prevRunWasMapRef.current = !isNowHideout;

    if (!config?.sessionAutoSyncOnHideout || !wasInMap || !isNowHideout) {
      return;
    }
    const now = Date.now();
    if (now - lastAutoSyncAtRef.current < AUTO_SYNC_COOLDOWN_MS) {
      return;
    }
    lastAutoSyncAtRef.current = now;
    // Wait 12s after entering Hideout so GGG Trade2 indexes the stash/zone change.
    const timer = window.setTimeout(() => {
      handleScanTrackedTab(false);
    }, 12_000);
    return () => window.clearTimeout(timer);
  }, [session?.currentRun?.zone, session?.currentRun?.enteredAt, config?.sessionAutoSyncOnHideout, handleScanTrackedTab]);

  const handleSaveTrackingConfig = () => {
    const parsedAmt = Number.parseFloat(priceAmountDraft);
    onConfigPatch({
      sessionTrackedTab: trackedTabDraft.trim(),
      sessionPriceFilterAmount:
        Number.isFinite(parsedAmt) && parsedAmt > 0 ? parsedAmt : null,
      sessionPriceFilterCurrency: priceCurrencyDraft || "mirror",
    });
  };

  const handleApply999MirrorPreset = () => {
    setPriceAmountDraft("999");
    setPriceCurrencyDraft("mirror");
    onConfigPatch({
      sessionTrackedTab: trackedTabDraft.trim(),
      sessionPriceFilterAmount: 999,
      sessionPriceFilterCurrency: "mirror",
    });
  };

  useEffect(() => {
    api
      .getSessionState()
      .then(setSession)
      .catch((err) => setErrorMsg(String(err)));

    const unlisten = onSessionUpdated(setSession);
    const timer = window.setInterval(() => setNowMs(Date.now()), 1000);
    return () => {
      window.clearInterval(timer);
      unlisten.then((fn) => fn());
    };
  }, []);

  const stats = useMemo(() => {
    if (!session) return null;
    const startedMs = Date.parse(session.startedAt);
    const elapsedSecs = Number.isFinite(startedMs)
      ? Math.max(0, Math.floor((nowMs - startedMs) / 1000))
      : 0;
    const elapsedHours = elapsedSecs / 3600;

    const mapRuns = session.completedRuns.filter((r) => !r.isHideoutOrTown);
    const totalMapSecs = mapRuns.reduce((acc, r) => acc + r.durationSecs, 0);
    const avgMapSecs = mapRuns.length > 0 ? Math.round(totalMapSecs / mapRuns.length) : 0;

    const stashDelta =
      session.baselineStashExalted != null && session.latestStashExalted != null
        ? session.latestStashExalted - session.baselineStashExalted
        : null;

    const soldSales = session.sales.filter((s) => s.status === "sold");
    const pendingSales = session.sales.filter((s) => s.status === "pending");
    const soldExalted = soldSales.reduce((acc, s) => acc + (s.exaltedValue ?? 0), 0);

    const effectiveProfitEx = stashDelta != null ? stashDelta : soldExalted;
    const exPerHour = elapsedHours >= 1 / 60 ? effectiveProfitEx / elapsedHours : 0;
    const exPerMap = mapRuns.length > 0 ? effectiveProfitEx / mapRuns.length : 0;

    const activeRunSecs = session.currentRun
      ? Math.max(
          0,
          Math.floor((nowMs - Date.parse(session.currentRun.enteredAt)) / 1000)
        )
      : 0;

    const tabBreakdown = new Map<string, { count: number; exalted: number }>();
    for (const s of soldSales) {
      const prev = tabBreakdown.get(s.stashTab) ?? { count: 0, exalted: 0 };
      prev.count += 1;
      prev.exalted += s.exaltedValue ?? 0;
      tabBreakdown.set(s.stashTab, prev);
    }

    return {
      elapsedSecs,
      mapRunsCount: mapRuns.length,
      avgMapSecs,
      stashDelta,
      soldCount: soldSales.length,
      pendingCount: pendingSales.length,
      soldExalted,
      effectiveProfitEx,
      exPerHour,
      exPerMap,
      activeRunSecs,
      tabBreakdown: Array.from(tabBreakdown.entries()).sort(
        (a, b) => b[1].exalted - a[1].exalted
      ),
    };
  }, [session, nowMs]);

  const filteredRuns = useMemo(() => {
    if (!session) return [];
    return hideTowns
      ? session.completedRuns.filter((r) => !r.isHideoutOrTown)
      : session.completedRuns;
  }, [session, hideTowns]);

  const filteredSales = useMemo(() => {
    if (!session) return [];
    const minVal = Number.parseFloat(minSaleExalted) || 0;
    return session.sales.filter((s) => {
      if (saleStatusFilter !== "all" && s.status !== saleStatusFilter) return false;
      if (minVal > 0 && (s.exaltedValue ?? 0) < minVal) return false;
      return true;
    });
  }, [session, saleStatusFilter, minSaleExalted]);

  const handleStartNewSession = async () => {
    setErrorMsg(null);
    try {
      const next = await api.startNewSession(currentStashExalted);
      setSession(next);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleSetBaseline = async (val: number) => {
    setErrorMsg(null);
    try {
      const next = await api.setSessionStashBaseline(val);
      setSession(next);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleUpdateLatest = async (val: number) => {
    setErrorMsg(null);
    try {
      const next = await api.updateSessionStashTotal(val);
      setSession(next);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleSaleStatus = async (saleId: string, status: SaleStatus) => {
    setErrorMsg(null);
    try {
      const next = await api.updateSaleStatus(saleId, status);
      setSession(next);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleClearSales = async () => {
    setErrorMsg(null);
    try {
      const next = await api.clearSessionSales();
      setSession(next);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const parsedManual = Number.parseFloat(manualStashInput);
  const manualValid = Number.isFinite(parsedManual) && parsedManual >= 0;

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="flex items-center gap-2 text-base font-semibold text-stone-100">
            <Activity className="h-4 w-4 text-amber-400" />
            <span>Session &amp; Sales Tracker</span>
          </h2>
          <p className="text-xs text-stone-400">
            Passive <code className="text-stone-300">Client.txt</code> map timer, stash delta profit/hr, and whisper sales log ({league}).
          </p>
        </div>

        <button
          onClick={handleStartNewSession}
          className="flex items-center gap-1.5 rounded border border-amber-500/40 bg-amber-950/40 px-3 py-1.5 text-xs font-medium text-amber-200 hover:bg-amber-900/50 cursor-pointer"
        >
          <RotateCcw className="h-3.5 w-3.5" />
          <span>New Session</span>
        </button>
      </div>

      {!clientLogEnabled && (
        <div className="rounded-lg border border-amber-500/30 bg-amber-950/20 px-3.5 py-2.5 text-xs text-amber-200">
          Passive <code className="font-mono">Client.txt</code> tracking is currently disabled. Enable it in{" "}
          <strong>Build Guide → Campaign &amp; Client.txt</strong> (or <strong>Settings</strong>) to auto-track map runs, deaths, and trade whispers.
        </div>
      )}

      {errorMsg && (
        <div className="rounded-lg border border-rose-500/40 bg-rose-950/50 px-3.5 py-2 text-xs text-rose-200">
          {errorMsg}
        </div>
      )}

      {/* Active Zone Banner */}
      {session?.currentRun && (
        <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-stone-800 bg-stone-900/70 px-3.5 py-2.5 text-xs">
          <div className="flex items-center gap-2">
            <span
              className={`h-2 w-2 rounded-full ${
                session.currentRun.isHideoutOrTown ? "bg-sky-400" : "bg-emerald-400 animate-pulse"
              }`}
            />
            <span className="text-stone-400">
              {session.currentRun.isHideoutOrTown ? "Town / Hideout:" : "Active Map:"}
            </span>
            <span className="font-semibold text-stone-100">{session.currentRun.zone}</span>
            {session.currentRun.deaths > 0 && (
              <span className="rounded bg-rose-950/80 px-1.5 py-0.5 font-mono text-[10px] text-rose-300">
                {session.currentRun.deaths} death{session.currentRun.deaths > 1 ? "s" : ""}
              </span>
            )}
          </div>
          <span className="font-mono text-amber-300">
            {formatDuration(stats?.activeRunSecs ?? 0)}
          </span>
        </div>
      )}

      {/* KPI Grid */}
      {stats && session && (
        <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
          <div className="rounded-lg border border-stone-800 bg-stone-900/60 p-3">
            <div className="flex items-center gap-1.5 text-[11px] text-stone-400">
              <Clock className="h-3.5 w-3.5 text-amber-400" />
              <span>Session Elapsed</span>
            </div>
            <div className="mt-1 font-mono text-lg font-semibold text-stone-100">
              {formatDuration(stats.elapsedSecs)}
            </div>
            <div className="mt-0.5 text-[11px] text-stone-400">
              {stats.mapRunsCount} maps · avg {formatDuration(stats.avgMapSecs)}
            </div>
          </div>

          <div className="rounded-lg border border-stone-800 bg-stone-900/60 p-3">
            <div className="flex items-center gap-1.5 text-[11px] text-stone-400">
              <TrendingUp className="h-3.5 w-3.5 text-emerald-400" />
              <span>
                {stats.stashDelta != null ? "Net Stash Profit" : "Confirmed Sales"}
              </span>
            </div>
            <div
              className={`mt-1 font-mono text-lg font-semibold ${
                stats.effectiveProfitEx >= 0 ? "text-emerald-300" : "text-rose-300"
              }`}
            >
              {formatExAndDiv(stats.effectiveProfitEx, divRate)}
            </div>
            <div className="mt-0.5 text-[11px] text-stone-400">
              {formatExAndDiv(stats.exPerHour, divRate)} / hr
            </div>
          </div>

          <div className="rounded-lg border border-stone-800 bg-stone-900/60 p-3">
            <div className="flex items-center gap-1.5 text-[11px] text-stone-400">
              <Coins className="h-3.5 w-3.5 text-amber-300" />
              <span>Per Map &amp; Sales</span>
            </div>
            <div className="mt-1 font-mono text-lg font-semibold text-stone-100">
              {formatExAndDiv(stats.exPerMap, divRate)} / map
            </div>
            <div className="mt-0.5 text-[11px] text-stone-400">
              {stats.soldCount} sold ({formatExAndDiv(stats.soldExalted, divRate)}) · {stats.pendingCount} pending
            </div>
          </div>

          <div className="rounded-lg border border-stone-800 bg-stone-900/60 p-3">
            <div className="flex items-center gap-1.5 text-[11px] text-stone-400">
              <Skull className="h-3.5 w-3.5 text-rose-400" />
              <span>Survival &amp; Progress</span>
            </div>
            <div className="mt-1 font-mono text-lg font-semibold text-stone-100">
              {session.totalDeaths} deaths
            </div>
            <div className="mt-0.5 text-[11px] text-stone-400">
              {session.totalLevelUps} level-up{session.totalLevelUps === 1 ? "" : "s"} this session
            </div>
          </div>
        </div>
      )}

      {/* Stash Baseline vs Latest Controls + Tracked Currency Tab */}
      {session && (
        <div className="space-y-3 rounded-lg border border-stone-800 bg-stone-900/50 p-3.5 text-xs">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="space-y-0.5">
              <div className="font-medium text-stone-200">
                Tracked Currency / Dump Tab Profit Basis
              </div>
              <div className="text-[11px] text-stone-400">
                Baseline:{" "}
                <span className="font-mono text-stone-200">
                  {session.baselineStashExalted != null
                    ? formatExAndDiv(session.baselineStashExalted, divRate)
                    : "Not set"}
                </span>{" "}
                · Latest:{" "}
                <span className="font-mono text-stone-200">
                  {session.latestStashExalted != null
                    ? formatExAndDiv(session.latestStashExalted, divRate)
                    : "Not set"}
                </span>
                {currentStashExalted != null && (
                  <>
                    {" "}
                    · Stash Valuator:{" "}
                    <span className="font-mono text-amber-300">
                      {formatExAndDiv(currentStashExalted, divRate)}
                    </span>
                  </>
                )}
              </div>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <button
                disabled={scanningTab}
                onClick={() => handleScanTrackedTab(true)}
                className="flex items-center gap-1.5 rounded border border-amber-500/40 bg-amber-950/40 px-2.5 py-1 text-[11px] font-medium text-amber-200 hover:bg-amber-900/50 disabled:opacity-50 cursor-pointer"
              >
                <RefreshCw className={`h-3 w-3 ${scanningTab ? "animate-spin" : ""}`} />
                <span>Scan &amp; Set Baseline</span>
              </button>
              <button
                disabled={scanningTab}
                onClick={() => handleScanTrackedTab(false)}
                className="flex items-center gap-1.5 rounded border border-emerald-500/40 bg-emerald-950/40 px-2.5 py-1 text-[11px] font-medium text-emerald-200 hover:bg-emerald-900/50 disabled:opacity-50 cursor-pointer"
              >
                <RefreshCw className={`h-3 w-3 ${scanningTab ? "animate-spin" : ""}`} />
                <span>Scan Tracked Tab</span>
              </button>
            </div>
          </div>

          {scanNotice && (
            <div className="rounded border border-emerald-500/30 bg-emerald-950/30 px-2.5 py-1.5 text-[11px] text-emerald-200">
              {scanNotice}
            </div>
          )}

          {/* Tracked Tab & Optional Exact-Price Filter */}
          <div className="flex flex-wrap items-center gap-2 border-t border-stone-800/80 pt-2.5">
            <label className="flex items-center gap-1.5 text-[11px] text-stone-400">
              <span>Tab name:</span>
              <input
                type="text"
                list="session-known-stash-tabs"
                value={trackedTabDraft}
                onChange={(e) => setTrackedTabDraft(e.target.value)}
                onBlur={handleSaveTrackingConfig}
                placeholder="All public tabs (e.g. Currency)"
                className="w-44 rounded border border-stone-700 bg-stone-950 px-2 py-1 text-[11px] text-stone-100 placeholder:text-stone-500"
              />
              <datalist id="session-known-stash-tabs">
                {knownTabs.map((t) => (
                  <option key={t} value={t} />
                ))}
              </datalist>
            </label>

            <label className="flex items-center gap-1 text-[11px] text-stone-400">
              <span>Exact price filter:</span>
              <input
                type="number"
                min={0}
                step="any"
                value={priceAmountDraft}
                onChange={(e) => setPriceAmountDraft(e.target.value)}
                onBlur={handleSaveTrackingConfig}
                placeholder="Optional (999)"
                className="w-24 rounded border border-stone-700 bg-stone-950 px-2 py-1 font-mono text-[11px] text-stone-100 placeholder:text-stone-500"
              />
              <select
                value={priceCurrencyDraft}
                onChange={(e) => {
                  const nextCur = e.target.value;
                  setPriceCurrencyDraft(nextCur);
                  const parsedAmt = Number.parseFloat(priceAmountDraft);
                  onConfigPatch({
                    sessionTrackedTab: trackedTabDraft.trim(),
                    sessionPriceFilterAmount:
                      Number.isFinite(parsedAmt) && parsedAmt > 0 ? parsedAmt : null,
                    sessionPriceFilterCurrency: nextCur,
                  });
                }}
                className="rounded border border-stone-700 bg-stone-950 px-1.5 py-1 text-[11px] text-stone-200"
              >
                <option value="mirror">mirror</option>
                <option value="divine">divine</option>
                <option value="exalted">exalted</option>
                <option value="chaos">chaos</option>
              </select>
            </label>

            <button
              type="button"
              onClick={handleApply999MirrorPreset}
              title="Set your Currency Tab to Public -> Exact Price on All Items -> 999 Mirror in-game to isolate it cleanly"
              className="rounded border border-stone-700 bg-stone-800 px-2 py-1 text-[10px] text-stone-300 hover:border-amber-500/40 cursor-pointer"
            >
              Preset: 999 Mirror
            </button>

            <label className="ml-auto flex items-center gap-1.5 text-[11px] text-stone-300 cursor-pointer">
              <input
                type="checkbox"
                checked={config?.sessionAutoSyncOnHideout ?? false}
                onChange={(e) =>
                  onConfigPatch({ sessionAutoSyncOnHideout: e.target.checked })
                }
                className="accent-amber-500"
              />
              <span>Auto-scan on Hideout (4m cooldown)</span>
            </label>
          </div>

          {/* Manual override */}
          <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-800/80 pt-2">
            <span className="text-[10px] text-stone-500">
              Tip: set your Currency Tab to Public → Exact Price <code className="text-stone-400">999 Mirror</code> to scan only that tab without whispers (real Exalted value is computed from poe2scout).
            </span>
            <div className="flex items-center gap-1">
              <input
                type="number"
                min={0}
                step="any"
                value={manualStashInput}
                onChange={(e) => setManualStashInput(e.target.value)}
                placeholder="Manual Exalted"
                className="w-28 rounded border border-stone-700 bg-stone-950 px-2 py-1 font-mono text-[11px] text-stone-100"
              />
              <button
                disabled={!manualValid}
                onClick={() => manualValid && handleSetBaseline(parsedManual)}
                className="rounded border border-stone-700 bg-stone-800 px-2 py-1 text-[11px] text-stone-200 hover:border-amber-500/40 disabled:opacity-40 cursor-pointer"
              >
                Base
              </button>
              <button
                disabled={!manualValid}
                onClick={() => manualValid && handleUpdateLatest(parsedManual)}
                className="rounded border border-stone-700 bg-stone-800 px-2 py-1 text-[11px] text-stone-200 hover:border-emerald-500/40 disabled:opacity-40 cursor-pointer"
              >
                Now
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Sub-tab Switcher */}
      <div className="flex items-center gap-2 border-b border-stone-800 pb-2">
        <button
          onClick={() => setSubTab("runs")}
          className={`flex items-center gap-1.5 rounded px-3 py-1.5 text-xs font-medium cursor-pointer ${
            subTab === "runs"
              ? "bg-amber-500/20 text-amber-200 border border-amber-500/40"
              : "text-stone-400 hover:text-stone-200 border border-transparent"
          }`}
        >
          <MapIcon className="h-3.5 w-3.5" />
          <span>Map Runs ({filteredRuns.length})</span>
        </button>
        <button
          onClick={() => setSubTab("sales")}
          className={`flex items-center gap-1.5 rounded px-3 py-1.5 text-xs font-medium cursor-pointer ${
            subTab === "sales"
              ? "bg-amber-500/20 text-amber-200 border border-amber-500/40"
              : "text-stone-400 hover:text-stone-200 border border-transparent"
          }`}
        >
          <MessageSquare className="h-3.5 w-3.5" />
          <span>Whisper &amp; Sales Log ({session?.sales.length ?? 0})</span>
        </button>
      </div>

      {/* Map Runs Table */}
      {subTab === "runs" && (
        <div className="space-y-2">
          <div className="flex items-center justify-between text-xs">
            <label className="flex items-center gap-2 text-stone-300 cursor-pointer">
              <input
                type="checkbox"
                checked={hideTowns}
                onChange={(e) => setHideTowns(e.target.checked)}
                className="accent-amber-500"
              />
              <span>Hide Hideout &amp; Town transitions</span>
            </label>
          </div>

          {filteredRuns.length === 0 ? (
            <div className="rounded-lg border border-stone-800 bg-stone-900/40 p-6 text-center text-xs text-stone-400">
              No completed runs recorded yet in this session. Enter a map in PoE 2 while{" "}
              <code className="text-stone-300">Client.txt</code> watching is enabled.
            </div>
          ) : (
            <div className="overflow-x-auto rounded-lg border border-stone-800">
              <table className="w-full text-left text-xs">
                <thead className="border-b border-stone-800 bg-stone-900/80 text-[11px] uppercase tracking-wider text-stone-400">
                  <tr>
                    <th className="px-3 py-2">Zone</th>
                    <th className="px-3 py-2">Type</th>
                    <th className="px-3 py-2 text-right">Duration</th>
                    <th className="px-3 py-2 text-right">Deaths</th>
                    <th className="px-3 py-2 text-right">Ended</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-stone-800/70 bg-stone-950/40">
                  {filteredRuns.map((run) => (
                    <tr key={run.id} className="hover:bg-stone-900/40">
                      <td className="px-3 py-2 font-medium text-stone-100">{run.zone}</td>
                      <td className="px-3 py-2">
                        <span
                          className={`rounded px-1.5 py-0.5 text-[10px] font-medium ${
                            run.isHideoutOrTown
                              ? "bg-sky-950/70 text-sky-300"
                              : "bg-emerald-950/70 text-emerald-300"
                          }`}
                        >
                          {run.isHideoutOrTown ? "Town/HO" : "Map/Zone"}
                        </span>
                      </td>
                      <td className="px-3 py-2 text-right font-mono text-amber-200">
                        {formatDuration(run.durationSecs)}
                      </td>
                      <td className="px-3 py-2 text-right font-mono text-stone-300">
                        {run.deaths > 0 ? (
                          <span className="text-rose-400">{run.deaths}</span>
                        ) : (
                          "0"
                        )}
                      </td>
                      <td className="px-3 py-2 text-right font-mono text-[11px] text-stone-400">
                        {new Date(run.endedAt).toLocaleTimeString()}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>
      )}

      {/* Whisper & Sales Log */}
      {subTab === "sales" && (
        <div className="space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
            <div className="flex flex-wrap items-center gap-1.5">
              {(["all", "pending", "sold", "dismissed"] as const).map((st) => (
                <button
                  key={st}
                  onClick={() => setSaleStatusFilter(st)}
                  className={`rounded px-2.5 py-1 text-[11px] capitalize cursor-pointer ${
                    saleStatusFilter === st
                      ? "bg-amber-500/20 text-amber-200 border border-amber-500/40"
                      : "bg-stone-900 text-stone-400 border border-stone-800 hover:text-stone-200"
                  }`}
                >
                  {st}
                </button>
              ))}
              <label className="ml-2 flex items-center gap-1.5 text-stone-400">
                <span>Min Ex:</span>
                <input
                  type="number"
                  min={0}
                  step="any"
                  value={minSaleExalted}
                  onChange={(e) => setMinSaleExalted(e.target.value)}
                  className="w-16 rounded border border-stone-700 bg-stone-950 px-1.5 py-0.5 font-mono text-[11px] text-stone-100"
                />
              </label>
            </div>

            {(session?.sales.length ?? 0) > 0 && (
              <button
                onClick={handleClearSales}
                className="rounded border border-stone-700 bg-stone-900 px-2.5 py-1 text-[11px] text-stone-400 hover:border-rose-500/40 hover:text-rose-300 cursor-pointer"
              >
                Clear Log
              </button>
            )}
          </div>

          {stats && stats.tabBreakdown.length > 0 && (
            <div className="flex flex-wrap items-center gap-2 rounded-lg border border-stone-800 bg-stone-900/50 px-3 py-2 text-[11px]">
              <span className="font-medium text-stone-400">Sold by Tab:</span>
              {stats.tabBreakdown.map(([tabName, info]) => (
                <span
                  key={tabName}
                  className="rounded border border-stone-700 bg-stone-950 px-2 py-0.5 font-mono text-stone-200"
                >
                  {tabName}: {info.count} ({formatExAndDiv(info.exalted, divRate)})
                </span>
              ))}
            </div>
          )}

          {filteredSales.length === 0 ? (
            <div className="rounded-lg border border-stone-800 bg-stone-900/40 p-6 text-center text-xs text-stone-400">
              No incoming trade whispers match the current filter. Incoming whispers from{" "}
              <code className="text-stone-300">Client.txt</code> are logged silently here automatically.
            </div>
          ) : (
            <div className="overflow-x-auto rounded-lg border border-stone-800">
              <table className="w-full text-left text-xs">
                <thead className="border-b border-stone-800 bg-stone-900/80 text-[11px] uppercase tracking-wider text-stone-400">
                  <tr>
                    <th className="px-3 py-2">Time</th>
                    <th className="px-3 py-2">Buyer</th>
                    <th className="px-3 py-2">Item</th>
                    <th className="px-3 py-2">Stash</th>
                    <th className="px-3 py-2 text-right">Price</th>
                    <th className="px-3 py-2 text-right">Status</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-stone-800/70 bg-stone-950/40">
                  {filteredSales.map((sale) => (
                    <tr key={sale.id} className="hover:bg-stone-900/40">
                      <td className="px-3 py-2 font-mono text-[11px] text-stone-400">
                        {sale.receivedAt}
                      </td>
                      <td className="px-3 py-2 text-stone-200">{sale.buyer}</td>
                      <td className="px-3 py-2 font-medium text-stone-100">{sale.itemName}</td>
                      <td className="px-3 py-2 font-mono text-[11px] text-stone-400">
                        {sale.stashTab} ({sale.left},{sale.top})
                      </td>
                      <td className="px-3 py-2 text-right font-mono text-amber-300">
                        {sale.priceAmount
                          ? `${sale.priceAmount} ${sale.priceCurrency}`
                          : "—"}
                        {sale.exaltedValue != null && (
                          <div className="text-[10px] text-stone-400">
                            ≈ {formatExAndDiv(sale.exaltedValue, divRate)}
                          </div>
                        )}
                      </td>
                      <td className="px-3 py-2 text-right">
                        <div className="inline-flex items-center gap-1">
                          <button
                            onClick={() =>
                              handleSaleStatus(
                                sale.id,
                                sale.status === "sold" ? "pending" : "sold"
                              )
                            }
                            title="Mark as Sold"
                            className={`rounded border px-2 py-0.5 text-[10px] font-medium cursor-pointer ${
                              sale.status === "sold"
                                ? "border-emerald-500/60 bg-emerald-950/70 text-emerald-200"
                                : "border-stone-700 bg-stone-900 text-stone-400 hover:text-emerald-300"
                            }`}
                          >
                            <Check className="inline h-3 w-3" /> Sold
                          </button>
                          <button
                            onClick={() =>
                              handleSaleStatus(
                                sale.id,
                                sale.status === "dismissed" ? "pending" : "dismissed"
                              )
                            }
                            title="Dismiss"
                            className={`rounded border px-1.5 py-0.5 text-[10px] cursor-pointer ${
                              sale.status === "dismissed"
                                ? "border-stone-500 bg-stone-800 text-stone-200"
                                : "border-stone-700 bg-stone-900 text-stone-500 hover:text-stone-300"
                            }`}
                          >
                            <X className="inline h-3 w-3" />
                          </button>
                        </div>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
