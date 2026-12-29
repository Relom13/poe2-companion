import { useEffect, useState } from "react";
import {
  ExternalLink,
  Scale,
  Search,
  ShoppingCart,
  Sparkles,
  TrendingDown,
} from "lucide-react";
import { api } from "../../../core/bridge/tauriBridge";
import type { ParsedItem, TradeSearchResponse } from "../../../core/types";

interface Props {
  item: ParsedItem;
  league: string;
  divineToExalted: number;
  estimatedCraftCostExalted: number;
  estimatedCraftCostLabel: string;
  targetGroupIds: string[];
  minTier?: number | null;
  craftContextLabel: string;
  isOneShot?: boolean;
  expectedAttempts?: number;
}

function formatExOrDiv(exalted: number, divRate: number): string {
  const abs = Math.abs(exalted);
  if (divRate > 0 && abs >= divRate) {
    const divs = abs / divRate;
    return `${divs >= 10 ? divs.toFixed(0) : divs.toFixed(1)} Divine`;
  }
  return `${abs >= 10 ? abs.toFixed(0) : abs.toFixed(1)} Exalted`;
}

export function CraftVsBuyCard({
  item,
  league,
  divineToExalted,
  estimatedCraftCostExalted,
  estimatedCraftCostLabel,
  targetGroupIds,
  minTier,
  craftContextLabel,
  isOneShot = false,
  expectedAttempts = 1,
}: Props) {
  const [baseCostEx, setBaseCostEx] = useState<string>("0");
  const [manualMarketEx, setManualMarketEx] = useState<string>("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [tradeResp, setTradeResp] = useState<TradeSearchResponse | null>(null);

  const targetKey = targetGroupIds.join(",");
  useEffect(() => {
    setTradeResp(null);
    setError(null);
  }, [item.id, league, targetKey, minTier]);

  const parsedBaseCost = Math.max(0, Number.parseFloat(baseCostEx) || 0);
  const canMultiplyBase = item.rarity === "normal" || item.rarity === "magic";
  const baseMultiplier = isOneShot && canMultiplyBase ? Math.max(1, expectedAttempts) : 1;
  const totalBaseCost = parsedBaseCost * baseMultiplier;
  const totalCraftCost = totalBaseCost + estimatedCraftCostExalted;

  const liveMarketEx = tradeResp?.priceEstimate?.recommendedExalted;
  const parsedManualMarket = Number.parseFloat(manualMarketEx);
  const effectiveMarketEx =
    Number.isFinite(parsedManualMarket) && parsedManualMarket > 0
      ? parsedManualMarket
      : liveMarketEx;

  const handleCheckMarket = async () => {
    setLoading(true);
    setError(null);
    try {
      const resp = await api.checkFinishedCraftMarket({
        item,
        league,
        targetGroupIds,
        minTier: minTier ?? null,
      });
      setTradeResp(resp);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  };

  let verdict: "craft" | "buy" | "even" | null = null;
  let diffEx = 0;
  let savingsPct = 0;
  if (effectiveMarketEx && effectiveMarketEx > 0 && totalCraftCost > 0) {
    diffEx = effectiveMarketEx - totalCraftCost;
    savingsPct = (diffEx / effectiveMarketEx) * 100;
    if (savingsPct >= 12) verdict = "craft";
    else if (savingsPct <= -12) verdict = "buy";
    else verdict = "even";
  }

  return (
    <div className="rounded-xl border border-indigo-500/30 bg-indigo-950/15 p-3.5 space-y-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <Scale className="h-4 w-4 text-indigo-300" />
          <div>
            <h4 className="text-xs font-bold uppercase tracking-wider text-indigo-200">
              Craft vs. Buy ROI Check
            </h4>
            <p className="text-[11px] text-stone-400">
              Compare <span className="text-stone-200">{craftContextLabel}</span> ({estimatedCraftCostLabel}
              {isOneShot && baseMultiplier > 1
                ? ` currency + ~${baseMultiplier.toFixed(1)}× base cost`
                : ""}
              ) against buying finished on Trade2.
            </p>
          </div>
        </div>

        <button
          onClick={handleCheckMarket}
          disabled={loading || targetGroupIds.length === 0}
          className="inline-flex items-center gap-1.5 rounded-lg border border-indigo-500/40 bg-indigo-950/60 px-2.5 py-1.5 text-xs font-medium text-indigo-200 hover:bg-indigo-900/60 disabled:opacity-45 cursor-pointer"
        >
          <Search className="h-3.5 w-3.5" />
          <span>{loading ? "Checking Trade2..." : "Check Finished Price"}</span>
        </button>
      </div>

      {/* Inputs for Base Cost & Optional Manual Override */}
      <div className="grid grid-cols-1 gap-2 sm:grid-cols-2 text-xs">
        <label className="flex items-center justify-between gap-2 rounded-lg border border-stone-800 bg-stone-950/70 px-2.5 py-1.5">
          <span className="text-[11px] text-stone-400">
            {isOneShot && baseMultiplier > 1
              ? `Cost per Base (×${baseMultiplier.toFixed(1)})`
              : "Your Base Cost (Exalted)"}
          </span>
          <input
            type="number"
            min={0}
            step={1}
            value={baseCostEx}
            onChange={(e) => setBaseCostEx(e.target.value)}
            className="w-24 rounded border border-stone-700 bg-stone-900 px-2 py-0.5 text-right font-mono text-xs text-stone-100 focus:border-indigo-500 focus:outline-none"
          />
        </label>

        <label className="flex items-center justify-between gap-2 rounded-lg border border-stone-800 bg-stone-950/70 px-2.5 py-1.5">
          <span className="text-[11px] text-stone-400">Finished Market Price (Ex)</span>
          <input
            type="number"
            min={0}
            step={5}
            placeholder={liveMarketEx ? String(Math.round(liveMarketEx)) : "Auto or type"}
            value={manualMarketEx}
            onChange={(e) => setManualMarketEx(e.target.value)}
            className="w-24 rounded border border-stone-700 bg-stone-900 px-2 py-0.5 text-right font-mono text-xs text-stone-100 placeholder:text-stone-500 focus:border-indigo-500 focus:outline-none"
          />
        </label>
      </div>

      {error && (
        <div className="rounded-lg border border-rose-500/40 bg-rose-950/40 px-2.5 py-1.5 text-[11px] text-rose-200">
          {error}
        </div>
      )}

      {/* Live Trade2 summary if fetched */}
      {tradeResp && (
        <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-stone-800 bg-stone-950/60 px-2.5 py-1.5 text-[11px]">
          <span className="text-stone-300">
            Trade2 Found:{" "}
            <strong className="font-mono text-amber-300">
              {tradeResp.priceEstimate?.recommendedLabel ?? `${tradeResp.total} listings (no estimate)`}
            </strong>{" "}
            <span className="text-stone-500">({tradeResp.total} total matches)</span>
          </span>
          {tradeResp.tradeUrl && (
            <button
              onClick={() => api.openOfficialTradeUrl(tradeResp.tradeUrl)}
              className="inline-flex items-center gap-1 text-indigo-300 hover:underline cursor-pointer"
            >
              <span>Open Trade2</span>
              <ExternalLink className="h-3 w-3" />
            </button>
          )}
        </div>
      )}

      {/* Verdict Banner */}
      {verdict && effectiveMarketEx && (
        <div
          className={`flex flex-wrap items-center justify-between gap-2 rounded-lg border px-3 py-2 text-xs ${
            verdict === "craft"
              ? "border-emerald-500/40 bg-emerald-950/35 text-emerald-200"
              : verdict === "buy"
              ? "border-rose-500/40 bg-rose-950/35 text-rose-200"
              : "border-amber-500/40 bg-amber-950/30 text-amber-200"
          }`}
        >
          <div className="flex items-center gap-2 font-bold">
            {verdict === "craft" ? (
              <>
                <Sparkles className="h-4 w-4 text-emerald-400" />
                <span>CRAFT IT — Saves ~{formatExOrDiv(diffEx, divineToExalted)} ({savingsPct.toFixed(0)}%)</span>
              </>
            ) : verdict === "buy" ? (
              <>
                <ShoppingCart className="h-4 w-4 text-rose-400" />
                <span>BUY FINISHED — Crafting costs ~{formatExOrDiv(-diffEx, divineToExalted)} more</span>
              </>
            ) : (
              <>
                <TrendingDown className="h-4 w-4 text-amber-400" />
                <span>BREAK-EVEN — Craft (~{formatExOrDiv(totalCraftCost, divineToExalted)}) ≈ Buy (~{formatExOrDiv(effectiveMarketEx, divineToExalted)})</span>
              </>
            )}
          </div>
          <span className="font-mono text-[11px] opacity-85">
            Total Craft: {formatExOrDiv(totalCraftCost, divineToExalted)} vs. Market: {formatExOrDiv(effectiveMarketEx, divineToExalted)}
          </span>
        </div>
      )}
    </div>
  );
}
