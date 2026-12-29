import { useEffect, useMemo, useState } from "react";
import {
  CheckCircle2,
  Circle,
  Compass,
  FileText,
  MapPin,
} from "lucide-react";
import { api } from "../../../core/bridge/tauriBridge";
import type { SavedBuildEntry, ZoneTrackerState } from "../../../core/types";
import { GemIconTile, GemSocketCircle } from "./GemVisuals";

interface Props {
  activeBuild: SavedBuildEntry | null;
  zoneState: ZoneTrackerState | null;
  onToggleMilestone: (buildId: string, milestoneId: string) => void;
}

export function OverlayBuildCard({
  activeBuild,
  zoneState,
  onToggleMilestone,
}: Props) {
  const [selectedSkillSetId, setSelectedSkillSetId] = useState<string | null>(null);
  const [showNotes, setShowNotes] = useState(false);
  const [gemIcons, setGemIcons] = useState<Record<string, string>>({});

  const skillSets = activeBuild?.build.skillSets ?? [];
  const activeSkillSet = useMemo(() => {
    if (skillSets.length === 0) return null;
    const preferred =
      selectedSkillSetId ?? activeBuild?.build.activeSkillSetId ?? skillSets[0].id;
    return skillSets.find((s) => s.id === preferred) ?? skillSets[0];
  }, [skillSets, selectedSkillSetId, activeBuild]);

  useEffect(() => {
    if (!activeSkillSet) return;
    const names = Array.from(
      new Set(activeSkillSet.groups.flatMap((g) => g.gems.map((gem) => gem.name)))
    ).filter((n) => n && !gemIcons[n]);
    if (names.length === 0) return;
    let cancelled = false;
    api
      .resolveGemIcons(names.slice(0, 24))
      .then((res) => {
        if (!cancelled && Object.keys(res).length > 0) {
          setGemIcons((prev) => ({ ...prev, ...res }));
        }
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [activeSkillSet]); // eslint-disable-line react-hooks/exhaustive-deps

  const completedSet = useMemo(
    () => new Set(activeBuild?.completedMilestones ?? []),
    [activeBuild]
  );

  return (
    <div className="space-y-2.5">
      {/* Live Zone Banner (when Client.txt watcher is active) */}
      {zoneState && (zoneState.watching || zoneState.currentZone) && (
        <div className="rounded-xl border border-indigo-500/35 bg-indigo-950/35 px-3 py-2">
          <div className="flex items-center justify-between gap-2 text-[11px]">
            <span className="flex items-center gap-1.5 font-semibold text-indigo-200 truncate">
              <MapPin className="h-3.5 w-3.5 shrink-0 text-indigo-400" />
              <span className="truncate">
                {zoneState.currentZone ?? "Waiting for zone change..."}
              </span>
            </span>
            <span className="shrink-0 font-mono text-[10px] text-indigo-300/80">
              {zoneState.currentActLabel ?? "Client.txt"}
              {zoneState.characterLevel ? ` · Lv ${zoneState.characterLevel}` : ""}
            </span>
          </div>

          {zoneState.matchingMilestones.length > 0 && (
            <div className="mt-2 space-y-1 border-t border-indigo-500/20 pt-1.5">
              {zoneState.matchingMilestones.map((m) => {
                const done = completedSet.has(m.id);
                return (
                  <button
                    key={m.id}
                    type="button"
                    disabled={!activeBuild}
                    onClick={() => activeBuild && onToggleMilestone(activeBuild.id, m.id)}
                    className={`flex w-full items-start gap-1.5 rounded-lg px-1.5 py-1 text-left text-[10px] transition-colors ${
                      done
                        ? "bg-emerald-950/40 text-emerald-300/75 line-through"
                        : "bg-amber-500/15 text-amber-200 hover:bg-amber-500/25"
                    } ${activeBuild ? "cursor-pointer" : "cursor-default"}`}
                  >
                    {done ? (
                      <CheckCircle2 className="mt-0.5 h-3 w-3 shrink-0 text-emerald-400" />
                    ) : (
                      <Circle className="mt-0.5 h-3 w-3 shrink-0 text-amber-400" />
                    )}
                    <div className="min-w-0 flex-1">
                      <div className="font-semibold">{m.reward}</div>
                      <div className="text-[9px] opacity-80">{m.objective}</div>
                    </div>
                  </button>
                );
              })}
            </div>
          )}
        </div>
      )}

      {!activeBuild ? (
        <div className="rounded-xl border border-dashed border-stone-800 py-8 px-4 text-center">
          <Compass className="mx-auto h-6 w-6 text-indigo-400/60" />
          <p className="mt-2 text-xs font-medium text-stone-300">No active PoB2 build</p>
          <p className="mt-1 text-[10px] text-stone-500">
            Import a Path of Building 2 code in the Dashboard → Build Guide tab to see gem links
            and leveling notes here.
          </p>
        </div>
      ) : (
        <>
          {/* Active Build Header */}
          <div className="rounded-xl border border-stone-800 bg-stone-900/70 px-3 py-2">
            <div className="flex items-center justify-between gap-2">
              <div className="min-w-0">
                <p className="truncate text-xs font-bold text-amber-200">{activeBuild.title}</p>
                <p className="text-[10px] text-stone-400">
                  {activeBuild.build.summary.ascendClassName ||
                    activeBuild.build.summary.className}{" "}
                  · Lv {activeBuild.build.summary.level || "?"}
                  {activeBuild.build.summary.spirit != null
                    ? ` · ${Math.round(activeBuild.build.summary.spirit)} Spirit`
                    : ""}
                </p>
              </div>
              {activeBuild.build.notes && (
                <button
                  type="button"
                  onClick={() => setShowNotes((v) => !v)}
                  className={`inline-flex items-center gap-1 rounded-md border px-2 py-1 text-[10px] font-medium cursor-pointer ${
                    showNotes
                      ? "border-amber-500/50 bg-amber-950/50 text-amber-200"
                      : "border-stone-700 bg-stone-950 text-stone-300 hover:text-stone-100"
                  }`}
                >
                  <FileText className="h-3 w-3" />
                  <span>Notes</span>
                </button>
              )}
            </div>
          </div>

          {showNotes && activeBuild.build.notes ? (
            <div className="rounded-xl border border-stone-800 bg-stone-950/85 p-2.5">
              <pre className="whitespace-pre-wrap font-sans text-[10px] leading-relaxed text-stone-300">
                {activeBuild.build.notes}
              </pre>
            </div>
          ) : (
            <>
              {/* Skill Set Switcher */}
              {skillSets.length > 1 && (
                <div className="flex flex-wrap gap-1">
                  {skillSets.map((ss) => {
                    const active = ss.id === activeSkillSet?.id;
                    return (
                      <button
                        key={ss.id}
                        type="button"
                        onClick={() => setSelectedSkillSetId(ss.id)}
                        className={`rounded-md border px-2 py-0.5 text-[10px] font-medium cursor-pointer ${
                          active
                            ? "border-amber-500/50 bg-amber-500/20 text-amber-200"
                            : "border-stone-800 bg-stone-900 text-stone-400 hover:text-stone-200"
                        }`}
                      >
                        {ss.title}
                      </button>
                    );
                  })}
                </div>
              )}

              {/* Compact Visual Gem Groups */}
              <div className="space-y-2">
                {(activeSkillSet?.groups ?? [])
                  .filter((g) => g.enabled && g.gems.length > 0)
                  .map((grp) => {
                    const enabledGems = grp.gems.filter((gem) => gem.enabled);
                    const primaryGem =
                      enabledGems.find((g) => !g.isSupport) ?? enabledGems[0] ?? null;
                    const supports = enabledGems.filter((g) => g !== primaryGem);
                    return (
                      <div
                        key={`${grp.index}-${grp.label}`}
                        className="rounded-none border border-outline-variant bg-surface-container-low/95 px-2.5 py-2 space-y-1.5"
                      >
                        <div className="flex items-center justify-between gap-2">
                          <div className="flex items-center gap-2 min-w-0">
                            {primaryGem && (
                              <GemIconTile
                                gem={primaryGem}
                                size="sm"
                                iconSrc={gemIcons[primaryGem.name]}
                              />
                            )}
                            <span className="truncate text-[11px] font-bold text-stone-100">
                              {grp.label}
                            </span>
                          </div>
                          <div className="flex items-center gap-1 shrink-0">
                            {supports.slice(0, 5).map((sg, idx) => (
                              <GemSocketCircle
                                key={idx}
                                gem={sg}
                                iconSrc={gemIcons[sg.name]}
                              />
                            ))}
                          </div>
                        </div>
                        {supports.length > 0 && (
                          <div className="flex flex-wrap gap-1 pt-0.5">
                            {supports.map((gem, idx) => (
                              <span
                                key={`${gem.name}-${idx}`}
                                className="inline-flex items-center gap-1 rounded border border-stone-800 bg-stone-950/90 px-1.5 py-0.5 text-[9.5px] text-stone-300"
                              >
                                <span className="truncate max-w-[130px]">{gem.name}</span>
                              </span>
                            ))}
                          </div>
                        )}
                      </div>
                    );
                  })}
              </div>
            </>
          )}
        </>
      )}
    </div>
  );
}
