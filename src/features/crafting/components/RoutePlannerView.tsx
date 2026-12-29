import { useMemo, useState } from "react";
import {
  AlertTriangle,
  ArrowLeft,
  BarChart3,
  CheckCircle2,
  Coins,
  Info,
  Repeat,
  ShieldAlert,
  Sparkles,
  TrendingUp,
} from "lucide-react";
import type { CraftingRoute, CraftingRoutePlan, EaseRating, ParsedItem, RiskLevel } from "../../../core/types";
import { CraftVsBuyCard } from "./CraftVsBuyCard";

interface Props {
  item: ParsedItem;
  league: string;
  divineToExalted: number;
  plan: CraftingRoutePlan | null;
  loading: boolean;
  onChangeMinTier: (minTier?: number) => void;
  onBackToPool: () => void;
  onOpenMonteCarlo?: () => void;
}

export function RoutePlannerView({
  item,
  league,
  divineToExalted,
  plan,
  loading,
  onChangeMinTier,
  onBackToPool,
  onOpenMonteCarlo,
}: Props) {
  const [sortBy, setSortBy] = useState<"cost" | "odds">("cost");

  const sortedRoutes = useMemo(() => {
    if (!plan) return [];
    const copy = [...plan.routes];
    if (sortBy === "odds") {
      copy.sort((a, b) => b.successChancePct - a.successChancePct);
    } else {
      copy.sort((a, b) => a.expectedCostExalted - b.expectedCostExalted);
    }
    return copy;
  }, [plan, sortBy]);

  if (loading) {
    return (
      <div className="rounded-xl border border-stone-800 bg-stone-900/40 p-6 text-center text-xs text-stone-400">
        Calculating PoE 2 crafting routes and market costs...
      </div>
    );
  }

  if (!plan) {
    return (
      <div className="rounded-xl border border-stone-800 bg-stone-900/40 p-6 text-center space-y-2">
        <p className="text-xs font-medium text-stone-300">No crafting target selected yet</p>
        <p className="text-[11px] text-stone-500">
          Pick any modifier from <span className="text-stone-300">Possible Modifiers</span> or click{" "}
          <span className="text-emerald-300">Routes</span> /{" "}
          <span className="text-rose-300">Remove</span> on a recommendation to compare all crafting
          paths, probabilities, and average market costs.
        </p>
      </div>
    );
  }

  return (
    <div className="space-y-3">
      {/* Target Header */}
      <div className="rounded-xl border border-stone-800 bg-stone-900/70 p-3.5 space-y-3">
        <div className="flex flex-wrap items-start justify-between gap-2">
          <div>
            <button
              onClick={onBackToPool}
              className="mb-1 inline-flex items-center gap-1 text-[11px] text-stone-400 hover:text-amber-300 cursor-pointer"
            >
              <ArrowLeft className="h-3 w-3" />
              <span>Back to Modifier Pool</span>
            </button>
            <div className="flex flex-wrap items-center gap-2">
              <span
                className={`rounded px-1.5 py-0.5 text-[10px] font-bold uppercase ${
                  plan.mode === "add"
                    ? "bg-emerald-500/20 text-emerald-300"
                    : "bg-rose-500/20 text-rose-300"
                }`}
              >
                {plan.mode === "add" ? "Add / Roll Target" : "Remove Target"}
              </span>
              {plan.targetSide && (
                <span
                  className={`rounded px-1.5 py-0.5 text-[10px] font-semibold uppercase ${
                    plan.targetSide === "prefix"
                      ? "bg-sky-500/15 text-sky-300"
                      : "bg-violet-500/15 text-violet-300"
                  }`}
                >
                  {plan.targetSide}
                </span>
              )}
              <h3 className="text-sm font-bold text-stone-100">{plan.targetLabel}</h3>
            </div>
            <p className="mt-1 text-[10px] text-stone-400">
              Market pricing: <span className="text-stone-300">{plan.marketSource}</span>
            </p>
          </div>

          {/* Sort toggle */}
          <div className="inline-flex rounded-lg border border-stone-800 bg-stone-950 p-0.5 text-[11px]">
            <button
              onClick={() => setSortBy("cost")}
              className={`inline-flex items-center gap-1 rounded-md px-2.5 py-1 font-medium cursor-pointer ${
                sortBy === "cost"
                  ? "bg-amber-500/20 text-amber-300"
                  : "text-stone-400 hover:text-stone-200"
              }`}
            >
              <Coins className="h-3 w-3" />
              <span>Cheapest Avg</span>
            </button>
            <button
              onClick={() => setSortBy("odds")}
              className={`inline-flex items-center gap-1 rounded-md px-2.5 py-1 font-medium cursor-pointer ${
                sortBy === "odds"
                  ? "bg-amber-500/20 text-amber-300"
                  : "text-stone-400 hover:text-stone-200"
              }`}
            >
              <TrendingUp className="h-3 w-3" />
              <span>Highest Odds</span>
            </button>
          </div>
        </div>

        {/* Target Tier Filter (Add mode only) */}
        {plan.mode === "add" && (
          <div className="flex flex-wrap items-center gap-2 border-t border-stone-800/80 pt-2.5">
            <span className="text-[11px] font-medium text-stone-400">Target Tier Goal:</span>
            {[
              { label: "Any Tier", val: undefined },
              { label: "T1–T3", val: 3 },
              { label: "T1–T2", val: 2 },
              { label: "T1 Only", val: 1 },
            ].map((opt) => (
              <button
                key={opt.label}
                onClick={() => onChangeMinTier(opt.val)}
                className={`rounded-md border px-2 py-0.5 text-[11px] font-medium transition-colors cursor-pointer ${
                  (plan.minTierFilter ?? undefined) === opt.val
                    ? "border-amber-500/50 bg-amber-500/20 text-amber-200"
                    : "border-stone-800 bg-stone-950 text-stone-400 hover:text-stone-200"
                }`}
              >
                {opt.label}
              </button>
            ))}
            <span className="ml-auto text-[10px] text-stone-500">
              {plan.availableTiersInFilter} matching tier(s) at item iLvl
            </span>
          </div>
        )}
      </div>

      {/* Warnings */}
      {plan.warnings.length > 0 && (
        <div className="space-y-1.5">
          {plan.warnings.map((w, i) => (
            <div
              key={i}
              className="flex items-start gap-2 rounded-lg border border-amber-500/30 bg-amber-950/30 px-3 py-2 text-xs text-amber-200"
            >
              <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-amber-400" />
              <span>{w}</span>
            </div>
          ))}
        </div>
      )}

      {/* Craft vs Buy ROI Check (for Add mode with at least 1 route) */}
      {plan.mode === "add" && plan.targetGroupId && sortedRoutes.length > 0 && (
        <CraftVsBuyCard
          item={item}
          league={league}
          divineToExalted={divineToExalted}
          estimatedCraftCostExalted={sortedRoutes[0].expectedCostExalted}
          estimatedCraftCostLabel={sortedRoutes[0].expectedCostLabel}
          targetGroupIds={[plan.targetGroupId]}
          minTier={plan.minTierFilter}
          craftContextLabel={sortedRoutes[0].name}
          isOneShot={!sortedRoutes[0].repeatable}
          expectedAttempts={sortedRoutes[0].expectedAttempts}
        />
      )}

      {/* Routes Comparison */}
      {sortedRoutes.length === 0 ? (
        <div className="rounded-xl border border-stone-800 bg-stone-900/40 p-4 text-center text-xs text-stone-400">
          No valid crafting routes available for this configuration.
        </div>
      ) : (
        <div className="space-y-3">
          {sortedRoutes.map((route) => (
            <RouteCard key={route.id} route={route} onOpenMonteCarlo={onOpenMonteCarlo} />
          ))}
        </div>
      )}
    </div>
  );
}

