import { Flame, ExternalLink, Sparkles, Loader2 } from "lucide-react";
import type { CorruptedJackpotInspection, CorruptionPotentialReport } from "../../../core/types";

interface Props {
  report: CorruptionPotentialReport;
  inspection: CorruptedJackpotInspection | null;
  inspecting: boolean;
  onInspectJackpots?: () => void;
  onOpenExternal?: (url: string) => void;
  disabled?: boolean;
  compact?: boolean;
}

export function CorruptionPotentialCard({
  report,
  inspection,
  inspecting,
  onInspectJackpots,
  onOpenExternal,
  disabled = false,
  compact = false,
}: Props) {
  const hasJackpot = report.alreadyHitJackpots.length > 0;

  return (
    <div
      className={`rounded-xl border ${
        hasJackpot
          ? "border-rose-400/60 bg-gradient-to-b from-rose-950/35 to-stone-950/70"
          : "border-orange-500/35 bg-orange-950/15"
      } ${compact ? "p-2.5" : "p-3.5"} space-y-2.5`}
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-1.5">
          <Flame className={`h-3.5 w-3.5 shrink-0 ${hasJackpot ? "text-rose-400" : "text-orange-400"}`} />
          <span
            className={`rounded-full border px-2 py-0.5 text-[10px] font-bold uppercase tracking-wide ${
              hasJackpot
                ? "border-rose-400/50 bg-rose-950 text-rose-200"
                : "border-orange-500/40 bg-orange-950/80 text-orange-200"
            }`}
          >
            {report.badge}
          </span>
        </div>

        {!report.isCorrupted && onInspectJackpots && (
          <button
            type="button"
            onClick={onInspectJackpots}
            disabled={inspecting || disabled}
            className="inline-flex items-center gap-1 rounded-md border border-rose-500/45 bg-rose-950/50 px-2 py-1 text-[10px] font-semibold text-rose-200 hover:bg-rose-900/50 disabled:opacity-40 transition-colors cursor-pointer"
          >
            {inspecting ? (
              <Loader2 className="h-3 w-3 animate-spin" />
            ) : (
              <Sparkles className="h-3 w-3" />
            )}
            <span>{inspecting ? "Scanning..." : "Inspect Corrupted Jackpots"}</span>
          </button>
        )}
      </div>

      {hasJackpot && (
        <div className="rounded-lg border border-rose-500/40 bg-rose-950/40 px-2.5 py-2 space-y-1">
          <div className="text-[10px] font-bold uppercase tracking-wider text-rose-300">
            Detected Corrupted Upgrades on Your Item
          </div>
          {report.alreadyHitJackpots.map((hit, i) => (
            <div key={i} className="text-[11px] font-medium text-rose-100">
              • {hit}
            </div>
          ))}
        </div>
      )}

      {!report.isCorrupted && (
        <div className="space-y-1.5 text-[11px]">
          {report.extraSocketTarget && (
            <div className="flex items-start gap-1.5 text-cyan-200">
              <span className="rounded bg-cyan-950 border border-cyan-500/40 px-1 py-px text-[9px] font-bold uppercase shrink-0">
                Socket
              </span>
              <span>{report.extraSocketTarget}</span>
            </div>
          )}

          {report.overRollTargets.length > 0 && (
            <div className="space-y-1">
              {report.overRollTargets.slice(0, compact ? 1 : 3).map((t, i) => (
                <div key={i} className="flex items-start gap-1.5 text-amber-200/95">
                  <span className="rounded bg-amber-950 border border-amber-500/40 px-1 py-px text-[9px] font-bold uppercase shrink-0">
                    ×1.22
                  </span>
                  <span className="leading-snug">
                    <span className="text-stone-300">{t.modText}</span>{" "}
                    <span className="font-mono text-amber-300">
                      → up to {t.vaalOverRollMax}
                    </span>
                  </span>
                </div>
              ))}
            </div>
          )}

          {!compact && report.slotEnchants.length > 0 && (
            <div className="pt-1 text-[10px] text-stone-400">
              <span className="font-semibold text-stone-300">Top Slot Vaal Enchants: </span>
              {report.slotEnchants.join(" · ")}
            </div>
          )}
        </div>
      )}

      {inspection && (
        <div className="rounded-lg border border-amber-500/35 bg-stone-950/85 p-2.5 space-y-2">
          <div className="flex flex-wrap items-center justify-between gap-2 text-[11px]">
            <div>
              <span className="font-semibold text-amber-200">
                Live Corrupted Market ({inspection.totalCorruptedHighTier} ≥ 1 Div)
              </span>
              {inspection.priceRangeLabel && (
                <span className="ml-2 font-mono font-bold text-amber-300">
                  {inspection.priceRangeLabel}
                </span>
              )}
            </div>
            {onOpenExternal && (
              <button
                type="button"
                onClick={() => onOpenExternal(inspection.tradeUrl)}
                className="inline-flex items-center gap-1 text-[10px] text-amber-300 hover:underline cursor-pointer"
              >
                <span>Open</span>
                <ExternalLink className="h-2.5 w-2.5" />
              </button>
            )}
          </div>

          {inspection.topTraits.length === 0 ? (
            <p className="text-[10px] text-stone-400">
              {inspection.sampledCount === 0
                ? "No corrupted listings ≥ 1 Divine found right now."
                : "High-priced corrupted listings are driven mainly by explicit ×1.22 over-rolls."}
            </p>
          ) : (
            <div className="space-y-1">
              {inspection.topTraits.map((tr, idx) => (
                <div
                  key={idx}
                  className="flex items-center justify-between gap-2 text-[10px]"
                >
                  <span className="truncate text-stone-200">
                    <span className="mr-1 rounded bg-stone-800 px-1 py-px text-[9px] uppercase text-stone-400">
                      {tr.category}
                    </span>
                    {tr.traitLabel}
                  </span>
                  <span className="shrink-0 font-mono text-amber-300">
                    {tr.matchCount}/{tr.sampleSize} · {tr.minPriceLabel}
                    {tr.minPriceLabel !== tr.maxPriceLabel ? `–${tr.maxPriceLabel}` : ""}
                  </span>
                </div>
              ))}
            </div>
          )}
        </div>
      )}

      {!compact && (
        <p className="text-[10px] text-stone-400">{report.guidanceNote}</p>
      )}
    </div>
  );
}
