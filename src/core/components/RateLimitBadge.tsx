import { ShieldCheck, ShieldAlert, Clock } from "lucide-react";
import type { RateLimitSnapshot } from "../types";

interface Props {
  snapshot: RateLimitSnapshot | null;
  compact?: boolean;
}

export function RateLimitBadge({ snapshot, compact = false }: Props) {
  if (!snapshot || snapshot.status === "ready") {
    return (
      <div
        className="inline-flex items-center gap-1.5 rounded-full border border-emerald-500/30 bg-emerald-950/50 px-2.5 py-1 text-xs font-medium text-emerald-300"
        title={
          snapshot?.rules?.length
            ? `Policy: ${snapshot.policy} (${snapshot.rules
                .map((r) => `${r.currentHits}/${r.maxHits} per ${r.periodSecs}s`)
                .join(", ")})`
            : "Rate limiter active — ready for explicit trade lookups"
        }
      >
        <ShieldCheck className="h-3.5 w-3.5" />
        <span>{compact ? "API OK" : "Rate Limit: Ready"}</span>
      </div>
    );
  }

  if (snapshot.status === "throttled") {
    return (
      <div className="inline-flex items-center gap-1.5 rounded-full border border-amber-500/40 bg-amber-950/60 px-2.5 py-1 text-xs font-medium text-amber-300">
        <Clock className="h-3.5 w-3.5" />
        <span>Cooldown {snapshot.waitSeconds}s</span>
      </div>
    );
  }

  return (
    <div className="inline-flex items-center gap-1.5 rounded-full border border-rose-500/40 bg-rose-950/60 px-2.5 py-1 text-xs font-medium text-rose-300">
      <ShieldAlert className="h-3.5 w-3.5" />
      <span>Circuit Open ({snapshot.waitSeconds}s)</span>
    </div>
  );
}
