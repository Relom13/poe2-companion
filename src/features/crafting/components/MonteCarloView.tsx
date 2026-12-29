import { useState } from "react";
import { AlertTriangle, BarChart3, Play, Plus, X } from "lucide-react";
import { api } from "../../../core/bridge/tauriBridge";
import { CraftVsBuyCard } from "./CraftVsBuyCard";
import type {
  CraftingModGroupView,
  MonteCarloRequest,
  MonteCarloResult,
  MonteCarloTarget,
  ParsedItem,
} from "../../../core/types";

interface Props {
  item: ParsedItem;
  league: string;
  divineToExalted: number;
  modPool: CraftingModGroupView[];
  canCraft: boolean;
}

const STRATEGIES: { value: MonteCarloRequest["strategy"]; label: string; hint: string }[] = [
  { value: "standard", label: "Standard Currency (Exalt + Chaos)", hint: "Lowest cost per click, full tier pool." },
  { value: "greater_orbs", label: "Greater Orbs (iLvl 35+ Floor)", hint: "Prunes low tiers below iLvl 35." },
  { value: "perfect_orbs", label: "Perfect Orbs (iLvl 50+ Floor)", hint: "Endgame pruning for high T1/T2 odds." },
  { value: "omen_assisted", label: "Omen-Assisted (Side-Lock + Whittling)", hint: "Uses Sinistral/Dextral Exaltation & Whittling to protect hits." },
  { value: "essence_starter", label: "Essence Starter → Exalt / Chaos", hint: "Uses Essence / Greater Essence on Normal/Magic bases." },
];

