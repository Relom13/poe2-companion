import { useMemo, useState } from "react";
import {
  ChevronLeft,
  ChevronRight,
  ChevronsLeft,
  ChevronsRight,
  ExternalLink,
  Search,
  Sparkles,
} from "lucide-react";
import { api } from "../../../core/bridge/tauriBridge";
import type { TreeSpec } from "../../../core/types";

interface Props {
  specs: TreeSpec[];
  activeTreeSpecIndex: number;
}

export function PassiveTimelineView({ specs, activeTreeSpecIndex }: Props) {
  const [stepIndex, setStepIndex] = useState(0);
  const [filter, setFilter] = useState("");

  const specWithSteps = specs.find((s) => s.passiveSteps && s.passiveSteps.length > 0);
  const steps = specWithSteps?.passiveSteps ?? [];

  const clampedStep = Math.min(Math.max(stepIndex, 0), Math.max(steps.length - 1, 0));
  const currentStep = steps[clampedStep] ?? null;

  const stats = useMemo(() => {
    let ascendCount = 0;
    let attrCount = 0;
    for (const s of steps) {
      if (s.nodeId.startsWith("Ascendancy")) ascendCount++;
      if ((s.note ?? "").toLowerCase().includes("recommended")) attrCount++;
    }
    return { ascendCount, attrCount };
  }, [steps]);

  const filteredSteps = useMemo(() => {
    const q = filter.trim().toLowerCase();
    if (!q) return steps;
    return steps.filter(
      (st) =>
        `#${st.step}`.includes(q) ||
        st.label.toLowerCase().includes(q) ||
        st.nodeId.toLowerCase().includes(q) ||
        (st.note ?? "").toLowerCase().includes(q)
    );
  }, [steps, filter]);

  if (specs.length === 0) {
    return (
      <div className="rounded-xl border border-dashed border-stone-800 py-8 text-center text-xs text-stone-500">
        No passive tree specs found in this build.
      </div>
    );
  }

  return (
    <div className="space-y-3">
      {/* If this is a .build file with ordered passive steps, render PoE-Vault style scrubber */}
      {steps.length > 0 && specWithSteps && (
        <div className="rounded-2xl border border-stone-800 bg-[#141311] p-4 space-y-3">
          {/* Top counters row (like reference screenshot) */}
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex flex-wrap items-center gap-2 text-xs font-mono">
              <span className="rounded-md border border-stone-200/80 bg-stone-900 px-2.5 py-1 font-bold text-stone-100">
                {clampedStep + 1} / {steps.length}
              </span>
              {stats.ascendCount > 0 && (
                <span className="rounded-md border border-fuchsia-500/40 bg-fuchsia-950/35 px-2.5 py-1 text-fuchsia-200">
                  Ascendancy: {stats.ascendCount}
                </span>
              )}
              {stats.attrCount > 0 && (
                <span className="rounded-md border border-amber-500/40 bg-amber-950/35 px-2.5 py-1 text-amber-200">
                  Attribute Picks: {stats.attrCount}
                </span>
              )}
            </div>

            {specWithSteps.url && (
              <button
                type="button"
                onClick={() => api.openOfficialTradeUrl(specWithSteps.url!)}
                className="inline-flex items-center gap-1.5 rounded-lg border border-indigo-500/40 bg-indigo-950/50 px-3 py-1.5 text-xs font-medium text-indigo-200 hover:bg-indigo-900/50 cursor-pointer"
              >
                <ExternalLink className="h-3.5 w-3.5" />
                <span>Open Full Tree in Browser</span>
              </button>
            )}
          </div>

          {/* Interactive Dot Timeline Scrubber */}
          <div className="flex items-center gap-1.5 rounded-xl border border-stone-800 bg-[#0b0a09] px-2 py-2">
            <ScrubBtn
              title="First step"
              disabled={clampedStep === 0}
              onClick={() => setStepIndex(0)}
              icon={ChevronsLeft}
            />
            <ScrubBtn
              title="Previous step"
              disabled={clampedStep === 0}
              onClick={() => setStepIndex((i) => Math.max(0, i - 1))}
              icon={ChevronLeft}
            />
            <div className="flex flex-1 items-center gap-1 overflow-x-auto px-1 py-1">
              {steps.map((s, idx) => {
                const isCurrent = idx === clampedStep;
                const isPast = idx < clampedStep;
                const isAsc = s.nodeId.startsWith("Ascendancy");
                return (
                  <button
                    key={`${s.step}-${s.nodeId}`}
                    type="button"
                    onClick={() => setStepIndex(idx)}
                    title={`#${s.step}: ${s.label}${s.note ? ` (${s.note})` : ""}`}
                    className={`shrink-0 rounded-full transition-all cursor-pointer ${
                      isCurrent
                        ? "h-3.5 w-3.5 bg-amber-400 ring-2 ring-amber-300/60 shadow-[0_0_8px_rgba(251,191,36,0.7)]"
                        : isAsc
                        ? isPast
                          ? "h-2.5 w-2.5 bg-fuchsia-400"
                          : "h-2.5 w-2.5 bg-fuchsia-900/90 hover:bg-fuchsia-500"
                        : isPast
                        ? "h-2 w-2 bg-amber-500/80"
                        : "h-2 w-2 bg-stone-600 hover:bg-stone-300"
                    }`}
                  />
                );
              })}
            </div>
            <ScrubBtn
              title="Next step"
              disabled={clampedStep >= steps.length - 1}
              onClick={() => setStepIndex((i) => Math.min(steps.length - 1, i + 1))}
              icon={ChevronRight}
            />
            <ScrubBtn
              title="Last step"
              disabled={clampedStep >= steps.length - 1}
              onClick={() => setStepIndex(steps.length - 1)}
              icon={ChevronsRight}
            />
          </div>

          {/* Focused Current Step Card */}
          {currentStep && (
            <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-amber-500/35 bg-gradient-to-r from-amber-950/35 via-stone-900/80 to-stone-900/60 px-4 py-3">
              <div className="flex items-center gap-3 min-w-0">
                <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-full border-2 border-amber-400/70 bg-amber-950/60 font-mono text-xs font-bold text-amber-200 shadow-[0_0_12px_rgba(251,191,36,0.25)]">
                  #{currentStep.step}
                </div>
                <div className="min-w-0">
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="text-sm font-bold text-stone-100">
                      {currentStep.label}
                    </span>
                    {currentStep.nodeId.startsWith("Ascendancy") && (
                      <span className="inline-flex items-center gap-1 rounded border border-fuchsia-500/40 bg-fuchsia-950/60 px-1.5 py-0.5 text-[10px] font-semibold text-fuchsia-200">
                        <Sparkles className="h-2.5 w-2.5" />
                        Ascendancy
                      </span>
                    )}
                  </div>
                  <p className="text-[11px] font-mono text-stone-500">{currentStep.nodeId}</p>
                </div>
              </div>
              {currentStep.note && (
                <span className="rounded-md border border-red-500/40 bg-red-950/50 px-2.5 py-1 text-[11px] font-semibold text-red-200">
                  {currentStep.note}
                </span>
              )}
            </div>
          )}

          {/* Searchable Ordered List */}
          <div className="space-y-2 border-t border-stone-800 pt-3">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <span className="text-[11px] font-semibold text-stone-300">
                All Steps ({filteredSteps.length})
              </span>
              <div className="relative">
                <Search className="pointer-events-none absolute left-2 top-1/2 h-3 w-3 -translate-y-1/2 text-stone-500" />
                <input
                  type="text"
                  value={filter}
                  onChange={(e) => setFilter(e.target.value)}
                  placeholder="Filter step, node, Strength..."
                  className="w-56 rounded-lg border border-stone-700 bg-stone-950 pl-7 pr-2 py-1 text-[11px] text-stone-200 placeholder:text-stone-500 focus:border-amber-500 focus:outline-none"
                />
              </div>
            </div>

            <div className="max-h-80 overflow-y-auto space-y-1 pr-1">
              {filteredSteps.map((st) => {
                const isSelected = st.step - 1 === clampedStep;
                const isAsc = st.nodeId.startsWith("Ascendancy");
                return (
                  <button
                    key={`${st.step}-${st.nodeId}`}
                    type="button"
                    onClick={() => setStepIndex(st.step - 1)}
                    className={`flex w-full items-center justify-between gap-2 rounded-lg border px-2.5 py-1.5 text-left text-[11px] transition-colors cursor-pointer ${
                      isSelected
                        ? "border-amber-500/50 bg-amber-950/35 text-amber-100"
                        : "border-stone-800/80 bg-stone-950/60 hover:border-stone-700"
                    }`}
                  >
                    <div className="flex items-center gap-2 min-w-0">
                      <span
                        className={`shrink-0 rounded px-1.5 py-0.5 font-mono text-[10px] font-semibold ${
                          isAsc
                            ? "bg-fuchsia-950/80 text-fuchsia-300"
                            : "bg-stone-800 text-amber-300"
                        }`}
                      >
                        #{st.step}
                      </span>
                      <span className="truncate font-medium text-stone-100">{st.label}</span>
                    </div>
                    {st.note && (
                      <span className="shrink-0 rounded border border-red-500/35 bg-red-950/45 px-1.5 py-0.5 text-[10px] text-red-200">
                        {st.note}
                      </span>
                    )}
                  </button>
                );
              })}
            </div>
          </div>
        </div>
      )}

      {/* Standard PoB2 Tree Specs grid */}
      {steps.length === 0 && (
        <div className="grid gap-3 md:grid-cols-2">
          {specs.map((spec) => (
            <div
              key={`${spec.index}-${spec.title}`}
              className="rounded-xl border border-stone-800 bg-stone-900/50 p-4 space-y-2.5"
            >
              <div className="flex items-start justify-between gap-2">
                <div>
                  <div className="flex items-center gap-2">
                    <span className="text-sm font-bold text-stone-100">{spec.title}</span>
                    {spec.index === activeTreeSpecIndex && (
                      <span className="rounded bg-amber-500/20 px-1.5 py-0.5 text-[10px] font-semibold text-amber-300">
                        Active
                      </span>
                    )}
                  </div>
                  <p className="mt-0.5 text-[11px] text-stone-400">
                    Tree v{spec.treeVersion} · {spec.nodeCount} allocated nodes
                    {spec.socketCount > 0 ? ` · ${spec.socketCount} jewel socket(s)` : ""}
                  </p>
                </div>
                {spec.url && (
                  <button
                    type="button"
                    onClick={() => api.openOfficialTradeUrl(spec.url!)}
                    className="inline-flex items-center gap-1 rounded-lg border border-stone-700 bg-stone-950 px-2 py-1 text-[11px] text-stone-300 hover:border-amber-500/40 hover:text-amber-200 cursor-pointer"
                  >
                    <ExternalLink className="h-3 w-3" />
                    <span>Open URL</span>
                  </button>
                )}
              </div>

              {spec.index > 0 && (
                <div className="flex flex-wrap gap-2 text-[11px] font-mono">
                  <span className="rounded border border-emerald-500/30 bg-emerald-950/40 px-2 py-0.5 text-emerald-300">
                    +{spec.addedSincePrevious} new nodes vs previous spec
                  </span>
                  {spec.removedSincePrevious > 0 && (
                    <span className="rounded border border-rose-500/30 bg-rose-950/40 px-2 py-0.5 text-rose-300">
                      -{spec.removedSincePrevious} respecced
                    </span>
                  )}
                </div>
              )}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

function ScrubBtn({
  title,
  disabled,
  onClick,
  icon: Icon,
}: {
  title: string;
  disabled: boolean;
  onClick: () => void;
  icon: typeof ChevronLeft;
}) {
  return (
    <button
      type="button"
      title={title}
      disabled={disabled}
      onClick={onClick}
      className="flex h-7 w-7 shrink-0 items-center justify-center rounded-md border border-stone-700/80 bg-stone-900 text-stone-300 hover:border-amber-500/50 hover:text-amber-200 disabled:opacity-30 cursor-pointer"
    >
      <Icon className="h-3.5 w-3.5" />
    </button>
  );
}
