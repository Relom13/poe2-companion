import { useCallback, useEffect, useMemo, useState } from "react";
import { ArrowLeftRight, Coins, RefreshCw, Search } from "lucide-react";
import { api } from "../../core/bridge/tauriBridge";
import type { CurrencyRates, EconomySnapshotView } from "../../core/types";

interface Props {
  league: string;
  currencyRates: CurrencyRates | null;
  onRefreshRates: () => Promise<void>;
}

const BASE_CURRENCIES = [
  { id: "divine", label: "Divine Orb" },
  { id: "exalted", label: "Exalted Orb" },
  { id: "chaos", label: "Chaos Orb" },
  { id: "annul", label: "Orb of Annulment" },
  { id: "vaal", label: "Vaal Orb" },
  { id: "chance", label: "Orb of Chance" },
  { id: "gcp", label: "Gemcutter's Prism" },
  { id: "artificer", label: "Artificer's Orb" },
  { id: "alchemy", label: "Orb of Alchemy" },
  { id: "regal", label: "Regal Orb" },
  { id: "mirror", label: "Mirror of Kalandra" },
] as const;

type BaseCurrencyId = (typeof BASE_CURRENCIES)[number]["id"];

function rateToExalted(rates: CurrencyRates, id: BaseCurrencyId): number {
  switch (id) {
    case "exalted":
      return 1;
    case "divine":
      return rates.divineToExalted;
    case "chaos":
      return rates.chaosToExalted;
    case "annul":
      return rates.annulToExalted ?? 8;
    case "vaal":
      return rates.vaalToExalted;
    case "chance":
      return rates.chanceToExalted;
    case "gcp":
      return rates.gcpToExalted ?? 2;
    case "artificer":
      return rates.artificerToExalted ?? 0.4;
    case "alchemy":
      return rates.alchemyToExalted;
    case "regal":
      return rates.regalToExalted;
    case "mirror":
      return rates.mirrorToExalted ?? rates.divineToExalted * 800;
  }
}

