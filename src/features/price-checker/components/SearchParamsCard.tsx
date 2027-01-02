import { useMemo, useState } from "react";
import { ChevronDown, ChevronUp, SlidersHorizontal, Sparkles } from "lucide-react";
import type { ParsedItem, TradeSearchRequest } from "../../../core/types";
import {
  summarizeTradeSearchRequest,
  type SearchParamChip,
  type SearchParamMode,
} from "../utils/searchParamsSummary";

interface Props {
  request: TradeSearchRequest;
  item: ParsedItem | null;
  complexityLevel?: number;
  searchMode?: SearchParamMode | null;
  searching?: boolean;
  compact?: boolean;
}

function modeBadge(mode: SearchParamMode | null | undefined): {
  label: string;
  cls: string;
} {
  if (mode === "auto") {
    return {
      label: "Auto-Price",
      cls: "border-amber-500/40 bg-amber-950/60 text-amber-200",
    };
  }
  if (mode === "broaden") {
    return {
      label: "Broadened",
      cls: "border-sky-500/40 bg-sky-950/60 text-sky-200",
    };
  }
  if (mode === "polish_roi") {
    return {
      label: "Polish ROI",
      cls: "border-emerald-500/40 bg-emerald-950/60 text-emerald-200",
    };
  }
  return {
    label: "Custom Filters",
    cls: "border-stone-700 bg-stone-900 text-stone-300",
  };
}

function chipClasses(chip: SearchParamChip): string {
  if (chip.dropped) {
    return "border-stone-800 bg-stone-950/70 text-stone-500 line-through";
  }
  switch (chip.tone) {
    case "amber":
      return "border-amber-500/35 bg-amber-950/40 text-amber-200";
    case "sky":
      return "border-sky-500/35 bg-sky-950/40 text-sky-200";
    case "emerald":
      return "border-emerald-500/35 bg-emerald-950/40 text-emerald-200";
    case "rose":
      return "border-rose-500/35 bg-rose-950/40 text-rose-200";
    default:
      return "border-stone-700/80 bg-stone-900/80 text-stone-300";
  }
}

