import { ShieldCheck, ShieldAlert, Clock } from "lucide-react";
import type { RateLimitSnapshot } from "../types";

interface Props {
  snapshot: RateLimitSnapshot | null;
  compact?: boolean;
  showWhenReady?: boolean;
}

export function RateLimitBadge({
  snapshot,
  compact = false,
  showWhenReady = false,
}: Props) {
  const isReady =
    !snapshot || (snapshot.status === "ready" && snapshot.waitSeconds <= 0);

  if (isReady) {
    if (!showWhenReady) return null;
    return (
      <div
        className="inline-flex items-center gap-1.5 rounded-none border border-emerald-500/35 bg-emerald-950/60 px-2.5 py-1 font-mono text-[11px] font-bold uppercase tracking-wider text-emerald-300"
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

  if (
    snapshot.status === "throttled" ||
    (snapshot.status === "ready" && snapshot.waitSeconds > 0)
  ) {
    return (
      <div className="inline-flex items-center gap-1.5 rounded-none border border-amber-500/45 bg-amber-950/60 px-2.5 py-1 font-mono text-[11px] font-bold uppercase tracking-wider text-amber-300">
        <Clock className="h-3.5 w-3.5" />
        <span>Cooldown {snapshot.waitSeconds}s</span>
      </div>
    );
  }

  return (
    <div className="inline-flex items-center gap-1.5 rounded-none border border-rose-500/45 bg-rose-950/60 px-2.5 py-1 font-mono text-[11px] font-bold uppercase tracking-wider text-rose-300">
      <ShieldAlert className="h-3.5 w-3.5" />
      <span>Circuit Open ({snapshot.waitSeconds}s)</span>
    </div>
  );
}
