import { useEffect, useState } from "react";
import { Archive, Loader2, Search, ShieldCheck } from "lucide-react";
import {
  api,
  type OAuthStatus,
  type PrivateStashTab,
} from "../../../core/bridge/tauriBridge";
import type { RateLimitSnapshot } from "../../../core/types";

interface StashControlBarProps {
  league: string;
  accountInput: string;
  onAccountInputChange: (val: string) => void;
  maxItems: number;
  onMaxItemsChange: (val: number) => void;
  priceFilterMode: "all" | "999_divine" | "custom";
  onPriceFilterModeChange: (val: "all" | "999_divine" | "custom") => void;
  customPriceAmount: string;
  onCustomPriceAmountChange: (val: string) => void;
  customPriceCurrency: string;
  onCustomPriceCurrencyChange: (val: string) => void;
  minInput: string;
  onMinInputChange: (val: string) => void;
  minSellValueExalted: number;
  onMinSellValueChange: (val: number) => void;
  priceBasis: "quick" | "fair";
  onPriceBasisChange: (val: "quick" | "fair") => void;
  scanning: boolean;
  rateLimit: RateLimitSnapshot | null;
  onSubmit: (e: React.FormEvent) => void;
}

export function StashControlBar({
  league,
  accountInput,
  onAccountInputChange,
  maxItems,
  onMaxItemsChange,
  priceFilterMode,
  onPriceFilterModeChange,
  customPriceAmount,
  onCustomPriceAmountChange,
  customPriceCurrency,
  onCustomPriceCurrencyChange,
  minInput,
  onMinInputChange,
  minSellValueExalted,
  onMinSellValueChange,
  priceBasis,
  onPriceBasisChange,
  scanning,
  rateLimit,
  onSubmit,
}: StashControlBarProps) {
  const [oauthStatus, setOauthStatus] = useState<OAuthStatus | null>(null);
  const [oauthBusy, setOauthBusy] = useState(false);
  const [oauthError, setOauthError] = useState<string | null>(null);
  const [privateTabs, setPrivateTabs] = useState<PrivateStashTab[] | null>(null);

  useEffect(() => {
    let cancelled = false;
    api
      .getOAuthStatus()
      .then((status) => {
        if (!cancelled) setOauthStatus(status);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, []);

  const handleConnectOAuth = async () => {
    setOauthBusy(true);
    setOauthError(null);
    try {
      const next = await api.connectGggOauth();
      setOauthStatus(next);
    } catch (err) {
      setOauthError(String(err));
    } finally {
      setOauthBusy(false);
    }
  };

  const handleDisconnectOAuth = async () => {
    setOauthBusy(true);
    setOauthError(null);
    try {
      const next = await api.disconnectGggOauth();
      setOauthStatus(next);
      setPrivateTabs(null);
    } catch (err) {
      setOauthError(String(err));
    } finally {
      setOauthBusy(false);
    }
  };

  const handleListPrivateTabs = async () => {
    setOauthBusy(true);
    setOauthError(null);
    try {
      const tabs = await api.fetchOauthPrivateStashTabs(league);
      setPrivateTabs(tabs);
    } catch (err) {
      setOauthError(String(err));
    } finally {
      setOauthBusy(false);
    }
  };

  return (
    <div className="rounded-xl border border-stone-800 bg-stone-900/50 p-4 space-y-3">
      <div className="flex flex-wrap items-start justify-between gap-2">
        <div>
          <div className="flex items-center gap-2">
            <Archive className="h-4 w-4 text-amber-400" />
            <h2 className="text-base font-bold text-stone-100">
              Public Stash Valuator (Dump Tab Scanner)
            </h2>
            <span className="inline-flex items-center gap-1 rounded-full border border-emerald-500/30 bg-emerald-950/60 px-2 py-0.5 text-[10px] font-semibold text-emerald-300">
              <ShieldCheck className="h-2.5 w-2.5" /> Zero-Ban Public API
            </span>
          </div>
          <p className="mt-1 text-xs text-stone-400">
            Put loot in a <strong>Public</strong> stash tab (e.g. set tab price to{" "}
            <code className="text-amber-300">999 Divine</code> so nobody buys it), wait ~1 min for
            GGG to index it, then scan your account. Currency &amp; Uniques price in 0 extra
            queries; Chance bases, Exceptional bases, Vaal Jackpots, and Top Rares are flagged
            automatically.
          </p>
        </div>
      </div>

      <form onSubmit={onSubmit} className="flex flex-wrap items-end gap-2.5">
        <div className="min-w-[220px] flex-1">
          <label className="block text-[10px] font-semibold uppercase tracking-wider text-stone-400">
            PoE 2 Account Name (with #tag)
          </label>
          <input
            type="text"
            value={accountInput}
            onChange={(e) => onAccountInputChange(e.target.value)}
            placeholder="e.g. ExileName#1234"
            className="mt-1 w-full rounded-lg border border-stone-700 bg-stone-950 px-3 py-2 font-mono text-xs text-stone-100 focus:border-amber-500 focus:outline-none"
          />
        </div>

        <div>
          <label className="block text-[10px] font-semibold uppercase tracking-wider text-stone-400">
            Batch Limit
          </label>
          <select
            value={maxItems}
            onChange={(e) => onMaxItemsChange(Number(e.target.value))}
            className="mt-1 rounded-lg border border-stone-700 bg-stone-950 px-2.5 py-2 text-xs text-stone-200 focus:border-amber-500 focus:outline-none"
          >
            <option value={20}>Up to 20 items (2 fetches)</option>
            <option value={40}>Up to 40 items (4 fetches)</option>
            <option value={60}>Up to 60 items (6 fetches)</option>
            <option value={90}>Up to 90 items (9 fetches)</option>
            <option value={120}>Up to 120 items (Quad Tab · 12 fetches)</option>
          </select>
        </div>

        <div>
          <label
            className="block text-[10px] font-semibold uppercase tracking-wider text-stone-400"
            title="Filter GGG's Trade2 search to only items priced at an exact dump-tab buyout (e.g. 999 Divine) so other public tabs do not consume Batch Limit."
          >
            Dump Tab Price Filter
          </label>
          <div className="mt-1 flex items-center gap-1.5">
            <select
              value={priceFilterMode}
              onChange={(e) =>
                onPriceFilterModeChange(e.target.value as "all" | "999_divine" | "custom")
              }
              className="rounded-lg border border-stone-700 bg-stone-950 px-2.5 py-2 text-xs text-stone-200 focus:border-amber-500 focus:outline-none"
            >
              <option value="all">All Public Tabs</option>
              <option value="999_divine">999 Divine (Dump Tab)</option>
              <option value="custom">Custom Exact Price...</option>
            </select>
            {priceFilterMode === "custom" && (
              <>
                <input
                  type="number"
                  min={0.1}
                  step="any"
                  value={customPriceAmount}
                  onChange={(e) => onCustomPriceAmountChange(e.target.value)}
                  placeholder="999"
                  aria-label="Exact buyout amount"
                  className="w-20 rounded-lg border border-stone-700 bg-stone-950 px-2 py-2 font-mono text-xs text-amber-200 focus:border-amber-500 focus:outline-none"
                />
                <select
                  value={customPriceCurrency}
                  onChange={(e) => onCustomPriceCurrencyChange(e.target.value)}
                  aria-label="Exact buyout currency"
                  className="rounded-lg border border-stone-700 bg-stone-950 px-2 py-2 text-xs text-stone-200 focus:border-amber-500 focus:outline-none"
                >
                  <option value="divine">Divine</option>
                  <option value="exalted">Exalted</option>
                  <option value="chaos">Chaos</option>
                  <option value="mirror">Mirror</option>
                  <option value="annul">Annul</option>
                  <option value="alch">Alchemy</option>
                  <option value="regal">Regal</option>
                  <option value="vaal">Vaal</option>
                </select>
              </>
            )}
          </div>
        </div>

        <div>
          <label className="block text-[10px] font-semibold uppercase tracking-wider text-stone-400">
            Min Sell (Ex)
          </label>
          <input
            type="number"
            min={0}
            step="any"
            value={minInput}
            onChange={(e) => onMinInputChange(e.target.value)}
            onBlur={() => {
              const n = Number(minInput);
              if (Number.isFinite(n) && n >= 0) {
                onMinSellValueChange(n);
              } else {
                onMinInputChange(String(minSellValueExalted));
              }
            }}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                e.preventDefault();
                const n = Number(minInput);
                if (Number.isFinite(n) && n >= 0) {
                  onMinSellValueChange(n);
                }
              }
            }}
            title="Items valued below this Exalted threshold are marked Skip / Vendor and excluded from the stash total."
            className="mt-1 w-24 rounded-lg border border-stone-700 bg-stone-950 px-2.5 py-2 font-mono text-xs text-amber-200 focus:border-amber-500 focus:outline-none"
          />
        </div>

        <div>
          <label className="block text-[10px] font-semibold uppercase tracking-wider text-stone-400">
            Price Basis
          </label>
          <div
            title="Use Quick Sell (~10-15% below floor for fast Instant Buyout sales) or Fair Market (P25) for totals, vendor filtering, and Overlay Pick List"
            className="mt-1 inline-flex rounded-lg border border-stone-700 bg-stone-950 p-0.5 text-[11px]"
          >
            <button
              type="button"
              onClick={() => onPriceBasisChange("quick")}
              className={`rounded-md px-2.5 py-1.5 font-semibold transition-colors cursor-pointer ${
                priceBasis === "quick"
                  ? "bg-emerald-500/25 text-emerald-200 border border-emerald-500/40"
                  : "text-stone-400 hover:text-stone-200 border border-transparent"
              }`}
            >
              ⚡ Quick Sell
            </button>
            <button
              type="button"
              onClick={() => onPriceBasisChange("fair")}
              className={`rounded-md px-2.5 py-1.5 font-semibold transition-colors cursor-pointer ${
                priceBasis === "fair"
                  ? "bg-amber-500/20 text-amber-200 border border-amber-500/40"
                  : "text-stone-400 hover:text-stone-200 border border-transparent"
              }`}
            >
              Fair Market
            </button>
          </div>
        </div>

        <button
          type="submit"
          disabled={scanning || !accountInput.trim() || rateLimit?.status === "circuit_open"}
          className="inline-flex items-center gap-2 rounded-lg bg-amber-500 px-4 py-2 text-xs font-bold text-stone-950 hover:bg-amber-400 disabled:opacity-50 transition-colors cursor-pointer"
        >
          {scanning ? (
            <Loader2 className="h-3.5 w-3.5 animate-spin" />
          ) : (
            <Search className="h-3.5 w-3.5" />
          )}
          <span>{scanning ? `Scanning ${league}...` : `Scan Public Stash (${league})`}</span>
        </button>
      </form>

      {/* Compact GGG OAuth 2.1 Private Stash Strip */}
      <div className="border-t border-stone-800/80 pt-2.5 space-y-2">
        <div className="flex flex-wrap items-center justify-between gap-2 text-[11px]">
          <div className="flex flex-wrap items-center gap-2 text-stone-400">
            <span className="font-semibold text-stone-300">GGG OAuth 2.1 Private Stash</span>
            {oauthStatus?.connected ? (
              <span className="rounded-full border border-emerald-500/35 bg-emerald-950/50 px-2 py-0.5 text-[10px] font-medium text-emerald-300">
                Connected{oauthStatus.accountName ? `: ${oauthStatus.accountName}` : ""}
              </span>
            ) : oauthStatus?.hasClientId ? (
              <span className="text-[10px] text-stone-500">
                Optional official OAuth login (no POESESSID)
              </span>
            ) : (
              <span className="text-[10px] text-stone-500">
                Configure an OAuth Client ID in Settings to list private tabs.
              </span>
            )}
          </div>

          {oauthStatus?.hasClientId && (
            <div className="flex flex-wrap items-center gap-1.5">
              {oauthStatus.connected ? (
                <>
                  <button
                    type="button"
                    onClick={handleListPrivateTabs}
                    disabled={oauthBusy}
                    className="inline-flex items-center gap-1 rounded-md border border-sky-500/40 bg-sky-950/40 px-2.5 py-1 text-[10px] font-semibold text-sky-200 hover:bg-sky-900/40 disabled:opacity-50 cursor-pointer"
                  >
                    {oauthBusy && <Loader2 className="h-2.5 w-2.5 animate-spin" />}
                    <span>List Private Tabs</span>
                  </button>
                  <button
                    type="button"
                    onClick={handleDisconnectOAuth}
                    disabled={oauthBusy}
                    className="rounded-md border border-stone-700 bg-stone-900 px-2 py-1 text-[10px] text-stone-300 hover:border-rose-500/40 hover:text-rose-200 disabled:opacity-50 cursor-pointer"
                  >
                    Disconnect
                  </button>
                </>
              ) : (
                <button
                  type="button"
                  onClick={handleConnectOAuth}
                  disabled={oauthBusy}
                  className="inline-flex items-center gap-1 rounded-md border border-emerald-500/40 bg-emerald-950/40 px-2.5 py-1 text-[10px] font-semibold text-emerald-200 hover:bg-emerald-900/40 disabled:opacity-50 cursor-pointer"
                >
                  {oauthBusy && <Loader2 className="h-2.5 w-2.5 animate-spin" />}
                  <span>Connect GGG OAuth</span>
                </button>
              )}
            </div>
          )}
        </div>

        {oauthError && (
          <p className="text-[10px] text-rose-300">{oauthError}</p>
        )}

        {privateTabs && (
          <div className="flex flex-wrap gap-1.5">
            {privateTabs.length === 0 ? (
              <span className="text-[10px] text-stone-500">
                No private stash tabs returned for {league}.
              </span>
            ) : (
              privateTabs.map((tab) => (
                <span
                  key={tab.id}
                  className="rounded-md border border-stone-700/80 bg-stone-950/70 px-2 py-0.5 text-[10px] text-stone-300"
                >
                  <span className="font-medium text-stone-100">{tab.name}</span>
                  <span className="ml-1 text-stone-500">({tab.tabType})</span>
                  {typeof tab.itemsCount === "number" && (
                    <span className="ml-1 font-mono text-amber-300">{tab.itemsCount}</span>
                  )}
                </span>
              ))
            )}
          </div>
        )}
      </div>
    </div>
  );
}