export function SearchParamsCard({
  request,
  item,
  complexityLevel = 0,
  searchMode = "auto",
  searching = false,
  compact = false,
}: Props) {
  const [expanded, setExpanded] = useState(!compact);

  const summary = useMemo(
    () =>
      summarizeTradeSearchRequest({
        request,
        item,
        complexityLevel,
      }),
    [request, item, complexityLevel]
  );

  const badge = modeBadge(searchMode);
  const primaryIdentity = summary.identityChips[0];

  return (
    <div className="rounded-xl border border-stone-800 bg-stone-900/50 overflow-hidden">
      <button
        type="button"
        onClick={() => setExpanded((v) => !v)}
        className="flex w-full items-center justify-between gap-2 px-3 py-2 text-left hover:bg-stone-900/80 transition-colors cursor-pointer"
      >
        <div className="flex min-w-0 flex-wrap items-center gap-1.5 text-[11px]">
          <SlidersHorizontal className="h-3.5 w-3.5 shrink-0 text-amber-400" />
          <span className="font-semibold text-stone-200">
            {searching ? "Searching With" : "Search Parameters"}
          </span>
          <span
            className={`rounded-full border px-1.5 py-px text-[9px] font-bold uppercase tracking-wider ${badge.cls}`}
          >
            {badge.label}
          </span>
          {!expanded && primaryIdentity && (
            <span className="truncate text-[10px] text-stone-400">
              {primaryIdentity.label}
              {primaryIdentity.value ? `: ${primaryIdentity.value}` : ""}
              {summary.equipmentChips.length > 0
                ? ` · ${summary.equipmentChips
                    .map((c) => `${c.label} ${c.value ?? ""}`.trim())
                    .join(" · ")}`
                : ""}
              {` · ${summary.sentStatCount} stat${summary.sentStatCount === 1 ? "" : "s"}`}
            </span>
          )}
        </div>

        <div className="flex shrink-0 items-center gap-1.5 text-[10px] text-stone-400">
          <span className="hidden sm:inline font-mono text-stone-500">
            {summary.sentStatCount} API stat{summary.sentStatCount === 1 ? "" : "s"}
            {summary.localScoring
              ? ` · ${summary.localScoring.mods.length} local`
              : ""}
          </span>
          {expanded ? (
            <ChevronUp className="h-3.5 w-3.5" />
          ) : (
            <ChevronDown className="h-3.5 w-3.5" />
          )}
        </div>
      </button>

      {expanded && (
        <div className="border-t border-stone-800/80 bg-stone-950/60 px-3 py-2.5 space-y-2.5 text-[11px]">
          {/* Base / Slot / Misc / Equipment chips */}
          <div className="flex flex-wrap items-center gap-1.5">
            {summary.identityChips.map((chip, idx) => (
              <span
                key={`id-${idx}`}
                title={chip.dropReason}
                className={`inline-flex items-center gap-1 rounded border px-1.5 py-0.5 text-[10px] ${chipClasses(
                  chip
                )}`}
              >
                <span className="opacity-75">{chip.label}</span>
                {chip.value && <strong className="font-mono">{chip.value}</strong>}
              </span>
            ))}

            {summary.equipmentChips.map((chip, idx) => (
              <span
                key={`eq-${idx}`}
                className={`inline-flex items-center gap-1 rounded border px-1.5 py-0.5 text-[10px] ${chipClasses(
                  chip
                )}`}
              >
                <span className="opacity-75">{chip.label}</span>
                {chip.value && <strong className="font-mono">{chip.value}</strong>}
              </span>
            ))}

            <span className="inline-flex items-center gap-1 rounded border border-stone-800 bg-stone-900/60 px-1.5 py-0.5 text-[10px] text-stone-400">
              <span>Status</span>
              <strong className="font-mono text-stone-300">
                {summary.statusLabel}
              </strong>
            </span>

            <span className="inline-flex items-center gap-1 rounded border border-stone-800 bg-stone-900/60 px-1.5 py-0.5 text-[10px] text-stone-500">
              <span>Top</span>
              <strong className="font-mono text-stone-400">
                {summary.fetchLimit}
              </strong>
            </span>
          </div>

          {/* Stat Filters sent to Trade2 */}
          <div className="space-y-1">
            <div className="flex items-center justify-between text-[10px] font-semibold uppercase tracking-wider text-stone-500">
              <span>Trade2 Stat Filters ({summary.sentStatCount})</span>
              {summary.complexityLevel > 0 && (
                <span className="font-mono text-amber-400/90">
                  Simplified L{summary.complexityLevel}
                </span>
              )}
            </div>

            {summary.statFilters.length === 0 ? (
              <p className="text-[10px] text-stone-500">
                No stat filters sent — matching by base/slot &amp; equipment totals only.
              </p>
            ) : (
              <div className="space-y-1">
                {summary.statFilters.map((f) => (
                  <div
                    key={f.statId}
                    title={f.dropReason}
                    className={`flex items-center justify-between gap-2 rounded-md border px-2 py-1 text-[10px] ${
                      f.sentToApi
                        ? f.isPseudo
                          ? "border-emerald-500/30 bg-emerald-950/25 text-emerald-200"
                          : "border-stone-800 bg-stone-900/70 text-stone-200"
                        : "border-stone-800/60 bg-stone-950/60 text-stone-500"
                    }`}
                  >
                    <div className="flex min-w-0 items-center gap-1.5">
                      {f.isBreakpoint && (
                        <span className="shrink-0 rounded border border-amber-500/40 bg-amber-950/60 px-1 py-px font-mono text-[9px] font-bold text-amber-300">
                          BP
                        </span>
                      )}
                      {f.isPseudo && (
                        <span className="shrink-0 rounded border border-emerald-500/40 bg-emerald-950/60 px-1 py-px font-mono text-[9px] font-bold text-emerald-300">
                          PSEUDO
                        </span>
                      )}
                      <span
                        className={`truncate ${
                          f.sentToApi ? "" : "line-through opacity-75"
                        }`}
                      >
                        {f.label}
                      </span>
                    </div>

                    <div className="flex shrink-0 items-center gap-1.5 font-mono">
                      {f.min !== null && (
                        <span
                          className={
                            f.sentToApi ? "font-bold text-amber-300" : "text-stone-500"
                          }
                        >
                          ≥ {f.min}
                          {f.unit ?? ""}
                        </span>
                      )}
                      {f.max !== null && (
                        <span className="text-stone-400">
                          ≤ {f.max}
                          {f.unit ?? ""}
                        </span>
                      )}
                      {!f.sentToApi && (
                        <span className="rounded bg-stone-900 px-1 py-px font-sans text-[9px] text-stone-500">
                          local only
                        </span>
                      )}
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>

          {/* Local Similarity Scoring */}
          {summary.localScoring && (
            <div className="space-y-1 border-t border-stone-800/70 pt-2">
              <div className="flex items-center gap-1 text-[10px] font-semibold uppercase tracking-wider text-stone-500">
                <Sparkles className="h-2.5 w-2.5 text-emerald-400" />
                <span>
                  Local Similarity Scoring ({summary.localScoring.mods.length} mod
                  {summary.localScoring.mods.length === 1 ? "" : "s"})
                </span>
              </div>

              {summary.localScoring.totals.length > 0 && (
                <div className="flex flex-wrap gap-1">
                  {summary.localScoring.totals.map((t, i) => (
                    <span
                      key={`lt-${i}`}
                      className="rounded border border-emerald-500/25 bg-emerald-950/20 px-1.5 py-px font-mono text-[9px] text-emerald-300/90"
                    >
                      {t}
                    </span>
                  ))}
                </div>
              )}

              {summary.localScoring.mods.length > 0 && (
                <div className="flex flex-wrap gap-1">
                  {summary.localScoring.mods.map((m, i) => (
                    <span
                      key={`lm-${i}`}
                      className={`rounded border px-1.5 py-px text-[9px] ${
                        m.isBreakpoint
                          ? "border-amber-500/35 bg-amber-950/30 text-amber-200"
                          : "border-stone-800 bg-stone-900/70 text-stone-400"
                      }`}
                    >
                      {m.label}
                    </span>
                  ))}
                </div>
              )}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
