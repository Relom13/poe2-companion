import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api } from "../bridge/tauriBridge";
import {
  applyCraftPresetAction,
  buildAutoPriceTradeRequest,
  buildBroadenedTradeRequest,
  buildFinishedPolishAutoPriceRequest,
  buildPermutationProbeRequest,
  buildSelectionsForPreset,
  buildTradeSearchRequest,
  canAutoBroadenRequest,
  getBreakpointStatIds,
  getFilterPriorityMap,
  initSmartToggles,
  pickBetterProbeResponse,
  shouldRunPermutationProbe,
  type FilterPresetMode,
  type SmartToggleState,
} from "../../features/price-checker/utils/valuationRequest";
import type { SearchParamMode } from "../../features/price-checker/utils/searchParamsSummary";
import { formatExaltedEquivalent } from "../../features/stash-valuator/utils/stashSync";
import type {
  CorruptedJackpotInspection,
  EconomyPriceHint,
  FilterSelection,
  ParsedItem,
  PolishRoiComparison,
  PriceEstimate,
  RateLimitSnapshot,
  TradeSearchRequest,
  TradeSearchResponse,
  TradeStatusOption,
} from "../types";

const EMPTY_TOGGLES: SmartToggleState = {
  useCategorySearch: false,
  rarityFilter: null,
  corruptedFilter: null,
  useMinIlvl: false,
  minIlvlValue: null,
  useMinQuality: false,
  useMinSockets: false,
  useMinDps: false,
  use20qDps: false,
  useFinishedPolishStats: false,
  useMinDefence: false,
  useMinSpirit: false,
  usePseudoRes: false,
  usePseudoFlatAttackDmg: false,
  usePseudoAttr: false,
};

export interface UseTradePricingOptions {
  item: ParsedItem | null;
  league: string | null | undefined;
  defaultStatusOption?: TradeStatusOption;
  onRateLimitUpdate?: (rl: RateLimitSnapshot) => void;
  onError?: (message: string | null) => void;
  onValued?: (
    item: ParsedItem,
    priceEstimate: PriceEstimate,
    source: "auto" | "custom"
  ) => void;
  onCraftPresetApplied?: (action: string) => void;
}

