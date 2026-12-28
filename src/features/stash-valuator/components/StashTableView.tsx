import { StashRow } from "./StashRow";
import type {
  ParsedItem,
  PriceEstimate,
  RateLimitSnapshot,
  StashValuedItem,
} from "../../../core/types";

interface Props {
  items: StashValuedItem[];
  livePrices: Record<string, PriceEstimate>;
  manualPriceIds: Record<string, boolean>;
  priceTimestamps: Record<string, string>;
  staleWarningHours: number;
  nowMs: number;
  queueErrors: Record<string, string>;
  activeQueueId: string | null;
  singlePricingId: string | null;
  queueRunning: boolean;
  rateLimit: RateLimitSnapshot | null;
  minSellValueExalted: number;
  priceBasis: "quick" | "fair";
  isBelowThreshold: (it: StashValuedItem) => boolean;
  onQuickPrice: (entry: StashValuedItem) => void;
  onInspect: (item: ParsedItem) => void;
}

export function StashTableView({
  items,
  livePrices,
  manualPriceIds,
  priceTimestamps,
  staleWarningHours,
  nowMs,
  queueErrors,
  activeQueueId,
  singlePricingId,
  queueRunning,
  rateLimit,
  minSellValueExalted,
  priceBasis,
  isBelowThreshold,
  onQuickPrice,
  onInspect,
}: Props) {
  return (
    <div className="space-y-2">
      {items.map((it) => (
        <StashRow
          key={it.listingId}
          entry={it}
          liveEstimate={livePrices[it.listingId] ?? null}
          priceTimestamp={priceTimestamps[it.listingId] ?? null}
          staleWarningHours={staleWarningHours}
          nowMs={nowMs}
          isManual={Boolean(manualPriceIds[it.listingId])}
          queueError={queueErrors[it.listingId] ?? null}
          isPricing={
            activeQueueId === it.listingId || singlePricingId === it.listingId
          }
          quickPriceDisabled={
            queueRunning ||
            singlePricingId !== null ||
            rateLimit?.status === "circuit_open"
          }
          belowMinThreshold={isBelowThreshold(it)}
          minSellValueExalted={minSellValueExalted}
          priceBasis={priceBasis}
          onQuickPrice={() => onQuickPrice(it)}
          onInspect={() => onInspect(it.parsedItem)}
        />
      ))}
    </div>
  );
}
