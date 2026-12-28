import { useMemo, useState } from "react";
import { ArrowRight, ChevronDown, ChevronRight, Search, Sparkles, Trash2 } from "lucide-react";
import type { CraftingModGroupView, ModSide } from "../../../core/types";

interface Props {
  modPool: CraftingModGroupView[];
  effectiveIlvl: number;
  canCraft: boolean;
  selectedGroupId?: string;
  onPlanAdd: (groupId: string) => void;
  onPlanRemove: (existingModId: string) => void;
}

export function ModPoolExplorer({
  modPool,
  effectiveIlvl,
  canCraft,
  selectedGroupId,
  onPlanAdd,
  onPlanRemove,
}: Props) {
  const [sideFilter, setSideFilter] = useState<"all" | ModSide>("all");
  const [query, setQuery] = useState("");
  const [showOccupiedOrBlocked, setShowOccupiedOrBlocked] = useState(true);
  const [expandedId, setExpandedId] = useState<string | null>(null);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return modPool.filter((m) => {
      if (sideFilter !== "all" && m.side !== sideFilter) return false;
      if (
        !showOccupiedOrBlocked &&
        (m.availability === "alreadyOnItem" || m.availability === "blockedByIlvl")
      ) {
        return false;
      }
      if (!q) return true;
      return (
        m.label.toLowerCase().includes(q) ||
        m.statTemplate.toLowerCase().includes(q) ||
        m.tags.some((t) => t.toLowerCase().includes(q)) ||
        (m.essenceName?.toLowerCase().includes(q) ?? false)
      );
    });
  }, [modPool, sideFilter, query, showOccupiedOrBlocked]);

  return (
    <div className="space-y-3">
      {/* Filter Controls */}
      <div className="flex flex-wrap items-center gap-2">
        <div className="inline-flex rounded-lg border border-stone-800 bg-stone-950 p-0.5 text-[11px]">
          {(["all", "prefix", "suffix"] as const).map((s) => (
            <button
              key={s}
              onClick={() => setSideFilter(s)}
              className={`rounded-md px-2.5 py-1 font-medium capitalize transition-colors cursor-pointer ${
                sideFilter === s
                  ? "bg-amber-500/20 text-amber-300"
                  : "text-stone-400 hover:text-stone-200"
              }`}
            >
              {s === "all" ? "All" : s === "prefix" ? "Prefixes" : "Suffixes"}
            </button>
          ))}
        </div>

        <div className="relative flex-1 min-w-[160px]">
          <Search className="pointer-events-none absolute left-2.5 top-2 h-3.5 w-3.5 text-stone-500" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Filter by stat, tag, or Essence..."
            className="w-full rounded-lg border border-stone-800 bg-stone-950 pl-8 pr-3 py-1.5 text-xs text-stone-200 placeholder:text-stone-500 focus:border-amber-500/50 focus:outline-none"
          />
        </div>

        <label className="inline-flex items-center gap-1.5 text-[11px] text-stone-400 cursor-pointer">
          <input
            type="checkbox"
            checked={showOccupiedOrBlocked}
            onChange={(e) => setShowOccupiedOrBlocked(e.target.checked)}
            className="accent-amber-500"
          />
          <span>Show on-item / iLvl-locked</span>
        </label>
      </div>

      {/* Mod Pool List */}
      <div className="space-y-2">
        {filtered.length === 0 ? (
          <div className="rounded-xl border border-stone-800 bg-stone-900/40 p-4 text-center text-xs text-stone-500">
            No modifiers match your current filter.
          </div>
        ) : (
          filtered.map((m) => {
            const isExpanded = expandedId === m.id;
            const isSelected = selectedGroupId === m.id;
            const isBlockedIlvl = m.availability === "blockedByIlvl";
            const isOnItem = m.availability === "alreadyOnItem";

            return (
              <div
                key={m.id}
                className={`rounded-xl border transition-colors ${
                  isSelected
                    ? "border-amber-500/50 bg-amber-950/15"
                    : "border-stone-800/90 bg-stone-900/50 hover:border-stone-700"
                }`}
              >
                <div className="flex items-start justify-between gap-3 p-3">
                  <div className="min-w-0 flex-1">
                    <div className="flex flex-wrap items-center gap-1.5">
                      <button
                        onClick={() => setExpandedId(isExpanded ? null : m.id)}
                        className="text-stone-500 hover:text-stone-300 cursor-pointer"
                        title="Show tier weights and iLvl breakpoints"
                      >
                        {isExpanded ? (
                          <ChevronDown className="h-3.5 w-3.5" />
                        ) : (
                          <ChevronRight className="h-3.5 w-3.5" />
                        )}
                      </button>

                      <span
                        className={`rounded px-1.5 py-0.5 text-[9px] font-bold uppercase ${
                          m.side === "prefix"
                            ? "bg-sky-500/15 text-sky-300"
                            : "bg-violet-500/15 text-violet-300"
                        }`}
                      >
                        {m.side}
                      </span>

                      <span className="text-xs font-semibold text-stone-100">{m.label}</span>

                      {m.isDesecrated && (
                        <span className="rounded bg-emerald-500/20 px-1.5 py-0.5 text-[9px] font-bold uppercase text-emerald-300">
                          Desecrated
                        </span>
                      )}

                      {isOnItem && (
                        <span className="rounded bg-amber-500/20 px-1.5 py-0.5 text-[9px] font-semibold uppercase text-amber-300">
                          On Item{m.existingTier ? ` · T${m.existingTier}` : ""}
                        </span>
                      )}
                      {isBlockedIlvl && (
                        <span className="rounded bg-rose-500/15 px-1.5 py-0.5 text-[9px] font-semibold uppercase text-rose-300">
                          Needs iLvl {m.minIlvlRequired}+
                        </span>
                      )}
                      {m.availability === "slotsFull" && (
                        <span className="rounded bg-stone-800 px-1.5 py-0.5 text-[9px] font-semibold uppercase text-stone-400">
                          Slots Full (Replace)
                        </span>
                      )}
                    </div>

                    <div className="mt-1 pl-5 text-[11px] text-stone-400 font-mono">
                      {m.statTemplate}
                    </div>

                    <div className="mt-1.5 pl-5 flex flex-wrap items-center gap-2 text-[10px]">
                      {!isBlockedIlvl && (
                        <>
                          <span className="text-stone-400">
                            Rollable:{" "}
                            <span className="font-mono text-stone-200">
                              {m.availableTiersCount}/{m.tiers.length} tiers
                            </span>
                            {m.bestAvailableTier ? ` (up to T${m.bestAvailableTier})` : ""}
                          </span>
                          <span className="text-stone-600">•</span>
                          <span className="text-stone-400">
                            Any tier:{" "}
                            <span className="font-mono text-emerald-300">
                              {m.anyTierChancePct.toFixed(1)}%
                            </span>
                          </span>
                          {m.topTierChancePct > 0 && (
                            <span className="text-stone-400">
                              T1–T2:{" "}
                              <span className="font-mono text-amber-300">
                                {m.topTierChancePct.toFixed(1)}%
                              </span>
                            </span>
                          )}
                        </>
                      )}

                      {m.greaterEssenceName && (
                        <span className="inline-flex items-center gap-1 rounded bg-indigo-500/15 px-1.5 py-0.5 text-[9px] text-indigo-300">
                          <Sparkles className="h-2.5 w-2.5" />
                          {m.essenceName}
                        </span>
                      )}
                    </div>
                  </div>

                  {/* Action button */}
                  <div className="shrink-0 flex items-center gap-1.5">
                    {isOnItem && m.existingModId && !m.existingIsFractured && canCraft && (
                      <button
                        onClick={() => onPlanRemove(m.existingModId!)}
                        className="inline-flex items-center gap-1 rounded-lg border border-rose-500/40 bg-rose-950/40 px-2.5 py-1.5 text-[11px] font-medium text-rose-200 hover:bg-rose-900/50 transition-colors cursor-pointer"
                      >
                        <Trash2 className="h-3 w-3" />
                        <span>Remove</span>
                      </button>
                    )}

                    {!isBlockedIlvl && canCraft && (
                      <button
                        onClick={() => onPlanAdd(m.id)}
                        className="inline-flex items-center gap-1 rounded-lg border border-amber-500/40 bg-amber-950/40 px-2.5 py-1.5 text-[11px] font-medium text-amber-200 hover:bg-amber-900/50 transition-colors cursor-pointer"
                      >
                        <span>{isOnItem ? "Re-roll" : "Plan Route"}</span>
                        <ArrowRight className="h-3 w-3" />
                      </button>
                    )}
                  </div>
                </div>

                {/* Expandable Tier Table */}
                {isExpanded && (
                  <div className="border-t border-stone-800/80 bg-stone-950/60 px-3 py-2.5">
                    <div className="mb-1.5 flex items-center justify-between text-[10px] text-stone-400">
                      <span>Tier Pool Breakdown (Item iLvl {effectiveIlvl})</span>
                      <div className="flex flex-wrap gap-1">
                        {m.tags.map((tag) => (
                          <span
                            key={tag}
                            className="rounded bg-stone-800 px-1.5 py-0.5 text-[9px] text-stone-300"
                          >
                            {tag}
                          </span>
                        ))}
                      </div>
                    </div>
                    <table className="w-full text-left text-[11px]">
                      <thead>
                        <tr className="border-b border-stone-800 text-[10px] text-stone-500">
                          <th className="py-1 pr-2">Tier</th>
                          <th className="py-1 pr-2">Name</th>
                          <th className="py-1 pr-2">Roll Range</th>
                          <th className="py-1 pr-2">Min iLvl</th>
                          <th className="py-1 text-right">Weight</th>
                        </tr>
                      </thead>
                      <tbody>
                        {m.tiers.map((tier) => {
                          const unlocked = tier.minIlvl <= effectiveIlvl;
                          return (
                            <tr
                              key={tier.tier}
                              className={`border-b border-stone-900/80 ${
                                unlocked ? "text-stone-200" : "text-stone-600 line-through"
                              }`}
                            >
                              <td className="py-1 pr-2 font-mono font-semibold">T{tier.tier}</td>
                              <td className="py-1 pr-2">{tier.name}</td>
                              <td className="py-1 pr-2 font-mono text-amber-200/90">
                                {tier.rollRange}
                              </td>
                              <td className="py-1 pr-2 font-mono">
                                {tier.minIlvl}
                                {!unlocked && " (locked)"}
                              </td>
                              <td className="py-1 text-right font-mono text-stone-400">
                                {tier.weight}
                              </td>
                            </tr>
                          );
                        })}
                      </tbody>
                    </table>
                  </div>
                )}
              </div>
            );
          })
        )}
      </div>
    </div>
  );
}