export function useTradePricing({
  item,
  league,
  defaultStatusOption = "securable",
  onRateLimitUpdate,
  onError,
  onValued,
  onCraftPresetApplied,
}: UseTradePricingOptions) {
  const [selections, setSelections] = useState<Record<string, FilterSelection>>({});
  const [presetMode, setPresetMode] = useState<FilterPresetMode>("smart");
  const [toggles, setToggles] = useState<SmartToggleState>(EMPTY_TOGGLES);
  const [statusOption, setStatusOption] =
    useState<TradeStatusOption>(defaultStatusOption);
  const [lastSearchRequest, setLastSearchRequest] =
    useState<TradeSearchRequest | null>(null);
  const [lastSearchMode, setLastSearchMode] = useState<SearchParamMode | null>(
    null
  );
  const [tradeResult, setTradeResult] = useState<TradeSearchResponse | null>(null);
  const [economyHint, setEconomyHint] = useState<EconomyPriceHint | null>(null);
  const [jackpotInspection, setJackpotInspection] =
    useState<CorruptedJackpotInspection | null>(null);
  const [searching, setSearching] = useState(false);
  const [broadening, setBroadening] = useState(false);
  const [inspectingJackpots, setInspectingJackpots] = useState(false);
  const [polishRoi, setPolishRoi] = useState<PolishRoiComparison | null>(null);
  const [checkingPolishRoi, setCheckingPolishRoi] = useState(false);
  const requestGenRef = useRef(0);

  useEffect(() => {
    let cancelled = false;
    setEconomyHint(null);

    if (!item || !league) {
      return () => {
        cancelled = true;
      };
    }

    const cls = item.itemClass.toLowerCase();
    const isEconomyEligible =
      item.rarity === "currency" ||
      item.rarity === "gem" ||
      item.rarity === "unique" ||
      cls.includes("currency") ||
      cls.includes("rune") ||
      cls.includes("omen") ||
      cls.includes("essence") ||
      cls.includes("pinnacle") ||
      cls.includes("fragment") ||
      cls.includes("delirium") ||
      cls.includes("distilled") ||
      cls.includes("soul core") ||
      cls.includes("catalyst") ||
      cls.includes("breach") ||
      (item.rarity === "normal" &&
        item.modifiers.length === 0 &&
        !item.valuation?.basePotential &&
        item.itemClass !== "Waystones" &&
        item.itemClass !== "Tablets");

    if (isEconomyEligible) {
      api
        .lookupEconomyPrice({
          league,
          itemName: item.name,
          baseType: item.baseType,
        })
        .then((hint) => {
          if (!cancelled) {
            setEconomyHint(hint);
          }
        })
        .catch(() => {
          // Silently ignore economy hint lookup errors.
        });
    }

    return () => {
      cancelled = true;
    };
  }, [item, league]);

  const resetForItem = useCallback((next: ParsedItem) => {
    requestGenRef.current += 1;
    setPresetMode("smart");
    setSelections(buildSelectionsForPreset(next, "smart"));
    setToggles(initSmartToggles(next));
    setTradeResult(null);
    setLastSearchRequest(null);
    setLastSearchMode(null);
    setJackpotInspection(null);
    setPolishRoi(null);
    setSearching(false);
    setBroadening(false);
    setInspectingJackpots(false);
    setCheckingPolishRoi(false);
  }, []);

  const modPlanMap = useMemo(
    () =>
      new Map(
        (item?.valuation?.smartFilters.modifierPlans ?? []).map((p) => [p.modId, p])
      ),
    [item]
  );

  const selectedFilterCount = useMemo(
    () =>
      item
        ? item.modifiers.filter((m) => selections[m.id]?.enabled && m.tradeStatId).length
        : 0,
    [item, selections]
  );

  const setAllMatchedFilters = useCallback(
    (enabled: boolean) => {
      if (!item) return;
      setSelections((prev) => {
        const next = { ...prev };
        for (const m of item.modifiers) {
          if (m.tradeStatId) {
            next[m.id] = { ...(next[m.id] ?? { min: "" }), enabled };
          }
        }
        return next;
      });
    },
    [item]
  );

  const handleApplyPreset = useCallback(
    (nextPreset: FilterPresetMode) => {
      if (!item) return;
      setPresetMode(nextPreset);
      setSelections(buildSelectionsForPreset(item, nextPreset));
      if (nextPreset === "base") {
        setToggles((prev) => ({
          ...prev,
          useMinDps: false,
          useFinishedPolishStats: false,
          useMinDefence: false,
          useMinSpirit: false,
          usePseudoRes: false,
          usePseudoFlatAttackDmg: false,
          usePseudoAttr: false,
        }));
      } else if (nextPreset === "smart") {
        setToggles(initSmartToggles(item));
      }
    },
    [item]
  );

  const handleApplyCraftPreset = useCallback(
    (action: string) => {
      if (!item) return;
      const next = applyCraftPresetAction(item, toggles, selections, action);
      setToggles(next.toggles);
      setSelections(next.selections);
      onCraftPresetApplied?.(action);
    },
    [item, toggles, selections, onCraftPresetApplied]
  );

  const handleAutoPrice = useCallback(async () => {
    if (!item || !league) return;
    const gen = ++requestGenRef.current;
    setSearching(true);
    onError?.(null);
    try {
      const req = buildAutoPriceTradeRequest({
        item,
        league,
        statusOption,
      });
      setLastSearchRequest(req);
      setLastSearchMode("auto");
      let res = await api.searchTradePrice(req);
      if (gen !== requestGenRef.current) return;
      let latestRateLimit = res.rateLimit;
      let ranBroaden = false;
      if (
        (res.total <= 1 || !res.priceEstimate) &&
        res.rateLimit.status !== "circuit_open" &&
        canAutoBroadenRequest(req)
      ) {
        const broadened = buildBroadenedTradeRequest(
          req,
          getBreakpointStatIds(item),
          getFilterPriorityMap(item)
        );
        if (JSON.stringify(broadened) !== JSON.stringify(req)) {
          ranBroaden = true;
          setLastSearchRequest(broadened);
          const broadRes = await api.searchTradePrice(broadened);
          if (gen !== requestGenRef.current) return;
          latestRateLimit = broadRes.rateLimit;
          res = {
            ...broadRes,
            simplificationNote:
              broadRes.simplificationNote ??
              "Auto-broadened secondary rolls (0–1 exact matches)",
          };
        }
      }
      if (!ranBroaden && shouldRunPermutationProbe(item, req, res)) {
        const probeReq = buildPermutationProbeRequest(item, req);
        if (probeReq) {
          try {
            const probeRes = await api.searchTradePrice(probeReq);
            if (gen !== requestGenRef.current) return;
            latestRateLimit = probeRes.rateLimit;
            const chosen = pickBetterProbeResponse(res, probeRes);
            if (chosen !== res) {
              setLastSearchRequest(probeReq);
              res = chosen;
            }
          } catch {
            // Keep Pass 1 estimate cleanly if Pass 2 hits a rate-limit window.
          }
        }
      }
      if (gen !== requestGenRef.current) return;
      setTradeResult(res);
      onRateLimitUpdate?.(latestRateLimit);
      if (res.priceEstimate) {
        onValued?.(item, res.priceEstimate, "auto");
      }
    } catch (err) {
      if (gen !== requestGenRef.current) return;
      onError?.(String(err));
      api
        .getRateLimitStatus()
        .then((rl) => {
          if (gen === requestGenRef.current) onRateLimitUpdate?.(rl);
        })
        .catch(() => {});
    } finally {
      if (gen === requestGenRef.current) {
        setSearching(false);
      }
    }
  }, [item, league, statusOption, onError, onRateLimitUpdate, onValued]);

  const handleSearchTrade = useCallback(async () => {
    if (!item || !league) return;
    const gen = ++requestGenRef.current;
    setSearching(true);
    onError?.(null);
    try {
      const req = buildTradeSearchRequest({
        item,
        league,
        statusOption,
        selections,
        toggles,
      });
      setLastSearchRequest(req);
      setLastSearchMode("custom");
      const res = await api.searchTradePrice(req);
      if (gen !== requestGenRef.current) return;
      setTradeResult(res);
      onRateLimitUpdate?.(res.rateLimit);
      if (res.priceEstimate) {
        onValued?.(item, res.priceEstimate, "custom");
      }
    } catch (err) {
      if (gen !== requestGenRef.current) return;
      onError?.(String(err));
      api
        .getRateLimitStatus()
        .then((rl) => {
          if (gen === requestGenRef.current) onRateLimitUpdate?.(rl);
        })
        .catch(() => {});
    } finally {
      if (gen === requestGenRef.current) {
        setSearching(false);
      }
    }
  }, [
    item,
    league,
    statusOption,
    selections,
    toggles,
    onError,
    onRateLimitUpdate,
    onValued,
  ]);

  const handleBroadenSearch = useCallback(async () => {
    if (!lastSearchRequest) return;
    const gen = ++requestGenRef.current;
    setBroadening(true);
    onError?.(null);
    try {
      const broadened = buildBroadenedTradeRequest(
        lastSearchRequest,
        getBreakpointStatIds(item),
        getFilterPriorityMap(item)
      );
      setLastSearchRequest(broadened);
      setLastSearchMode("broaden");
      const res = await api.searchTradePrice(broadened);
      if (gen !== requestGenRef.current) return;
      setTradeResult(res);
      onRateLimitUpdate?.(res.rateLimit);
      if (item && res.priceEstimate) {
        onValued?.(item, res.priceEstimate, "custom");
      }
    } catch (err) {
      if (gen !== requestGenRef.current) return;
      onError?.(String(err));
      api
        .getRateLimitStatus()
        .then((rl) => {
          if (gen === requestGenRef.current) onRateLimitUpdate?.(rl);
        })
        .catch(() => {});
    } finally {
      if (gen === requestGenRef.current) {
        setBroadening(false);
      }
    }
  }, [lastSearchRequest, item, onError, onRateLimitUpdate, onValued]);

  const handleInspectCorruptedJackpots = useCallback(async () => {
    if (!item || !league) return;
    const gen = ++requestGenRef.current;
    setInspectingJackpots(true);
    onError?.(null);
    try {
      const res = await api.inspectCorruptedJackpots({
        league,
        itemName: item.name,
        itemClass: item.itemClass,
        baseType: item.baseType,
        statusOption,
      });
      if (gen !== requestGenRef.current) return;
      setJackpotInspection(res);
      api
        .getRateLimitStatus()
        .then((rl) => {
          if (gen === requestGenRef.current) onRateLimitUpdate?.(rl);
        })
        .catch(() => {});
    } catch (err) {
      if (gen !== requestGenRef.current) return;
      onError?.(String(err));
      api
        .getRateLimitStatus()
        .then((rl) => {
          if (gen === requestGenRef.current) onRateLimitUpdate?.(rl);
        })
        .catch(() => {});
    } finally {
      if (gen === requestGenRef.current) {
        setInspectingJackpots(false);
      }
    }
  }, [item, league, statusOption, onError, onRateLimitUpdate]);

  const handleComparePolishRoi = useCallback(async () => {
    if (!item || !league || !item.valuation?.craftPotential?.finishedProjection) {
      return;
    }
    const finishSig = item.valuation.craftPotential.signals.find(
      (s) => s.kind === "finishBeforeSelling"
    );
    const polishCostEx = finishSig?.estimatedCostExalted ?? 1.8;
    const polishCostLabel =
      finishSig?.estimatedCostLabel ?? `${polishCostEx.toFixed(1)} Exalted`;

    const baseReq = buildAutoPriceTradeRequest({ item, league, statusOption });
    const finReq = buildFinishedPolishAutoPriceRequest({
      item,
      league,
      statusOption,
    });
    if (!finReq) return;

    const gen = ++requestGenRef.current;
    setCheckingPolishRoi(true);
    onError?.(null);
    try {
      const canReuseBase =
        tradeResult !== null &&
        lastSearchRequest !== null &&
        JSON.stringify(lastSearchRequest) === JSON.stringify(baseReq);
      let executedBaseReq = baseReq;
      let executedFinReq = finReq;
      let baseRes = canReuseBase
        ? tradeResult
        : await api.searchTradePrice(baseReq);
      if (gen !== requestGenRef.current) return;
      if (!canReuseBase) {
        onRateLimitUpdate?.(baseRes.rateLimit);
      }
      if (
        (baseRes.total <= 1 || !baseRes.priceEstimate) &&
        canAutoBroadenRequest(baseReq) &&
        baseRes.rateLimit.status !== "circuit_open"
      ) {
        const broadenedBase = buildBroadenedTradeRequest(
          baseReq,
          getBreakpointStatIds(item),
          getFilterPriorityMap(item)
        );
        if (JSON.stringify(broadenedBase) !== JSON.stringify(baseReq)) {
          executedBaseReq = broadenedBase;
          baseRes = await api.searchTradePrice(broadenedBase);
          if (gen !== requestGenRef.current) return;
          onRateLimitUpdate?.(baseRes.rateLimit);
        }
      }

      let finRes = await api.searchTradePrice(finReq);
      if (gen !== requestGenRef.current) return;
      onRateLimitUpdate?.(finRes.rateLimit);
      if (
        (finRes.total <= 1 || !finRes.priceEstimate) &&
        canAutoBroadenRequest(finReq) &&
        finRes.rateLimit.status !== "circuit_open"
      ) {
        const broadenedFin = buildBroadenedTradeRequest(
          finReq,
          getBreakpointStatIds(item),
          getFilterPriorityMap(item)
        );
        if (JSON.stringify(broadenedFin) !== JSON.stringify(finReq)) {
          executedFinReq = broadenedFin;
          finRes = await api.searchTradePrice(broadenedFin);
          if (gen !== requestGenRef.current) return;
          onRateLimitUpdate?.(finRes.rateLimit);
        }
      }

      if (baseRes.priceEstimate && finRes.priceEstimate) {
        const baseEst = baseRes.priceEstimate;
        const finEst = finRes.priceEstimate;
        const divRate = finEst.divineRateUsed || baseEst.divineRateUsed || 100;
        const netProfitEx =
          Math.round(
            (finEst.quickSellExalted - baseEst.quickSellExalted - polishCostEx) *
              100
          ) / 100;
        const absLabel = formatExaltedEquivalent(Math.abs(netProfitEx), divRate);
        const netProfitLabel = netProfitEx >= 0 ? `+${absLabel}` : `-${absLabel}`;
        const worthPolishing =
          netProfitEx >= 3.0 &&
          finEst.quickSellExalted >= baseEst.quickSellExalted * 1.15;

        setPolishRoi({
          baseQuickSellExalted: baseEst.quickSellExalted,
          baseQuickSellLabel: baseEst.quickSellLabel,
          finishedQuickSellExalted: finEst.quickSellExalted,
          finishedQuickSellLabel: finEst.quickSellLabel,
          polishCostExalted: polishCostEx,
          polishCostLabel,
          netProfitExalted: netProfitEx,
          netProfitLabel,
          worthPolishing,
        });

        const bestRes = worthPolishing ? finRes : baseRes;
        setTradeResult(bestRes);
        setLastSearchRequest(worthPolishing ? executedFinReq : executedBaseReq);
        setLastSearchMode("polish_roi");
        onValued?.(item, bestRes.priceEstimate!, "auto");
      } else {
        const fallbackRes = finRes.priceEstimate ? finRes : baseRes;
        setTradeResult(fallbackRes);
        setLastSearchRequest(finRes.priceEstimate ? executedFinReq : executedBaseReq);
        setLastSearchMode("polish_roi");
        if (fallbackRes.priceEstimate) {
          onValued?.(item, fallbackRes.priceEstimate, "auto");
        }
        onError?.(
          "Could not find enough listings for both As-Is and Finished comparisons."
        );
      }
    } catch (err) {
      if (gen !== requestGenRef.current) return;
      onError?.(String(err));
      api
        .getRateLimitStatus()
        .then((rl) => {
          if (gen === requestGenRef.current) onRateLimitUpdate?.(rl);
        })
        .catch(() => {});
    } finally {
      if (gen === requestGenRef.current) {
        setCheckingPolishRoi(false);
      }
    }
  }, [
    item,
    league,
    statusOption,
    tradeResult,
    lastSearchRequest,
    onError,
    onRateLimitUpdate,
    onValued,
  ]);

  return {
    selections,
    setSelections,
    presetMode,
    toggles,
    setToggles,
    statusOption,
    setStatusOption,
    lastSearchRequest,
    lastSearchMode,
    tradeResult,
    economyHint,
    jackpotInspection,
    searching,
    broadening,
    inspectingJackpots,
    polishRoi,
    checkingPolishRoi,
    modPlanMap,
    selectedFilterCount,
    setAllMatchedFilters,
    handleApplyPreset,
    handleApplyCraftPreset,
    handleAutoPrice,
    handleSearchTrade,
    handleBroadenSearch,
    handleInspectCorruptedJackpots,
    handleComparePolishRoi,
    resetForItem,
  };
}