export function MonteCarloView({
  item,
  league,
  divineToExalted,
  modPool,
  canCraft,
}: Props) {
  const eligibleMods = modPool.filter(
    (m) => !m.isDesecrated && m.availability !== "blockedByIlvl"
  );

  const [targets, setTargets] = useState<MonteCarloTarget[]>(() => {
    const first = eligibleMods.find((m) => m.availability !== "alreadyOnItem") ?? eligibleMods[0];
    return first ? [{ modGroupId: first.id, maxTier: 2 }] : [];
  });
  const [strategy, setStrategy] = useState<MonteCarloRequest["strategy"]>("standard");
  const [running, setRunning] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [result, setResult] = useState<MonteCarloResult | null>(null);

  const addTarget = () => {
    if (targets.length >= 3) return;
    const nextMod = eligibleMods.find(
      (m) => !targets.some((t) => t.modGroupId === m.id)
    );
    if (!nextMod) return;
    setTargets((prev) => [...prev, { modGroupId: nextMod.id, maxTier: 3 }]);
  };

  const removeTarget = (idx: number) => {
    setTargets((prev) => prev.filter((_, i) => i !== idx));
  };

  const updateTarget = (idx: number, patch: Partial<MonteCarloTarget>) => {
    setTargets((prev) => prev.map((t, i) => (i === idx ? { ...t, ...patch } : t)));
  };

  const handleRun = async () => {
    if (!canCraft || targets.length === 0) return;
    setRunning(true);
    setError(null);
    try {
      const res = await api.runMonteCarloCraft({
        item,
        league,
        request: {
          targets,
          strategy,
          trials: 1500,
        },
      });
      setResult(res);
    } catch (err) {
      setError(String(err));
    } finally {
      setRunning(false);
    }
  };

  return (
    <div className="space-y-3">
      {/* Configuration Card */}
      <div className="rounded-xl border border-stone-800 bg-stone-900/60 p-4 space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <div className="flex h-8 w-8 items-center justify-center rounded-lg border border-amber-500/40 bg-amber-500/15">
              <BarChart3 className="h-4 w-4 text-amber-300" />
            </div>
            <div>
              <h3 className="text-xs font-bold uppercase tracking-wider text-stone-100">
                Multi-Mod Monte Carlo Estimator
              </h3>
              <p className="text-[11px] text-stone-400">
                Simulate 1,500 full craft runs to estimate Median (P50) &amp; Safe Budget (P90) for
                1–3 simultaneous target mods.
              </p>
            </div>
          </div>

          <button
            onClick={addTarget}
            disabled={targets.length >= 3 || eligibleMods.length <= targets.length}
            className="inline-flex items-center gap-1 rounded-lg border border-stone-700 bg-stone-950 px-2.5 py-1.5 text-xs font-medium text-stone-200 hover:border-amber-500/50 disabled:opacity-40 cursor-pointer"
          >
            <Plus className="h-3.5 w-3.5" />
            <span>Add Target Mod ({targets.length}/3)</span>
          </button>
        </div>

        {/* Target Selectors */}
        <div className="space-y-2">
          {targets.map((t, idx) => (
            <div
              key={idx}
              className="flex flex-wrap items-center gap-2 rounded-lg border border-stone-800 bg-stone-950/70 p-2"
            >
              <span className="font-mono text-[10px] font-bold text-stone-500">#{idx + 1}</span>
              <select
                value={t.modGroupId}
                onChange={(e) => updateTarget(idx, { modGroupId: e.target.value })}
                className="min-w-[180px] flex-1 rounded-md border border-stone-700 bg-stone-900 px-2 py-1 text-xs text-stone-200 focus:border-amber-500 focus:outline-none"
              >
                {eligibleMods.map((m) => {
                  const usedElsewhere = targets.some(
                    (other, oIdx) => oIdx !== idx && other.modGroupId === m.id
                  );
                  return (
                    <option key={m.id} value={m.id} disabled={usedElsewhere}>
                      [{m.side === "prefix" ? "P" : "S"}] {m.label}
                      {usedElsewhere ? " (selected)" : ""}
                    </option>
                  );
                })}
              </select>

              <select
                value={t.maxTier === undefined ? "any" : String(t.maxTier)}
                onChange={(e) =>
                  updateTarget(idx, {
                    maxTier: e.target.value === "any" ? undefined : Number(e.target.value),
                  })
                }
                className="rounded-md border border-stone-700 bg-stone-900 px-2 py-1 text-xs text-amber-200 focus:border-amber-500 focus:outline-none"
              >
                <option value="any">Any Tier</option>
                <option value="3">T1–T3</option>
                <option value="2">T1–T2</option>
                <option value="1">T1 Only</option>
              </select>

              {targets.length > 1 && (
                <button
                  onClick={() => removeTarget(idx)}
                  className="rounded p-1 text-stone-500 hover:bg-stone-800 hover:text-rose-300 cursor-pointer"
                  title="Remove target"
                >
                  <X className="h-3.5 w-3.5" />
                </button>
              )}
            </div>
          ))}
        </div>

        {/* Strategy & Run */}
        <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-800/80 pt-3">
          <div className="flex-1 min-w-[220px]">
            <select
              value={strategy}
              onChange={(e) => setStrategy(e.target.value as MonteCarloRequest["strategy"])}
              className="w-full rounded-lg border border-stone-700 bg-stone-950 px-2.5 py-1.5 text-xs text-stone-200 focus:border-amber-500 focus:outline-none"
            >
              {STRATEGIES.map((s) => (
                <option key={s.value} value={s.value}>
                  {s.label}
                </option>
              ))}
            </select>
          </div>

          <button
            onClick={handleRun}
            disabled={!canCraft || running || targets.length === 0}
            className="inline-flex items-center gap-1.5 rounded-lg border border-amber-500/50 bg-amber-500/20 px-4 py-1.5 text-xs font-bold text-amber-200 hover:bg-amber-500/30 disabled:opacity-45 cursor-pointer"
          >
            <Play className="h-3.5 w-3.5" />
            <span>{running ? "Simulating..." : "Run 1,500 Simulations"}</span>
          </button>
        </div>
      </div>

      {error && (
        <div className="rounded-lg border border-rose-500/40 bg-rose-950/40 px-3 py-2 text-xs text-rose-200">
          {error}
        </div>
      )}

      {/* Results */}
      {result && (
        <div className="space-y-3">
          {result.warnings.map((w, i) => (
            <div
              key={i}
              className="flex items-start gap-2 rounded-lg border border-amber-500/35 bg-amber-950/30 px-3 py-2 text-xs text-amber-200"
            >
              <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-amber-400" />
              <span>{w}</span>
            </div>
          ))}

          {result.successes > 0 && (
            <>
              <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-4">
                <StatBox label="Median Cost (P50)" value={result.medianCostLabel} highlight />
                <StatBox label="Safe Budget (P90)" value={result.p90CostLabel} />
                <StatBox label="Lucky Roll (P25)" value={result.p25CostLabel} />
                <StatBox
                  label="Completion / Steps"
                  value={`${result.successRatePct.toFixed(0)}% · ~${result.medianSteps} steps`}
                />
              </div>

              {/* Cost Distribution Histogram */}
              <div className="rounded-xl border border-stone-800 bg-stone-900/50 p-3.5 space-y-2">
                <div className="flex items-center justify-between text-[10px] font-bold uppercase tracking-wider text-stone-400">
                  <span>Cost Distribution ({result.successes}/{result.trialsRun} completed)</span>
                  <span>Mean: {result.meanCostLabel}</span>
                </div>
                <div className="space-y-1.5">
                  {result.distribution.map((b, i) => (
                    <div key={i} className="flex items-center gap-2 text-[11px]">
                      <span className="w-36 shrink-0 truncate font-mono text-stone-400" title={b.label}>
                        {b.label}
                      </span>
                      <div className="h-3 flex-1 overflow-hidden rounded bg-stone-800">
                        <div
                          className="h-full rounded bg-gradient-to-r from-amber-500 to-emerald-400"
                          style={{ width: `${Math.max(2, b.pct)}%` }}
                        />
                      </div>
                      <span className="w-12 shrink-0 text-right font-mono text-stone-300">
                        {b.pct.toFixed(1)}%
                      </span>
                    </div>
                  ))}
                </div>
              </div>

              {/* Craft vs Buy ROI Check using Monte Carlo Median Cost */}
              <CraftVsBuyCard
                item={item}
                league={league}
                divineToExalted={divineToExalted}
                estimatedCraftCostExalted={result.medianCostExalted}
                estimatedCraftCostLabel={result.medianCostLabel}
                targetGroupIds={targets.map((t) => t.modGroupId)}
                craftContextLabel="Monte Carlo P50"
              />
            </>
          )}
        </div>
      )}
    </div>
  );
}

function StatBox({
  label,
  value,
  highlight = false,
}: {
  label: string;
  value: string;
  highlight?: boolean;
}) {
  return (
    <div
      className={`rounded-lg border p-2.5 ${
        highlight
          ? "border-amber-500/40 bg-amber-950/25"
          : "border-stone-800 bg-stone-900/60"
      }`}
    >
      <div className="text-[10px] uppercase text-stone-400">{label}</div>
      <div
        className={`mt-0.5 font-mono text-sm font-bold ${
          highlight ? "text-amber-300" : "text-stone-100"
        }`}
      >
        {value}
      </div>
    </div>
  );
}
