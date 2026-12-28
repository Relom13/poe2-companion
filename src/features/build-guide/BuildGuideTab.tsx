import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  Circle,
  ChevronsDownUp,
  ChevronsUpDown,
  Compass,
  FileText,
  FolderSearch,
  Gem,
  GitBranch,
  Layers,
  MapPin,
  Plus,
  Radio,
  Shield,
  Sparkles,
  Trash2,
  Upload,
} from "lucide-react";
import {
  api,
  emitOverlayBuildFocus,
  onBuildLibraryUpdated,
  onZoneChanged,
} from "../../core/bridge/tauriBridge";
import type {
  AppConfig,
  BuildLibraryState,
  CampaignMilestone,
  SavedBuildEntry,
  ZoneTrackerState,
} from "../../core/types";
import { SAMPLE_POB2_XML } from "./samplePob2";
import { GemIconTile, GemSocketCircle, getGemTheme } from "./components/GemVisuals";
import { GearPaperDollView } from "./components/GearPaperDollView";
import { PassiveTimelineView } from "./components/PassiveTimelineView";

type SubTab = "gems" | "tree" | "gear" | "notes" | "campaign";

interface Props {
  config: AppConfig | null;
  onConfigPatch: (patch: Partial<AppConfig>) => void;
}

function formatNumber(n: number | null | undefined): string {
  if (n == null || !Number.isFinite(n)) return "—";
  if (Math.abs(n) >= 1_000_000) return `${(n / 1_000_000).toFixed(2)}M`;
  if (Math.abs(n) >= 10_000) return `${(n / 1_000).toFixed(1)}k`;
  return Math.round(n).toLocaleString();
}

function rewardBadgeClass(rewardType: string): string {
  switch (rewardType) {
    case "spirit":
      return "border-amber-500/40 bg-amber-950/50 text-amber-200";
    case "passive":
      return "border-emerald-500/40 bg-emerald-950/50 text-emerald-300";
    case "resistance":
      return "border-sky-500/40 bg-sky-950/50 text-sky-300";
    case "ascendancy":
      return "border-fuchsia-500/40 bg-fuchsia-950/50 text-fuchsia-300";
    case "life":
      return "border-rose-500/40 bg-rose-950/50 text-rose-300";
    default:
      return "border-stone-700 bg-stone-900 text-stone-300";
  }
}

