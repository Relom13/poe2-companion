import { useEffect, useRef, useState } from "react";
import { api } from "../../../core/bridge/tauriBridge";
import { isRateLimitErrorMessage, scalePriceEstimateForStack } from "../utils/stashSync";
import {
  buildAutoPriceTradeRequest,
  buildBroadenedTradeRequest,
  buildPermutationProbeRequest,
  canAutoBroadenRequest,
  getBreakpointStatIds,
  getFilterPriorityMap,
  pickBetterProbeResponse,
  shouldRunPermutationProbe,
} from "../../price-checker/utils/valuationRequest";
import type {
  PriceEstimate,
  RateLimitSnapshot,
  StashValuationResponse,
  StashValuedItem,
} from "../../../core/types";

export interface StashQueueProgress {
  done: number;
  total: number;
  currentName: string;
  cooldownSecs: number;
  activeId: string | null;
}

interface UseStashQueueOptions {
  league: string;
  accountName?: string;
  result: StashValuationResponse | null;
  selectedTab: string;
  livePrices: Record<string, PriceEstimate>;
  onRateLimitUpdate?: (rl: RateLimitSnapshot) => void;
  onUpdateLivePrice: (listingId: string, estimate: PriceEstimate, isManual: boolean) => void;
}

export function useStashQueue({
  league,
  accountName,
  result,
  selectedTab,
  livePrices,
  onRateLimitUpdate,
  onUpdateLivePrice,
}: UseStashQueueOptions) {
  const [queueErrors, setQueueErrors] = useState<Record<string, string>>({});
  const [singlePricingId, setSinglePricingId] = useState<string | null>(null);
  const [queueRunning, setQueueRunning] = useState(false);
  const [queueProgress, setQueueProgress] = useState<StashQueueProgress>({
    done: 0,
    total: 0,
    currentName: "",
    cooldownSecs: 0,
    activeId: null,
  });
  const stopRef = useRef(false);

  // Reset queue state when a new scan result arrives
  useEffect(() => {
    setQueueErrors({});
    setSinglePricingId(null);
    stopRef.current = true;
    setQueueRunning(false);
    setQueueProgress({ done: 0, total: 0, currentName: "", cooldownSecs: 0, activeId: null });
  }, [result]);

  // Clear any previous row error automatically when a live/manual price arrives for that item
  useEffect(() => {
    const pricedIds = Object.keys(livePrices);
    if (pricedIds.length === 0) return;
    setQueueErrors((prev) => {
      let changed = false;
      const next = { ...prev };
      for (const id of pricedIds) {
        if (id in next) {
          delete next[id];
          changed = true;
        }
      }
      return changed ? next : prev;
    });
  }, [livePrices]);

  useEffect(() => {
    return () => {
      stopRef.current = true;
    };
  }, []);

  const sleepWithStop = async (ms: number) => {
    const step = 250;
    let remaining = ms;
    while (remaining > 0 && !stopRef.current) {
      await new Promise((r) => window.setTimeout(r, Math.min(step, remaining)));
      remaining -= step;
    }
  };

  const handleQuickPriceSingle = async (entry: StashValuedItem) => {
    if (queueRunning || singlePricingId) return;
    setSinglePricingId(entry.listingId);
    setQueueErrors((prev) => {
      const next = { ...prev };
      delete next[entry.listingId];
      return next;
    });
    try {
      const req = buildAutoPriceTradeRequest({
        item: entry.parsedItem,
        league,
        statusOption: "securable",
        excludeSellerAccount: accountName?.trim() || null,
      });
      let res = await api.searchTradePrice(req);
      onRateLimitUpdate?.(res.rateLimit);
      if (
        (res.total <= 1 ||
          !res.priceEstimate ||
          (res.priceEstimate.uniqueSellers ?? 0) <= 1) &&
        res.rateLimit.status !== "circuit_open" &&
        canAutoBroadenRequest(req)
      ) {
        const broadened = buildBroadenedTradeRequest(
          req,
          getBreakpointStatIds(entry.parsedItem),
          getFilterPriorityMap(entry.parsedItem)
        );
        if (JSON.stringify(broadened) !== JSON.stringify(req)) {
          res = await api.searchTradePrice(broadened);
          onRateLimitUpdate?.(res.rateLimit);
        }
      } else if (
        res.priceEstimate &&
        shouldRunPermutationProbe(entry.parsedItem, req, res)
      ) {
        const probeReq = buildPermutationProbeRequest(entry.parsedItem, req);
        if (probeReq) {
          try {
            const probeRes = await api.searchTradePrice(probeReq);
            onRateLimitUpdate?.(probeRes.rateLimit);
            res = pickBetterProbeResponse(res, probeRes);
          } catch {
            // Keep Pass 1 estimate cleanly if single-click Pass 2 hits a rate-limit window.
          }
        }
      }
      if (res.priceEstimate) {
        const scaled = scalePriceEstimateForStack(res.priceEstimate, entry.stackSize);
        onUpdateLivePrice(entry.listingId, scaled, true);
      } else {
        setQueueErrors((prev) => ({
          ...prev,
          [entry.listingId]: "No matching Instant Buyout listings",
        }));
      }
    } catch (err) {
      setQueueErrors((prev) => ({ ...prev, [entry.listingId]: String(err) }));
      api.getRateLimitStatus().then((rl) => onRateLimitUpdate?.(rl)).catch(() => {});
    } finally {
      setSinglePricingId(null);
    }
  };

  const handleRunQueue = async (mode: "all" | "flagged") => {
    if (!result || queueRunning) return;
    const scopeItems = result.items.filter((it) => {
      if (selectedTab !== "__ALL__" && it.stashName !== selectedTab) return false;
      if (livePrices[it.listingId]) return false;
      if (mode === "flagged") {
        return it.status === "highValueAlert" || it.status === "needsTradeCheck";
      }
      if (it.parsedItem.rarity === "currency" && it.status === "instantPriced") return false;
      return true;
    });

    if (scopeItems.length === 0) return;

    stopRef.current = false;
    setQueueRunning(true);
    let done = 0;

    for (const entry of scopeItems) {
      if (stopRef.current) break;

      setQueueProgress({
        done,
        total: scopeItems.length,
        currentName: entry.parsedItem.name,
        cooldownSecs: 0,
        activeId: entry.listingId,
      });

      const req = buildAutoPriceTradeRequest({
        item: entry.parsedItem,
        league,
        statusOption: "securable",
        excludeSellerAccount: accountName?.trim() || null,
      });

      let priced = false;
      for (let attempt = 0; attempt < 6 && !stopRef.current && !priced; attempt++) {
        try {
          let res = await api.searchTradePrice(req);
          onRateLimitUpdate?.(res.rateLimit);
          if (
            (res.total <= 1 ||
              !res.priceEstimate ||
              (res.priceEstimate.uniqueSellers ?? 0) <= 1) &&
            res.rateLimit.status !== "circuit_open" &&
            canAutoBroadenRequest(req)
          ) {
            const broadened = buildBroadenedTradeRequest(
              req,
              getBreakpointStatIds(entry.parsedItem),
              getFilterPriorityMap(entry.parsedItem)
            );
            if (JSON.stringify(broadened) !== JSON.stringify(req) && !stopRef.current) {
              await sleepWithStop(1200);
              if (!stopRef.current) {
                const broadRes = await api.searchTradePrice(broadened);
                onRateLimitUpdate?.(broadRes.rateLimit);
                res = broadRes;
              }
            }
          } else if (
            res.priceEstimate &&
            shouldRunPermutationProbe(entry.parsedItem, req, res)
          ) {
            const probeReq = buildPermutationProbeRequest(entry.parsedItem, req);
            if (probeReq && !stopRef.current) {
              await sleepWithStop(1200);
              if (!stopRef.current) {
                const probeRes = await api.searchTradePrice(probeReq);
                onRateLimitUpdate?.(probeRes.rateLimit);
                res = pickBetterProbeResponse(res, probeRes);
              }
            }
          }
          if (res.priceEstimate) {
            const scaled = scalePriceEstimateForStack(res.priceEstimate, entry.stackSize);
            onUpdateLivePrice(entry.listingId, scaled, false);
          } else {
            setQueueErrors((prev) => ({
              ...prev,
              [entry.listingId]: "No matching Instant Buyout listings",
            }));
          }
          priced = true;
        } catch (err) {
          const msg = String(err);
          if (isRateLimitErrorMessage(msg) && attempt < 5 && !stopRef.current) {
            const rl = await api.getRateLimitStatus().catch(() => null);
            if (rl) onRateLimitUpdate?.(rl);
            const waitMatch = msg.match(/wait\s+(\d+)\s*s/i);
            const parsedWait = waitMatch ? Number(waitMatch[1]) : 0;
            const waitSecs = Math.min(
              Math.max(rl?.waitSeconds ?? 0, parsedWait, msg.includes("429") ? 30 : 6) + 1,
              300
            );
            for (let s = waitSecs; s > 0 && !stopRef.current; s--) {
              setQueueProgress({
                done,
                total: scopeItems.length,
                currentName: entry.parsedItem.name,
                cooldownSecs: s,
                activeId: entry.listingId,
              });
              await sleepWithStop(1000);
            }
            setQueueProgress((prev) => ({ ...prev, cooldownSecs: 0 }));
          } else {
            setQueueErrors((prev) => ({ ...prev, [entry.listingId]: msg }));
            break;
          }
        }
      }

      done += 1;
      setQueueProgress((prev) => ({ ...prev, done }));

      if (done < scopeItems.length && !stopRef.current) {
        await sleepWithStop(2200);
      }
    }

    setQueueRunning(false);
    setQueueProgress((prev) => ({ ...prev, activeId: null, cooldownSecs: 0 }));
  };

  const handleStopQueue = () => {
    stopRef.current = true;
  };

  return {
    queueRunning,
    queueProgress,
    queueErrors,
    singlePricingId,
    handleQuickPriceSingle,
    handleRunQueue,
    handleStopQueue,
  };
}