export function EconomyTab({ league, currencyRates, onRefreshRates }: Props) {
  const [snapshot, setSnapshot] = useState<EconomySnapshotView | null>(null);
  const [loading, setLoading] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const [category, setCategory] = useState<string>("All");
  const [search, setSearch] = useState<string>("");

  const [convAmount, setConvAmount] = useState<string>("1");
  const [fromCurrency, setFromCurrency] = useState<BaseCurrencyId>("divine");
  const [toCurrency, setToCurrency] = useState<BaseCurrencyId>("exalted");

  const loadSnapshot = useCallback(
    async (force = false) => {
      setLoading(true);
      setErrorMsg(null);
      try {
        const res = await api.getEconomySnapshot(league, force);
        setSnapshot(res);
        if (force) {
          await onRefreshRates();
        }
      } catch (err) {
        setErrorMsg(String(err));
      } finally {
        setLoading(false);
      }
    },
    [league, onRefreshRates]
  );

  useEffect(() => {
    loadSnapshot(false);
  }, [loadSnapshot]);

  const activeRates = snapshot?.rates ?? currencyRates;
  const divRate = activeRates?.divineToExalted ?? 100;

  const convertedValue = useMemo(() => {
    if (!activeRates) return null;
    const amt = Number.parseFloat(convAmount);
    if (!Number.isFinite(amt) || amt < 0) return null;
    const fromEx = rateToExalted(activeRates, fromCurrency);
    const toEx = rateToExalted(activeRates, toCurrency);
    if (toEx <= 0) return null;
    return (amt * fromEx) / toEx;
  }, [activeRates, convAmount, fromCurrency, toCurrency]);

  const categories = useMemo(() => {
    const set = new Set<string>();
    for (const item of snapshot?.items ?? []) {
      set.add(item.category);
    }
    return ["All", ...Array.from(set).sort()];
  }, [snapshot]);

  const filteredItems = useMemo(() => {
    const q = search.trim().toLowerCase();
    return (snapshot?.items ?? [])
      .filter((item) => {
        if (category !== "All" && item.category !== category) return false;
        if (q && !item.name.toLowerCase().includes(q) && !item.category.toLowerCase().includes(q)) {
          return false;
        }
        return true;
      })
      .slice(0, 250);
  }, [snapshot, category, search]);

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="flex items-center gap-2 text-base font-semibold text-stone-100">
            <Coins className="h-4 w-4 text-amber-400" />
            <span>League Economy ({league})</span>
          </h2>
          <p className="text-xs text-stone-400">
            Public <code className="text-stone-300">poe2scout</code> market snapshot — zero GGG Trade API calls.
            {snapshot?.updatedAt && (
              <span className="ml-2 font-mono text-stone-500">
                Updated {new Date(snapshot.updatedAt).toLocaleTimeString()}
              </span>
            )}
          </p>
        </div>

        <button
          onClick={() => loadSnapshot(true)}
          disabled={loading}
          className="flex items-center gap-1.5 rounded border border-amber-500/40 bg-amber-950/40 px-3 py-1.5 text-xs font-medium text-amber-200 hover:bg-amber-900/50 disabled:opacity-50 cursor-pointer"
        >
          <RefreshCw className={`h-3.5 w-3.5 ${loading ? "animate-spin" : ""}`} />
          <span>{loading ? "Syncing..." : "Refresh Market"}</span>
        </button>
      </div>

      {errorMsg && (
        <div className="rounded-lg border border-rose-500/40 bg-rose-950/50 px-3.5 py-2 text-xs text-rose-200">
          {errorMsg}
        </div>
      )}

      {/* Key Ratios Strip */}
      {activeRates && (
        <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-3 lg:grid-cols-6">
          {[
            { name: "Divine Orb", val: activeRates.divineToExalted },
            { name: "Chaos Orb", val: activeRates.chaosToExalted },
            { name: "Orb of Annulment", val: activeRates.annulToExalted ?? 8 },
            { name: "Vaal Orb", val: activeRates.vaalToExalted },
            { name: "Orb of Chance", val: activeRates.chanceToExalted },
            {
              name: "Mirror of Kalandra",
              val: activeRates.mirrorToExalted ?? activeRates.divineToExalted * 800,
            },
          ].map((c) => (
            <div
              key={c.name}
              className="rounded-lg border border-stone-800 bg-stone-900/60 px-3 py-2"
            >
              <div className="truncate text-[11px] text-stone-400">{c.name}</div>
              <div className="mt-0.5 font-mono text-sm font-semibold text-amber-300">
                {c.val >= 100
                  ? `${Math.round(c.val).toLocaleString()} ex`
                  : `${c.val.toFixed(2)} ex`}
              </div>
              {c.name !== "Divine Orb" && divRate > 0 && c.val >= divRate * 0.5 && (
                <div className="font-mono text-[10px] text-stone-500">
                  {(c.val / divRate).toFixed(1)} div
                </div>
              )}
            </div>
          ))}
        </div>
      )}

      {/* Quick Currency Converter */}
      {activeRates && (
        <div className="rounded-lg border border-stone-800 bg-stone-900/50 p-3.5">
          <div className="mb-2 text-xs font-medium text-stone-200">Quick Currency Converter</div>
          <div className="flex flex-wrap items-center gap-2 text-xs">
            <input
              type="number"
              min={0}
              step="any"
              value={convAmount}
              onChange={(e) => setConvAmount(e.target.value)}
              className="w-24 rounded border border-stone-700 bg-stone-950 px-2.5 py-1.5 font-mono text-stone-100"
            />
            <select
              value={fromCurrency}
              onChange={(e) => setFromCurrency(e.target.value as BaseCurrencyId)}
              className="rounded border border-stone-700 bg-stone-950 px-2.5 py-1.5 text-stone-200"
            >
              {BASE_CURRENCIES.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.label}
                </option>
              ))}
            </select>

            <button
              onClick={() => {
                setFromCurrency(toCurrency);
                setToCurrency(fromCurrency);
              }}
              title="Swap currencies"
              className="rounded border border-stone-700 bg-stone-800 p-1.5 text-stone-300 hover:border-amber-500/40 cursor-pointer"
            >
              <ArrowLeftRight className="h-3.5 w-3.5" />
            </button>

            <select
              value={toCurrency}
              onChange={(e) => setToCurrency(e.target.value as BaseCurrencyId)}
              className="rounded border border-stone-700 bg-stone-950 px-2.5 py-1.5 text-stone-200"
            >
              {BASE_CURRENCIES.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.label}
                </option>
              ))}
            </select>

            <div className="ml-2 rounded border border-amber-500/30 bg-amber-950/30 px-3 py-1.5 font-mono text-sm font-semibold text-amber-200">
              ={" "}
              {convertedValue != null
                ? convertedValue >= 100
                  ? convertedValue.toLocaleString(undefined, { maximumFractionDigits: 1 })
                  : convertedValue.toFixed(3)
                : "—"}
            </div>
          </div>
        </div>
      )}

      {/* Search & Category Filter */}
      <div className="space-y-2">
        <div className="flex flex-wrap items-center gap-2">
          <div className="relative flex-1 min-w-[200px]">
            <Search className="pointer-events-none absolute left-2.5 top-2 h-3.5 w-3.5 text-stone-500" />
            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Filter items (e.g. Omen, Essence, Soul Core, Headhunter...)"
              className="w-full rounded border border-stone-700 bg-stone-950 py-1.5 pl-8 pr-3 text-xs text-stone-100 placeholder:text-stone-500"
            />
          </div>
          <span className="font-mono text-[11px] text-stone-400">
            Showing {filteredItems.length} of {snapshot?.items.length ?? 0}
          </span>
        </div>

        <div className="flex flex-wrap gap-1.5">
          {categories.map((cat) => (
            <button
              key={cat}
              onClick={() => setCategory(cat)}
              className={`rounded px-2.5 py-1 text-[11px] cursor-pointer ${
                category === cat
                  ? "bg-amber-500/20 text-amber-200 border border-amber-500/40"
                  : "bg-stone-900 text-stone-400 border border-stone-800 hover:text-stone-200"
              }`}
            >
              {cat}
            </button>
          ))}
        </div>
      </div>

      {/* Market Table */}
      {filteredItems.length === 0 ? (
        <div className="rounded-lg border border-stone-800 bg-stone-900/40 p-6 text-center text-xs text-stone-400">
          {loading
            ? "Loading league market prices..."
            : "No market items cached yet. Click Refresh Market to fetch public poe2scout prices."}
        </div>
      ) : (
        <div className="overflow-x-auto rounded-lg border border-stone-800">
          <table className="w-full text-left text-xs">
            <thead className="border-b border-stone-800 bg-stone-900/80 text-[11px] uppercase tracking-wider text-stone-400">
              <tr>
                <th className="px-3 py-2">Item</th>
                <th className="px-3 py-2">Category</th>
                <th className="px-3 py-2 text-right">Exalted</th>
                <th className="px-3 py-2 text-right">Divine</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-stone-800/70 bg-stone-950/40">
              {filteredItems.map((item) => {
                const divVal = divRate > 0 ? item.exaltedValue / divRate : 0;
                return (
                  <tr
                    key={`${item.category}-${item.name}`}
                    className="hover:bg-stone-900/40"
                  >
                    <td className="px-3 py-1.5 font-medium text-stone-100">{item.name}</td>
                    <td className="px-3 py-1.5 text-[11px] text-stone-400">{item.category}</td>
                    <td className="px-3 py-1.5 text-right font-mono text-amber-300">
                      {item.exaltedValue >= 100
                        ? Math.round(item.exaltedValue).toLocaleString()
                        : item.exaltedValue.toFixed(2)}{" "}
                      ex
                    </td>
                    <td className="px-3 py-1.5 text-right font-mono text-stone-300">
                      {divVal >= 0.05 ? `${divVal.toFixed(2)} div` : "—"}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