export function BuildGuideTab({ config, onConfigPatch }: Props) {
  const [library, setLibrary] = useState<BuildLibraryState>({
    activeBuildId: null,
    builds: [],
  });
  const [milestones, setMilestones] = useState<CampaignMilestone[]>([]);
  const [zoneState, setZoneState] = useState<ZoneTrackerState | null>(null);
  const [subTab, setSubTab] = useState<SubTab>("gems");

  const [importOpen, setImportOpen] = useState(false);
  const [importCode, setImportCode] = useState("");
  const [importTitle, setImportTitle] = useState("");
  const [importing, setImporting] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  const [selectedSkillSetId, setSelectedSkillSetId] = useState<string | null>(null);
  const [selectedItemSetId, setSelectedItemSetId] = useState<string | null>(null);
  const [selectedActFilter, setSelectedActFilter] = useState<number | "all">("all");
  const [collapsedGroups, setCollapsedGroups] = useState<Record<string, boolean>>({});
  const [gemIcons, setGemIcons] = useState<Record<string, string>>({});
  const [logPathDraft, setLogPathDraft] = useState(config?.clientLogPath ?? "");
  const fileInputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    setLogPathDraft(config?.clientLogPath ?? "");
  }, [config?.clientLogPath]);

  const flashStatus = useCallback((msg: string) => {
    setStatusMsg(msg);
    window.setTimeout(() => setStatusMsg(null), 3500);
  }, []);

  useEffect(() => {
    Promise.all([
      api.getBuildLibrary(),
      api.getCampaignMilestones(),
      api.getZoneTrackerState(),
    ])
      .then(([lib, ms, zs]) => {
        setLibrary(lib);
        setMilestones(ms);
        setZoneState(zs);
      })
      .catch((err) => setErrorMsg(String(err)));

    const unlistenLib = onBuildLibraryUpdated(setLibrary);
    const unlistenZone = onZoneChanged(setZoneState);
    return () => {
      unlistenLib.then((fn) => fn());
      unlistenZone.then((fn) => fn());
    };
  }, []);

  const activeBuild: SavedBuildEntry | null = useMemo(() => {
    if (library.builds.length === 0) return null;
    if (library.activeBuildId) {
      const found = library.builds.find((b) => b.id === library.activeBuildId);
      if (found) return found;
    }
    return library.builds[0];
  }, [library]);

  useEffect(() => {
    setSelectedSkillSetId(activeBuild?.build.activeSkillSetId ?? null);
    setSelectedItemSetId(activeBuild?.build.activeItemSetId ?? null);
  }, [activeBuild?.id, activeBuild?.build.activeSkillSetId, activeBuild?.build.activeItemSetId]);

  const activeSkillSet = useMemo(() => {
    const sets = activeBuild?.build.skillSets ?? [];
    if (sets.length === 0) return null;
    return sets.find((s) => s.id === selectedSkillSetId) ?? sets[0];
  }, [activeBuild, selectedSkillSetId]);

  // Lazily fetch & disk-cache real gem icons from poe2db.tw for the active skill set.
  useEffect(() => {
    if (!activeSkillSet) return;
    const uniqueNames = Array.from(
      new Set(activeSkillSet.groups.flatMap((g) => g.gems.map((gem) => gem.name)))
    ).filter((name) => name && !gemIcons[name]);
    if (uniqueNames.length === 0) return;

    let cancelled = false;
    (async () => {
      for (let i = 0; i < uniqueNames.length; i += 24) {
        if (cancelled) break;
        const batch = uniqueNames.slice(i, i + 24);
        try {
          const resolved = await api.resolveGemIcons(batch);
          if (!cancelled && Object.keys(resolved).length > 0) {
            setGemIcons((prev) => ({ ...prev, ...resolved }));
          }
        } catch {
          // Silently fall back to themed vector icons when offline.
        }
      }
    })();

    return () => {
      cancelled = true;
    };
  }, [activeSkillSet]); // eslint-disable-line react-hooks/exhaustive-deps

  const completedSet = useMemo(
    () => new Set(activeBuild?.completedMilestones ?? []),
    [activeBuild]
  );

  const handleImport = async (codeOverride?: string, titleOverride?: string) => {
    const payload = (codeOverride ?? importCode).trim();
    if (!payload) {
      setErrorMsg("Paste a Path of Building 2 export string (or XML) first.");
      return;
    }
    setImporting(true);
    setErrorMsg(null);
    try {
      const next = await api.importPob2Code(
        payload,
        (titleOverride ?? importTitle).trim() || undefined
      );
      setLibrary(next);
      setImportCode("");
      setImportTitle("");
      setImportOpen(false);
      flashStatus("Imported Path of Building 2 build offline.");
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setImporting(false);
    }
  };

  const handleFileUpload = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = "";
    if (!file) return;
    try {
      const text = await file.text();
      const baseName = file.name.replace(/\.(build|json|xml|txt)$/i, "");
      await handleImport(text, baseName);
    } catch (err) {
      setErrorMsg(`Failed to read build file: ${String(err)}`);
    }
  };

  const handleSelectBuild = async (buildId: string) => {
    setErrorMsg(null);
    try {
      const next = await api.setActiveBuild(buildId);
      setLibrary(next);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleDeleteBuild = async (buildId: string) => {
    setErrorMsg(null);
    try {
      const next = await api.deleteSavedBuild(buildId);
      setLibrary(next);
      flashStatus("Removed build from library.");
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleToggleMilestone = async (milestoneId: string) => {
    if (!activeBuild) return;
    try {
      const next = await api.toggleBuildMilestone(activeBuild.id, milestoneId);
      setLibrary(next);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleDetectClientLog = async () => {
    setErrorMsg(null);
    try {
      const detected = await api.detectClientLogPath();
      if (detected) {
        setLogPathDraft(detected);
        onConfigPatch({ clientLogPath: detected, clientLogEnabled: true });
        flashStatus(`Detected PoE 2 log: ${detected}`);
      } else {
        setErrorMsg(
          "Could not auto-detect PoE 2 Client.txt in default Steam/GGG folders. Paste the full path manually."
        );
      }
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleSendToOverlay = async () => {
    try {
      await emitOverlayBuildFocus();
      await api.toggleOverlayWindow();
      flashStatus("Opened Build Guide in Overlay.");
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const filteredMilestones = useMemo(() => {
    if (selectedActFilter === "all") return milestones;
    return milestones.filter((m) => m.act === selectedActFilter);
  }, [milestones, selectedActFilter]);

  const matchingZoneIds = useMemo(
    () => new Set((zoneState?.matchingMilestones ?? []).map((m) => m.id)),
    [zoneState]
  );

  return (
    <div className="mx-auto max-w-5xl space-y-4">
      {/* Top Header & Actions */}
      <div className="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-stone-800 bg-stone-900/50 p-4">
        <div>
          <div className="flex items-center gap-2">
            <Compass className="h-4 w-4 text-indigo-400" />
            <h2 className="text-base font-bold text-stone-100">
              Build &amp; Leveling Guide (Path of Building 2)
            </h2>
          </div>
          <p className="mt-0.5 text-xs text-stone-400">
            100% offline PoB2 decoder &amp; PoE 2 <code className="text-stone-300">.build</code>{" "}
            importer + passive shared read-only <code className="text-stone-300">Client.txt</code>{" "}
            zone tracking.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <input
            ref={fileInputRef}
            type="file"
            accept=".build,.json,.xml,.txt"
            onChange={handleFileUpload}
            className="hidden"
          />
          <button
            type="button"
            onClick={() => fileInputRef.current?.click()}
            disabled={importing}
            className="inline-flex items-center gap-1.5 rounded-lg border border-emerald-500/40 bg-emerald-950/50 px-3 py-1.5 text-xs font-medium text-emerald-200 hover:bg-emerald-900/50 cursor-pointer"
          >
            <Upload className="h-3.5 w-3.5" />
            <span>Load .build / .xml File</span>
          </button>
          <button
            type="button"
            onClick={() => setImportOpen((v) => !v)}
            className="inline-flex items-center gap-1.5 rounded-lg border border-amber-500/40 bg-amber-950/50 px-3 py-1.5 text-xs font-medium text-amber-200 hover:bg-amber-900/50 cursor-pointer"
          >
            <Plus className="h-3.5 w-3.5" />
            <span>Paste Code</span>
          </button>
          <button
            type="button"
            onClick={() => handleImport(SAMPLE_POB2_XML, "Sample: Lightning Arrow Deadeye")}
            disabled={importing}
            className="inline-flex items-center gap-1.5 rounded-lg border border-stone-700 bg-stone-900 px-3 py-1.5 text-xs text-stone-300 hover:border-indigo-500/40 hover:text-indigo-200 cursor-pointer"
          >
            <Sparkles className="h-3.5 w-3.5 text-indigo-400" />
            <span>Load Sample Build</span>
          </button>
          {activeBuild && (
            <button
              type="button"
              onClick={handleSendToOverlay}
              className="inline-flex items-center gap-1.5 rounded-lg border border-indigo-500/40 bg-indigo-950/50 px-3 py-1.5 text-xs font-medium text-indigo-200 hover:bg-indigo-900/50 cursor-pointer"
            >
              <Layers className="h-3.5 w-3.5" />
              <span>Show in Overlay</span>
            </button>
          )}
        </div>
      </div>

      {errorMsg && (
        <div className="rounded-xl border border-rose-500/40 bg-rose-950/40 px-4 py-2.5 text-xs text-rose-200">
          {errorMsg}
        </div>
      )}
      {statusMsg && (
        <div className="rounded-xl border border-emerald-500/40 bg-emerald-950/40 px-4 py-2.5 text-xs text-emerald-200">
          {statusMsg}
        </div>
      )}

      {/* PoB2 Import Panel */}
      {(importOpen || library.builds.length === 0) && (
        <div className="rounded-2xl border border-amber-500/30 bg-stone-900/60 p-4 space-y-3">
          <div className="flex items-center justify-between">
            <h3 className="text-xs font-bold uppercase tracking-wider text-amber-300">
              Import Path of Building 2 Export Code
            </h3>
            {library.builds.length > 0 && (
              <button
                type="button"
                onClick={() => setImportOpen(false)}
                className="text-[11px] text-stone-400 hover:text-stone-200 cursor-pointer"
              >
                Close
              </button>
            )}
          </div>
          <div className="grid gap-2.5 sm:grid-cols-3">
            <input
              type="text"
              value={importTitle}
              onChange={(e) => setImportTitle(e.target.value)}
              placeholder="Optional custom title (auto-detected if empty)"
              className="sm:col-span-3 rounded-lg border border-stone-700 bg-stone-950 px-3 py-2 text-xs text-stone-100 placeholder:text-stone-500 focus:border-amber-500 focus:outline-none"
            />
            <textarea
              rows={4}
              value={importCode}
              onChange={(e) => setImportCode(e.target.value)}
              placeholder="Paste a Path of Building 2 export code (eJx...), raw PoB2 XML, or PoE 2 .build JSON here. Decoded 100% offline in Rust."
              className="sm:col-span-3 rounded-lg border border-stone-700 bg-stone-950 px-3 py-2 font-mono text-[11px] text-stone-200 placeholder:text-stone-500 focus:border-amber-500 focus:outline-none"
            />
          </div>
          <div className="flex items-center justify-between">
            <span className="text-[11px] text-stone-500">
              In PoB2: Import/Export Build → Generate → Copy → Paste here.
            </span>
            <button
              type="button"
              onClick={() => handleImport()}
              disabled={importing || !importCode.trim()}
              className="rounded-lg bg-amber-500 px-4 py-1.5 text-xs font-semibold text-stone-950 hover:bg-amber-400 disabled:opacity-40 cursor-pointer"
            >
              {importing ? "Decoding..." : "Decode & Save Build"}
            </button>
          </div>
        </div>
      )}

      {/* Saved Builds Bar */}
      {library.builds.length > 0 && (
        <div className="flex flex-wrap items-center gap-2">
          {library.builds.map((b) => {
            const isActive = b.id === activeBuild?.id;
            return (
              <div
                key={b.id}
                className={`inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-xs transition-colors ${
                  isActive
                    ? "border-amber-500/50 bg-amber-500/15 text-amber-200"
                    : "border-stone-800 bg-stone-900/60 text-stone-400 hover:text-stone-200"
                }`}
              >
                <button
                  type="button"
                  onClick={() => handleSelectBuild(b.id)}
                  className="font-medium cursor-pointer"
                >
                  {b.title}
                </button>
                <button
                  type="button"
                  title="Delete build"
                  onClick={() => handleDeleteBuild(b.id)}
                  className="rounded p-0.5 text-stone-500 hover:text-rose-400 cursor-pointer"
                >
                  <Trash2 className="h-3 w-3" />
                </button>
              </div>
            );
          })}
        </div>
      )}

      {/* Live Zone Banner */}
      {zoneState && (zoneState.watching || zoneState.currentZone || zoneState.error) && (
        <div className="rounded-xl border border-indigo-500/35 bg-indigo-950/30 px-4 py-2.5 flex flex-wrap items-center justify-between gap-2 text-xs">
          <div className="flex items-center gap-2">
            <Radio
              className={`h-3.5 w-3.5 ${
                zoneState.watching ? "text-emerald-400 animate-pulse" : "text-stone-500"
              }`}
            />
            <span className="font-semibold text-indigo-200">
              {zoneState.currentZone
                ? `Current Zone: ${zoneState.currentZone}`
                : zoneState.error ?? "Watching Client.txt (enter a zone in PoE 2)"}
            </span>
            {zoneState.currentActLabel && (
              <span className="rounded bg-indigo-900/70 px-1.5 py-0.5 text-[10px] text-indigo-200">
                {zoneState.currentActLabel}
              </span>
            )}
            {zoneState.characterLevel && (
              <span className="font-mono text-[11px] text-stone-300">
                {zoneState.characterName ? `${zoneState.characterName} · ` : ""}Lv{" "}
                {zoneState.characterLevel}
              </span>
            )}
          </div>
          {zoneState.matchingMilestones.length > 0 && (
            <span className="rounded-md border border-amber-500/40 bg-amber-950/60 px-2 py-0.5 text-[11px] font-semibold text-amber-200">
              Permanent Reward Here: {zoneState.matchingMilestones[0].reward}
            </span>
          )}
        </div>
      )}

      {/* Active Build Summary + Sub-tabs */}
      {activeBuild && (
        <>
          <div className="rounded-2xl border border-stone-800 bg-stone-900/50 p-4 space-y-3">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div>
                <h3 className="text-base font-bold text-amber-200">{activeBuild.title}</h3>
                <p className="text-xs text-stone-400">
                  {activeBuild.build.summary.className}
                  {activeBuild.build.summary.ascendClassName
                    ? ` → ${activeBuild.build.summary.ascendClassName}`
                    : ""}{" "}
                  · Level {activeBuild.build.summary.level || "?"} ·{" "}
                  {activeBuild.build.skillSets.length} skill set(s) ·{" "}
                  {activeBuild.build.treeSpecs.length} tree spec(s)
                </p>
              </div>
              <div className="flex flex-wrap gap-1.5 text-[11px] font-mono">
                <StatPill label="DPS" value={formatNumber(activeBuild.build.summary.totalDps)} tone="amber" />
                <StatPill label="Life" value={formatNumber(activeBuild.build.summary.life)} tone="rose" />
                <StatPill label="ES" value={formatNumber(activeBuild.build.summary.energyShield)} tone="sky" />
                <StatPill label="Spirit" value={formatNumber(activeBuild.build.summary.spirit)} tone="emerald" />
                <StatPill
                  label="Res"
                  value={`${formatNumber(activeBuild.build.summary.fireRes)}/${formatNumber(
                    activeBuild.build.summary.coldRes
                  )}/${formatNumber(activeBuild.build.summary.lightningRes)}/${formatNumber(
                    activeBuild.build.summary.chaosRes
                  )}`}
                  tone="stone"
                />
              </div>
            </div>

            {/* Sub-navigation */}
            <div className="flex flex-wrap gap-1.5 border-t border-stone-800 pt-3">
              <SubTabBtn active={subTab === "gems"} onClick={() => setSubTab("gems")} icon={Gem} label="Gems & Links" />
              <SubTabBtn active={subTab === "tree"} onClick={() => setSubTab("tree")} icon={GitBranch} label={`Passive Tree (${activeBuild.build.treeSpecs.length})`} />
              <SubTabBtn active={subTab === "gear"} onClick={() => setSubTab("gear")} icon={Shield} label="Gear & Slots" />
              <SubTabBtn active={subTab === "notes"} onClick={() => setSubTab("notes")} icon={FileText} label="Notes" />
              <SubTabBtn
                active={subTab === "campaign"}
                onClick={() => setSubTab("campaign")}
                icon={MapPin}
                label={`Campaign & Client.txt (${activeBuild.completedMilestones.length}/${milestones.length})`}
              />
            </div>
          </div>

          {/* SUB-TAB: GEMS & LINKS */}
          {subTab === "gems" && (
            <div className="space-y-3">
              {/* Top Bar: Skill Set Switcher + Expand/Collapse All */}
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex flex-wrap items-center gap-1.5">
                  {activeBuild.build.skillSets.length > 1 && (
                    <>
                      <span className="text-[11px] font-medium text-stone-400 mr-1">
                        Skill Set:
                      </span>
                      {activeBuild.build.skillSets.map((ss) => (
                        <button
                          key={ss.id}
                          type="button"
                          onClick={() => setSelectedSkillSetId(ss.id)}
                          className={`rounded-lg border px-2.5 py-1 text-xs font-medium cursor-pointer ${
                            ss.id === activeSkillSet?.id
                              ? "border-amber-500/50 bg-amber-950/50 text-amber-200"
                              : "border-stone-800 bg-stone-900 text-stone-400 hover:text-stone-200"
                          }`}
                        >
                          {ss.title}
                        </button>
                      ))}
                    </>
                  )}
                  {activeSkillSet && (
                    <span className="text-[11px] text-stone-500">
                      {activeSkillSet.groups.length} skill group(s)
                    </span>
                  )}
                </div>

                {activeSkillSet && activeSkillSet.groups.length > 0 && (
                  <button
                    type="button"
                    onClick={() => {
                      const allCollapsed = activeSkillSet.groups.every(
                        (g) => collapsedGroups[`${g.index}-${g.label}`]
                      );
                      if (allCollapsed) {
                        setCollapsedGroups({});
                      } else {
                        const next: Record<string, boolean> = {};
                        for (const g of activeSkillSet.groups) {
                          next[`${g.index}-${g.label}`] = true;
                        }
                        setCollapsedGroups(next);
                      }
                    }}
                    className="inline-flex items-center gap-1.5 rounded-lg border border-stone-700 bg-stone-900 px-2.5 py-1 text-[11px] text-stone-300 hover:border-amber-500/40 hover:text-stone-100 cursor-pointer"
                  >
                    {activeSkillSet.groups.every(
                      (g) => collapsedGroups[`${g.index}-${g.label}`]
                    ) ? (
                      <>
                        <ChevronsUpDown className="h-3.5 w-3.5" />
                        <span>Expand All</span>
                      </>
                    ) : (
                      <>
                        <ChevronsDownUp className="h-3.5 w-3.5" />
                        <span>Collapse All</span>
                      </>
                    )}
                  </button>
                )}
              </div>

              {!activeSkillSet || activeSkillSet.groups.length === 0 ? (
                <div className="rounded-xl border border-dashed border-stone-800 py-8 text-center text-xs text-stone-500">
                  No skill gem groups found in this PoB2 export.
                </div>
              ) : (
                <div className="space-y-2.5">
                  {(() => {
                    const labelCounts = new Map<string, number>();
                    const labelSeen = new Map<string, number>();
                    for (const g of activeSkillSet.groups) {
                      labelCounts.set(g.label, (labelCounts.get(g.label) ?? 0) + 1);
                    }
                    return activeSkillSet.groups.map((grp) => {
                      const key = `${grp.index}-${grp.label}`;
                      const isCollapsed = Boolean(collapsedGroups[key]);
                      const seen = (labelSeen.get(grp.label) ?? 0) + 1;
                      labelSeen.set(grp.label, seen);
                      const showDuplicateIdx = (labelCounts.get(grp.label) ?? 0) > 1;

                      const primaryGem =
                        grp.gems.find((g) => !g.isSupport && g.enabled) ??
                        grp.gems[0] ??
                        null;
                      const linkedGems = grp.gems.filter((g) => g !== primaryGem);
                      const socketSlots: ((typeof linkedGems)[number] | null)[] = [];
                      for (let i = 0; i < Math.max(5, linkedGems.length); i++) {
                        socketSlots.push(linkedGems[i] ?? null);
                      }

                      return (
                        <div
                          key={key}
                          className={`overflow-hidden rounded-xl border transition-colors ${
                            grp.enabled
                              ? "border-stone-800 bg-[#171614]"
                              : "border-stone-800/50 bg-stone-950/40 opacity-55"
                          }`}
                        >
                          {/* Collapsible Header Row (PoE-Vault / In-Game inspired) */}
                          <button
                            type="button"
                            onClick={() =>
                              setCollapsedGroups((prev) => ({
                                ...prev,
                                [key]: !prev[key],
                              }))
                            }
                            className="flex w-full flex-wrap items-center justify-between gap-3 px-4 py-3 text-left hover:bg-stone-800/35 transition-colors cursor-pointer"
                          >
                            <div className="flex items-center gap-3.5 min-w-0">
                              {primaryGem && (
                                <GemIconTile
                                  gem={primaryGem}
                                  size="lg"
                                  iconSrc={gemIcons[primaryGem.name]}
                                />
                              )}
                              <div className="min-w-0">
                                <div className="flex flex-wrap items-center gap-2">
                                  <span className="text-sm font-bold text-stone-100">
                                    {grp.label}
                                  </span>
                                  {showDuplicateIdx && (
                                    <span className="rounded bg-stone-800 px-1.5 py-0.5 font-mono text-[10px] text-stone-400">
                                      #{seen}
                                    </span>
                                  )}
                                  {primaryGem && (
                                    <span className="text-xs font-medium text-stone-400">
                                      (Lv. {primaryGem.level}
                                      {primaryGem.quality > 0 ? ` / ${primaryGem.quality}%` : ""})
                                    </span>
                                  )}
                                  {!grp.enabled && (
                                    <span className="rounded bg-stone-800 px-1.5 py-0.5 text-[10px] text-stone-500">
                                      Disabled
                                    </span>
                                  )}
                                </div>
                                <div className="mt-0.5 flex flex-wrap items-center gap-2 text-[11px] text-stone-500">
                                  {grp.slot && (
                                    <span className="font-mono text-[10px] text-stone-400">
                                      {grp.slot}
                                    </span>
                                  )}
                                  <span>{linkedGems.length} linked gem(s)</span>
                                </div>
                              </div>
                            </div>

                            {/* Right Side: Circular Socket Link Preview + Chevron */}
                            <div className="flex items-center gap-3 shrink-0">
                              <div className="hidden sm:flex items-center gap-1.5">
                                <GemSocketCircle
                                  gem={primaryGem}
                                  primary
                                  iconSrc={primaryGem ? gemIcons[primaryGem.name] : undefined}
                                />
                                <div className="h-[2px] w-2 rounded-full bg-stone-700" />
                                <div className="flex items-center gap-1.5">
                                  {socketSlots.slice(0, 5).map((sg, idx) => (
                                    <GemSocketCircle
                                      key={idx}
                                      gem={sg}
                                      iconSrc={sg ? gemIcons[sg.name] : undefined}
                                    />
                                  ))}
                                </div>
                              </div>
                              {isCollapsed ? (
                                <ChevronDown className="h-4 w-4 text-stone-400" />
                              ) : (
                                <ChevronUp className="h-4 w-4 text-stone-400" />
                              )}
                            </div>
                          </button>

                          {/* Expanded Body: Support Gem Icon Cards */}
                          {!isCollapsed && linkedGems.length > 0 && (
                            <div className="border-t border-stone-800/80 bg-[#12110f]/75 px-4 py-3">
                              <div className="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-5">
                                {linkedGems.map((gem, idx) => {
                                  const theme = getGemTheme(gem);
                                  return (
                                    <div
                                      key={`${gem.name}-${idx}`}
                                      className={`flex items-center gap-2.5 rounded-lg border px-2.5 py-2 transition-colors ${
                                        !gem.enabled
                                          ? "border-stone-800 bg-stone-950/60 opacity-45 line-through"
                                          : "border-stone-700/80 bg-stone-900/90 hover:border-stone-600"
                                      }`}
                                    >
                                      <GemIconTile
                                        gem={gem}
                                        size="md"
                                        iconSrc={gemIcons[gem.name]}
                                      />
                                      <div className="min-w-0 flex-1">
                                        <p className="truncate text-[11px] font-semibold text-stone-100">
                                          {gem.name}
                                        </p>
                                        <div className="mt-0.5 flex items-center gap-1.5">
                                          <span
                                            className={`rounded border px-1 text-[8px] font-bold uppercase leading-tight ${theme.attrBadgeClass}`}
                                          >
                                            {gem.isSupport ? "SUP" : "ACT"}
                                          </span>
                                          <span className="font-mono text-[9px] text-stone-500">
                                            Lv {gem.level}
                                            {gem.quality > 0 ? `/${gem.quality}%` : ""}
                                          </span>
                                        </div>
                                      </div>
                                    </div>
                                  );
                                })}
                              </div>
                            </div>
                          )}
                        </div>
                      );
                    });
                  })()}
                </div>
              )}
            </div>
          )}

          {/* SUB-TAB: PASSIVE TREE SPECS */}
          {subTab === "tree" && (
            <PassiveTimelineView
              specs={activeBuild.build.treeSpecs}
              activeTreeSpecIndex={activeBuild.build.activeTreeSpec}
            />
          )}

          {/* SUB-TAB: GEAR & SLOTS */}
          {subTab === "gear" && (
            <GearPaperDollView
              itemSets={activeBuild.build.itemSets}
              selectedItemSetId={selectedItemSetId}
              onSelectItemSet={setSelectedItemSetId}
              summary={activeBuild.build.summary}
            />
          )}

          {/* SUB-TAB: NOTES */}
          {subTab === "notes" && (
            <div className="rounded-2xl border border-stone-800 bg-stone-900/50 p-4">
              {activeBuild.build.notes ? (
                <pre className="whitespace-pre-wrap font-sans text-xs leading-relaxed text-stone-200">
                  {activeBuild.build.notes}
                </pre>
              ) : (
                <p className="text-xs text-stone-500">
                  This PoB2 export does not contain build notes.
                </p>
              )}
            </div>
          )}

          {/* SUB-TAB: CAMPAIGN & CLIENT.TXT TRACKER */}
          {subTab === "campaign" && (
            <div className="space-y-4">
              {/* Passive Client.txt Config Card */}
              <div className="rounded-2xl border border-stone-800 bg-stone-900/50 p-4 space-y-3 text-xs">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div>
                    <h4 className="font-bold text-stone-100">
                      Passive Client.txt Zone Tracker (Zero-Ban Shared Read-Only)
                    </h4>
                    <p className="text-[11px] text-stone-400">
                      Opens <code className="text-stone-300">LatestClient.txt</code> /{" "}
                      <code className="text-stone-300">Client.txt</code> with{" "}
                      <code>FILE_SHARE_READ | WRITE | DELETE</code> so PoE 2 is never locked.
                    </p>
                  </div>
                  <label className="inline-flex items-center gap-2 cursor-pointer">
                    <span className="text-stone-300">Enable Tracker</span>
                    <input
                      type="checkbox"
                      checked={Boolean(config?.clientLogEnabled)}
                      onChange={(e) =>
                        onConfigPatch({ clientLogEnabled: e.target.checked })
                      }
                      className="h-4 w-4 accent-indigo-500"
                    />
                  </label>
                </div>

                <div className="flex flex-wrap gap-2">
                  <input
                    type="text"
                    value={logPathDraft}
                    onChange={(e) => setLogPathDraft(e.target.value)}
                    onBlur={() => {
                      const trimmed = logPathDraft.trim();
                      if (trimmed !== (config?.clientLogPath ?? "")) {
                        onConfigPatch({ clientLogPath: trimmed });
                      }
                    }}
                    placeholder="C:\Program Files (x86)\Steam\steamapps\common\Path of Exile 2\logs\LatestClient.txt"
                    className="min-w-[260px] flex-1 rounded-lg border border-stone-700 bg-stone-950 px-3 py-1.5 font-mono text-[11px] text-stone-200 focus:border-indigo-500 focus:outline-none"
                  />
                  <button
                    type="button"
                    onClick={handleDetectClientLog}
                    className="inline-flex items-center gap-1.5 rounded-lg border border-indigo-500/40 bg-indigo-950/50 px-3 py-1.5 text-xs font-medium text-indigo-200 hover:bg-indigo-900/50 cursor-pointer"
                  >
                    <FolderSearch className="h-3.5 w-3.5" />
                    <span>Auto-Detect</span>
                  </button>
                </div>
              </div>

              {/* Act Filter */}
              <div className="flex flex-wrap items-center gap-1.5">
                {(["all", 1, 2, 3] as const).map((act) => (
                  <button
                    key={String(act)}
                    type="button"
                    onClick={() => setSelectedActFilter(act)}
                    className={`rounded-lg border px-3 py-1 text-xs font-medium cursor-pointer ${
                      selectedActFilter === act
                        ? "border-amber-500/50 bg-amber-950/50 text-amber-200"
                        : "border-stone-800 bg-stone-900 text-stone-400 hover:text-stone-200"
                    }`}
                  >
                    {act === "all" ? "All Acts (1–3)" : `Act ${act}`}
                  </button>
                ))}
              </div>

              {/* Milestones Checklist */}
              <div className="space-y-2">
                {filteredMilestones.map((m) => {
                  const done = completedSet.has(m.id);
                  const isCurrentZone = matchingZoneIds.has(m.id);
                  return (
                    <button
                      key={m.id}
                      type="button"
                      onClick={() => handleToggleMilestone(m.id)}
                      className={`flex w-full items-start justify-between gap-3 rounded-xl border px-3.5 py-2.5 text-left transition-colors cursor-pointer ${
                        isCurrentZone
                          ? "border-indigo-400/70 bg-indigo-950/40 shadow-[0_0_12px_rgba(99,102,241,0.2)]"
                          : done
                          ? "border-emerald-500/25 bg-emerald-950/15 opacity-70"
                          : "border-stone-800 bg-stone-900/50 hover:border-stone-700"
                      }`}
                    >
                      <div className="flex items-start gap-2.5 min-w-0">
                        {done ? (
                          <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
                        ) : (
                          <Circle className="mt-0.5 h-4 w-4 shrink-0 text-stone-500" />
                        )}
                        <div className="min-w-0">
                          <div className="flex flex-wrap items-center gap-1.5 text-xs">
                            <span className="font-mono text-[10px] text-stone-500">
                              {m.actLabel}
                            </span>
                            <span className="font-semibold text-stone-100">{m.zone}</span>
                            {isCurrentZone && (
                              <span className="rounded bg-indigo-500/25 px-1.5 py-0.5 text-[9px] font-bold uppercase text-indigo-200">
                                You Are Here
                              </span>
                            )}
                          </div>
                          <p
                            className={`mt-0.5 text-[11px] ${
                              done ? "text-stone-500 line-through" : "text-stone-400"
                            }`}
                          >
                            {m.objective}
                          </p>
                        </div>
                      </div>
                      <span
                        className={`shrink-0 rounded-md border px-2 py-0.5 text-[10px] font-semibold ${rewardBadgeClass(
                          m.rewardType
                        )}`}
                      >
                        {m.reward}
                      </span>
                    </button>
                  );
                })}
              </div>
            </div>
          )}
        </>
      )}
    </div>
  );
}

function StatPill({
  label,
  value,
  tone,
}: {
  label: string;
  value: string;
  tone: "amber" | "rose" | "sky" | "emerald" | "stone";
}) {
  const cls = {
    amber: "border-amber-500/30 bg-amber-950/40 text-amber-200",
    rose: "border-rose-500/30 bg-rose-950/40 text-rose-200",
    sky: "border-sky-500/30 bg-sky-950/40 text-sky-200",
    emerald: "border-emerald-500/30 bg-emerald-950/40 text-emerald-200",
    stone: "border-stone-700 bg-stone-950 text-stone-300",
  }[tone];
  return (
    <span className={`rounded-md border px-2 py-0.5 ${cls}`}>
      <span className="opacity-65 mr-1">{label}</span>
      <span className="font-semibold">{value}</span>
    </span>
  );
}

function SubTabBtn({
  active,
  onClick,
  icon: Icon,
  label,
}: {
  active: boolean;
  onClick: () => void;
  icon: typeof Gem;
  label: string;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 text-xs font-medium transition-colors cursor-pointer ${
        active
          ? "border-amber-500/40 bg-amber-500/15 text-amber-200"
          : "border-stone-800 bg-stone-950/70 text-stone-400 hover:text-stone-200"
      }`}
    >
      <Icon className="h-3.5 w-3.5" />
      <span>{label}</span>
    </button>
  );
}
