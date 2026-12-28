import { useState } from "react";
import { AlertTriangle, CheckCircle2, Flame, Gem, ShieldAlert, Sparkles } from "lucide-react";
import type { EndgamePolishReport } from "../../../core/types";

interface Props {
  report: EndgamePolishReport;
}

export function EndgamePolishCard({ report }: Props) {
  const [useOmenCorruption, setUseOmenCorruption] = useState(false);
  const { catalysts, socketables, vaalRisk } = report;
  const outcomes = useOmenCorruption ? vaalRisk.omenOutcomes : vaalRisk.standardOutcomes;

  return (
    <div className="rounded-xl border border-stone-800 bg-stone-900/50 p-3.5 space-y-3.5">
      <div className="flex items-center justify-between">
        <h3 className="flex items-center gap-1.5 text-xs font-bold uppercase tracking-wider text-amber-300">
          <Sparkles className="h-3.5 w-3.5" />
          Endgame Polish (Catalysts, Runes &amp; Vaal)
        </h3>
      </div>

      {/* Catalysts (Rings & Amulets) */}
      {catalysts.length > 0 && (
        <div className="space-y-1.5">
          <div className="text-[10px] font-bold uppercase tracking-wider text-indigo-300">
            Recommended Catalysts (+20% Quality)
          </div>
          <div className="space-y-1.5">
            {catalysts.map((cat) => (
              <div
                key={cat.name}
                className="rounded-lg border border-indigo-500/25 bg-indigo-950/15 p-2.5 text-xs"
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="font-semibold text-indigo-200">{cat.name}</span>
                  <span className="font-mono text-[11px] text-amber-300">
                    20× ≈ {cat.costFor20Label}
                  </span>
                </div>
                <p className="mt-0.5 text-[11px] text-stone-400">
                  Boosts <strong className="text-stone-200">{cat.matchedModsCount}</strong> mod(s) ({cat.scalesTag}):{" "}
                  <span className="text-stone-300">{cat.matchedMods.join(", ")}</span>
                </p>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Runes & Soul Cores */}
      {socketables.length > 0 && (
        <div className="space-y-1.5">
          <div className="flex items-center gap-1 text-[10px] font-bold uppercase tracking-wider text-sky-300">
            <Gem className="h-3 w-3" />
            <span>Top Socketables (Runes &amp; Soul Cores)</span>
          </div>
          <div className="space-y-1.5">
            {socketables.map((s) => (
              <div
                key={s.name}
                className="rounded-lg border border-stone-800/90 bg-stone-950/60 p-2.5 text-xs"
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="font-semibold text-stone-100">{s.name}</span>
                  <span className="font-mono text-[11px] text-amber-300">
                    {s.unitCostLabel} / socket
                  </span>
                </div>
                <div className="mt-0.5 text-[11px] text-sky-200/90">{s.effect}</div>
                <div className="mt-0.5 text-[10px] text-stone-500">Best for: {s.bestFor}</div>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Vaal Orb & Omen of Corruption Risk Calculator */}
      <div className="space-y-2 border-t border-stone-800/80 pt-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-1.5 text-[10px] font-bold uppercase tracking-wider text-rose-300">
            <Flame className="h-3.5 w-3.5 text-rose-400" />
            <span>Vaal Orb &amp; Omen of Corruption Risk</span>
          </div>

          <label className="inline-flex items-center gap-1.5 rounded-md border border-stone-700 bg-stone-950 px-2 py-0.5 text-[10px] text-stone-300 cursor-pointer">
            <input
              type="checkbox"
              checked={useOmenCorruption}
              onChange={(e) => setUseOmenCorruption(e.target.checked)}
              className="accent-rose-500"
            />
            <span>+ Omen of Corruption ({vaalRisk.omenCorruptionCostLabel})</span>
          </label>
        </div>

        {/* Ready / Hold Banner */}
        <div
          className={`flex items-start gap-2 rounded-lg border px-2.5 py-2 text-[11px] ${
            vaalRisk.readyToVaal
              ? "border-emerald-500/30 bg-emerald-950/20 text-emerald-200"
              : "border-amber-500/35 bg-amber-950/25 text-amber-200"
          }`}
        >
          {vaalRisk.readyToVaal ? (
            <CheckCircle2 className="mt-0.5 h-3.5 w-3.5 shrink-0 text-emerald-400" />
          ) : (
            <ShieldAlert className="mt-0.5 h-3.5 w-3.5 shrink-0 text-amber-400" />
          )}
          <div className="space-y-1">
            <div className="font-semibold">{vaalRisk.recommendation}</div>
            {vaalRisk.preVaalChecklist.length > 0 && (
              <ul className="list-disc pl-4 space-y-0.5 text-[10px] text-stone-300">
                {vaalRisk.preVaalChecklist.map((step, idx) => (
                  <li key={idx}>{step}</li>
                ))}
              </ul>
            )}
          </div>
        </div>

        {/* Outcome Probability Bars */}
        <div className="space-y-1.5">
          {outcomes.map((o) => {
            const barColor =
              o.sentiment === "positive"
                ? "bg-emerald-500/80"
                : o.sentiment === "negative"
                ? "bg-rose-500/80"
                : "bg-stone-600";
            const textColor =
              o.sentiment === "positive"
                ? "text-emerald-300"
                : o.sentiment === "negative"
                ? "text-rose-300"
                : "text-stone-400";
            return (
              <div
                key={o.label}
                className="rounded-lg border border-stone-800/80 bg-stone-950/60 px-2.5 py-1.5 text-[11px]"
              >
                <div className="flex items-center justify-between gap-2">
                  <span className={`font-semibold ${textColor}`}>{o.label}</span>
                  <span className="font-mono text-stone-200">{o.chancePct.toFixed(1)}%</span>
                </div>
                <div className="my-1 h-1 w-full overflow-hidden rounded-full bg-stone-800">
                  <div className={`h-full rounded-full ${barColor}`} style={{ width: `${o.chancePct}%` }} />
                </div>
                <div className="text-[10px] text-stone-400">{o.detail}</div>
              </div>
            );
          })}
        </div>

        <div className="flex items-center justify-between text-[10px] text-stone-500 pt-0.5">
          <span className="inline-flex items-center gap-1">
            <AlertTriangle className="h-3 w-3 text-rose-400/80" />
            Corrupted items cannot be crafted further
          </span>
          <span className="font-mono text-stone-400">
            Vaal Orb: {vaalRisk.vaalCostLabel}
          </span>
        </div>
      </div>
    </div>
  );
}