function RouteCard({
  route,
  onOpenMonteCarlo,
}: {
  route: CraftingRoute;
  onOpenMonteCarlo?: () => void;
}) {
  return (
    <div className="rounded-xl border border-stone-800 bg-stone-900/60 p-4 space-y-3">
      {/* Header */}
      <div className="flex flex-wrap items-start justify-between gap-2">
        <div>
          <div className="flex flex-wrap items-center gap-1.5">
            <span className="rounded bg-stone-800 px-1.5 py-0.5 text-[10px] font-semibold text-stone-300">
              {route.strategyTag}
            </span>
            {route.repeatable ? (
              <span className="inline-flex items-center gap-1 rounded border border-emerald-500/30 bg-emerald-950/40 px-1.5 py-0.5 text-[10px] font-semibold text-emerald-300">
                <Repeat className="h-2.5 w-2.5" />
                Repeatable Loop
              </span>
            ) : (
              <span className="inline-flex items-center gap-1 rounded border border-sky-500/35 bg-sky-950/40 px-1.5 py-0.5 text-[10px] font-semibold text-sky-300">
                1-Shot / Fills Slot
              </span>
            )}
            {route.badges.map((b) => (
              <span
                key={b}
                className="inline-flex items-center gap-1 rounded border border-amber-500/40 bg-amber-500/15 px-1.5 py-0.5 text-[10px] font-bold text-amber-300"
              >
                <Sparkles className="h-2.5 w-2.5" />
                {b}
              </span>
            ))}
          </div>
          <h4 className="mt-1 text-sm font-bold text-stone-100">{route.name}</h4>
        </div>

        {/* Key Metrics */}
        <div className="flex items-center gap-3 text-right">
          <div>
            <div className="text-[10px] uppercase text-stone-500">
              {route.repeatable ? "Odds / Ease" : "1-Try Odds"}
            </div>
            <div className="flex items-center justify-end gap-1.5">
              <span className="font-mono text-sm font-bold text-emerald-300">
                {route.successChancePct.toFixed(1)}%
              </span>
              <EasePill ease={route.ease} />
            </div>
            <div className="text-[10px] font-mono text-stone-400">
              {route.repeatable
                ? `~${route.expectedAttempts.toFixed(1)} avg tries`
                : `~${route.expectedAttempts.toFixed(1)} bases / tries`}
            </div>
          </div>

          <div className="h-9 w-px bg-stone-800" />

          <div>
            <div className="text-[10px] uppercase text-stone-500">
              {route.repeatable ? "Avg Loop Cost" : "1-Try Currency"}
            </div>
            <div className="font-mono text-sm font-bold text-amber-300">
              {route.repeatable ? route.expectedCostLabel : route.costPerAttemptLabel}
            </div>
            <div className="text-[10px] font-mono text-stone-400">
              {route.repeatable
                ? `${route.costPerAttemptLabel} / try`
                : `~${route.expectedCostLabel} currency avg`}
            </div>
          </div>
        </div>
      </div>

      {/* Probability Bar */}
      <div className="h-1.5 w-full overflow-hidden rounded-full bg-stone-800">
        <div
          className="h-full rounded-full bg-gradient-to-r from-amber-500 to-emerald-400 transition-all"
          style={{ width: `${Math.max(2, Math.min(100, route.successChancePct))}%` }}
        />
      </div>

      {/* One-shot retry caveat */}
      {!route.repeatable && route.retryNote && (
        <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-sky-500/25 bg-sky-950/20 px-2.5 py-1.5 text-[11px] text-sky-200">
          <div className="flex items-start gap-2 min-w-0 flex-1">
            <Info className="mt-0.5 h-3.5 w-3.5 shrink-0 text-sky-400" />
            <span>{route.retryNote}</span>
          </div>
          {onOpenMonteCarlo && (
            <button
              type="button"
              onClick={onOpenMonteCarlo}
              className="inline-flex shrink-0 items-center gap-1 rounded-md border border-sky-500/40 bg-sky-950/60 px-2 py-1 text-[10px] font-semibold text-sky-200 hover:bg-sky-900/60 cursor-pointer"
            >
              <BarChart3 className="h-3 w-3" />
              <span>Monte Carlo</span>
            </button>
          )}
        </div>
      )}

      {/* Risk Assessment */}
      <RiskBanner level={route.riskLevel} note={route.riskNote} />

      {/* Steps & Materials */}
      <div className="space-y-2">
        <div className="text-[10px] font-bold uppercase tracking-wider text-stone-400">
          Step-by-Step Path &amp; Materials
        </div>
        {route.steps.map((step) => (
          <div
            key={step.order}
            className="rounded-lg border border-stone-800/80 bg-stone-950/60 p-2.5"
          >
            <div className="flex items-start gap-2">
              <span className="flex h-4 w-4 shrink-0 items-center justify-center rounded-full bg-amber-500/20 font-mono text-[10px] font-bold text-amber-300">
                {step.order}
              </span>
              <div className="min-w-0 flex-1">
                <div className="text-xs font-semibold text-stone-200">{step.action}</div>
                <p className="mt-0.5 text-[11px] text-stone-400">{step.note}</p>
                <div className="mt-1.5 flex flex-wrap gap-1.5">
                  {step.materials.map((mat, idx) => (
                    <span
                      key={idx}
                      className="inline-flex items-center gap-1.5 rounded border border-stone-800 bg-stone-900 px-2 py-0.5 text-[10px] text-stone-200"
                    >
                      <span className="font-semibold">
                        {mat.quantity}× {mat.name}
                      </span>
                      <span className="font-mono text-amber-300">
                        {mat.totalPriceExalted.toFixed(1)} ex
                      </span>
                      <span
                        className={`rounded px-1 text-[9px] uppercase ${
                          mat.priceSource === "liveMarket"
                            ? "bg-emerald-500/15 text-emerald-300"
                            : mat.priceSource === "currencyRate"
                            ? "bg-sky-500/15 text-sky-300"
                            : "bg-stone-800 text-stone-400"
                        }`}
                      >
                        {mat.priceSource === "liveMarket"
                          ? "live"
                          : mat.priceSource === "currencyRate"
                          ? "rate"
                          : "est"}
                      </span>
                    </span>
                  ))}
                </div>
              </div>
            </div>
          </div>
        ))}
      </div>

      {/* Pros & Cons */}
      {(route.pros.length > 0 || route.cons.length > 0) && (
        <div className="grid grid-cols-1 gap-2 border-t border-stone-800/70 pt-2.5 sm:grid-cols-2 text-[11px]">
          <div className="space-y-1">
            {route.pros.map((p, i) => (
              <div key={i} className="flex items-start gap-1.5 text-emerald-300/90">
                <CheckCircle2 className="mt-0.5 h-3 w-3 shrink-0" />
                <span>{p}</span>
              </div>
            ))}
          </div>
          <div className="space-y-1">
            {route.cons.map((c, i) => (
              <div key={i} className="flex items-start gap-1.5 text-stone-400">
                <AlertTriangle className="mt-0.5 h-3 w-3 shrink-0 text-amber-400/80" />
                <span>{c}</span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}

function EasePill({ ease }: { ease: EaseRating }) {
  const map: Record<EaseRating, { label: string; cls: string }> = {
    deterministic: { label: "Deterministic", cls: "bg-emerald-500/20 text-emerald-300" },
    easy: { label: "Easy", cls: "bg-emerald-500/15 text-emerald-300" },
    moderate: { label: "Moderate", cls: "bg-amber-500/15 text-amber-300" },
    hard: { label: "Hard", cls: "bg-orange-500/15 text-orange-300" },
    veryHard: { label: "Very Hard", cls: "bg-rose-500/15 text-rose-300" },
  };
  const info = map[ease];
  return (
    <span className={`rounded px-1.5 py-0.5 text-[9px] font-bold uppercase ${info.cls}`}>
      {info.label}
    </span>
  );
}

function RiskBanner({ level, note }: { level: RiskLevel; note: string }) {
  const styles: Record<RiskLevel, string> = {
    safe: "border-emerald-500/25 bg-emerald-950/25 text-emerald-200",
    low: "border-sky-500/25 bg-sky-950/25 text-sky-200",
    medium: "border-amber-500/30 bg-amber-950/30 text-amber-200",
    high: "border-rose-500/35 bg-rose-950/30 text-rose-200",
  };
  return (
    <div className={`flex items-start gap-2 rounded-lg border px-2.5 py-1.5 text-[11px] ${styles[level]}`}>
      <ShieldAlert className="mt-0.5 h-3.5 w-3.5 shrink-0" />
      <span>
        <strong className="uppercase">{level} Risk:</strong> {note}
      </span>
    </div>
  );
}
