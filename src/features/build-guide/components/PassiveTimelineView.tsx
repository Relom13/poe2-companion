import { useCallback, useEffect, useMemo, useState } from "react";
import {
  ChevronLeft,
  ChevronRight,
  ChevronsLeft,
  ChevronsRight,
  Download,
  ExternalLink,
  GitCompare,
  Loader2,
  RefreshCw,
  Search,
  Sparkles,
} from "lucide-react";
import { api } from "../../../core/bridge/tauriBridge";
import type { PassiveTreeDataset, PassiveTreeNode, TreeSpec } from "../../../core/types";
import { PassiveTreeCanvas } from "./PassiveTreeCanvas";

interface Props {
  specs: TreeSpec[];
  activeTreeSpecIndex: number;
}

type NodeListTab = "steps" | "notables" | "diff" | "all";

function normalizeName(s: string): string {
  return s.toLowerCase().replace(/[^a-z0-9]+/g, " ").trim();
}

export function PassiveTimelineView({ specs, activeTreeSpecIndex }: Props) {
  const [selectedSpecIdx, setSelectedSpecIdx] = useState<number>(() => {
    const found = specs.find((s) => s.index === activeTreeSpecIndex);
    return found ? found.index : specs[0]?.index ?? 0;
  });
  const [stepIndex, setStepIndex] = useState(0);
  const [searchQuery, setSearchQuery] = useState("");
  const [nodeTab, setNodeTab] = useState<NodeListTab>("steps");
  const [expanded, setExpanded] = useState(false);

  const [dataset, setDataset] = useState<PassiveTreeDataset | null>(null);
  const [loadingTree, setLoadingTree] = useState(false);
  const [treeError, setTreeError] = useState<string | null>(null);
  const [selectedNode, setSelectedNode] = useState<PassiveTreeNode | null>(null);
  const [focusedNodeId, setFocusedNodeId] = useState<number | null>(null);

  // Sync selected spec when switching builds
  useEffect(() => {
    const found = specs.find((s) => s.index === activeTreeSpecIndex);
    setSelectedSpecIdx(found ? found.index : specs[0]?.index ?? 0);
    setStepIndex(0);
    setSelectedNode(null);
    setFocusedNodeId(null);
  }, [specs, activeTreeSpecIndex]);

  const activeSpec = useMemo(
    () => specs.find((s) => s.index === selectedSpecIdx) ?? specs[0] ?? null,
    [specs, selectedSpecIdx]
  );

  const previousSpec = useMemo(() => {
    if (!activeSpec) return null;
    const pos = specs.findIndex((s) => s.index === activeSpec.index);
    return pos > 0 ? specs[pos - 1] : null;
  }, [specs, activeSpec]);

  const steps = activeSpec?.passiveSteps ?? [];
  const hasSteps = steps.length > 0;
  const clampedStep = Math.min(Math.max(stepIndex, 0), Math.max(steps.length - 1, 0));
  const currentStep = hasSteps ? steps[clampedStep] ?? null : null;

  // Keep side list tab sensible when switching between .build (steps) and PoB2 XML (nodeIds)
  useEffect(() => {
    if (hasSteps) {
      setNodeTab("steps");
    } else if (nodeTab === "steps") {
      setNodeTab("notables");
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [hasSteps, activeSpec?.index]);

  const loadTree = useCallback(
    async (forceRefresh = false) => {
      setLoadingTree(true);
      setTreeError(null);
      try {
        const ds = await api.loadPassiveTreeData(activeSpec?.treeVersion, forceRefresh);
        setDataset(ds);
      } catch (err) {
        setTreeError(String(err));
      } finally {
        setLoadingTree(false);
      }
    },
    [activeSpec?.treeVersion]
  );

  // Auto-load PoE 2 tree data (reads local disk cache first, downloads once if missing)
  useEffect(() => {
    if (specs.length === 0) return;
    loadTree(false);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [specs.length]);

  const nodeById = useMemo(() => {
    const map = new Map<number, PassiveTreeNode>();
    if (!dataset) return map;
    for (const n of dataset.nodes) map.set(n.id, n);
    return map;
  }, [dataset]);

  // Index node names for best-effort mapping of `.build` string steps onto real tree nodes
  const nodeByName = useMemo(() => {
    const map = new Map<string, PassiveTreeNode>();
    if (!dataset) return map;
    for (const n of dataset.nodes) {
      if (!n.name) continue;
      const key = normalizeName(n.name);
      if (!map.has(key)) map.set(key, n);
    }
    return map;
  }, [dataset]);

  const stepToTreeNodeId = useMemo(() => {
    const map = new Map<number, number>();
    if (!hasSteps || !dataset) return map;
    for (const st of steps) {
      const byLabel = nodeByName.get(normalizeName(st.label));
      if (byLabel) {
        map.set(st.step, byLabel.id);
        continue;
      }
      const numeric = Number(st.nodeId);
      if (Number.isInteger(numeric) && nodeById.has(numeric)) {
        map.set(st.step, numeric);
      }
    }
    return map;
  }, [hasSteps, dataset, steps, nodeByName, nodeById]);

  const stepOrderByNodeId = useMemo(() => {
    const map = new Map<number, number>();
    for (const [stepNum, nodeId] of stepToTreeNodeId.entries()) {
      if (!map.has(nodeId)) map.set(nodeId, stepNum);
    }
    return map;
  }, [stepToTreeNodeId]);

  // Allocated node IDs (either direct numeric IDs from PoB2 XML or matched .build steps)
  const allocatedIds = useMemo(() => {
    const set = new Set<number>();
    if (!activeSpec) return set;
    if (activeSpec.nodeIds.length > 0) {
      for (const id of activeSpec.nodeIds) set.add(id);
    } else if (hasSteps) {
      for (const nodeId of stepToTreeNodeId.values()) set.add(nodeId);
    }
    return set;
  }, [activeSpec, hasSteps, stepToTreeNodeId]);

  // Diff vs previous spec (PoB2 XML specs)
  const { addedIds, removedIds } = useMemo(() => {
    const added = new Set<number>();
    const removed = new Set<number>();
    if (!activeSpec || !previousSpec) return { addedIds: added, removedIds: removed };
    const prevSet = new Set(previousSpec.nodeIds);
    const currSet = new Set(activeSpec.nodeIds);
    for (const id of currSet) {
      if (!prevSet.has(id)) added.add(id);
    }
    for (const id of prevSet) {
      if (!currSet.has(id)) removed.add(id);
    }
    return { addedIds: added, removedIds: removed };
  }, [activeSpec, previousSpec]);

  // How many allocated IDs actually exist inside the loaded dataset
  const matchedAllocatedCount = useMemo(() => {
    if (!dataset) return 0;
    let count = 0;
    for (const id of allocatedIds) {
      if (nodeById.has(id)) count++;
    }
    return count;
  }, [dataset, allocatedIds, nodeById]);

  const stepStats = useMemo(() => {
    let ascendCount = 0;
    let attrCount = 0;
    for (const s of steps) {
      if (s.nodeId.startsWith("Ascendancy")) ascendCount++;
      if ((s.note ?? "").toLowerCase().includes("recommended")) attrCount++;
    }
    return { ascendCount, attrCount };
  }, [steps]);

  const allocatedSummary = useMemo(() => {
    let keystones = 0;
    let notables = 0;
    let sockets = 0;
    let ascendancy = 0;
    const importantNodes: PassiveTreeNode[] = [];
    const allMatchedNodes: PassiveTreeNode[] = [];
    for (const id of allocatedIds) {
      const n = nodeById.get(id);
      if (!n) continue;
      allMatchedNodes.push(n);
      if (n.kind === "keystone") {
        keystones++;
        importantNodes.push(n);
      } else if (n.kind === "notable" || n.kind === "ascendancyNotable") {
        notables++;
        importantNodes.push(n);
      } else if (n.kind === "socket") {
        sockets++;
        importantNodes.push(n);
      }
      if (n.ascendancyName) ascendancy++;
    }
    importantNodes.sort((a, b) => a.name.localeCompare(b.name));
    allMatchedNodes.sort((a, b) => a.name.localeCompare(b.name));
    return { keystones, notables, sockets, ascendancy, importantNodes, allMatchedNodes };
  }, [allocatedIds, nodeById]);

  const filteredSteps = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    if (!q) return steps;
    return steps.filter(
      (st) =>
        `#${st.step}`.includes(q) ||
        st.label.toLowerCase().includes(q) ||
        st.nodeId.toLowerCase().includes(q) ||
        (st.note ?? "").toLowerCase().includes(q)
    );
  }, [steps, searchQuery]);

  const filteredNodesList = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    let base: PassiveTreeNode[] = [];
    if (nodeTab === "notables") {
      base = allocatedSummary.importantNodes;
    } else if (nodeTab === "diff") {
      const out: PassiveTreeNode[] = [];
      for (const id of addedIds) {
        const n = nodeById.get(id);
        if (n) out.push(n);
      }
      for (const id of removedIds) {
        const n = nodeById.get(id);
        if (n) out.push(n);
      }
      base = out;
    } else {
      base = allocatedSummary.allMatchedNodes;
    }
    if (!q) return base;
    return base.filter(
      (n) =>
        n.name.toLowerCase().includes(q) ||
        (n.ascendancyName ?? "").toLowerCase().includes(q) ||
        (n.stats ?? []).some((s) => s.toLowerCase().includes(q))
    );
  }, [nodeTab, allocatedSummary, addedIds, removedIds, nodeById, searchQuery]);

  const handleSelectStep = (idx: number) => {
    setStepIndex(idx);
    const st = steps[idx];
    if (!st) return;
    const mappedId = stepToTreeNodeId.get(st.step);
    if (mappedId != null) {
      setFocusedNodeId(mappedId);
      setSelectedNode(nodeById.get(mappedId) ?? null);
    }
  };

  const handleSelectCanvasNode = (node: PassiveTreeNode | null) => {
    setSelectedNode(node);
    if (!node) return;
    const stepNum = stepOrderByNodeId.get(node.id);
    if (stepNum != null) {
      setStepIndex(stepNum - 1);
    }
  };

  const handleJumpToNode = (node: PassiveTreeNode) => {
    setSelectedNode(node);
    setFocusedNodeId(node.id);
  };

  if (specs.length === 0 || !activeSpec) {
    return (
      <div className="border border-dashed border-outline-variant bg-surface-container-low py-10 text-center text-xs text-stone-500">
        No passive tree specs found in this build.
      </div>
    );
  }

  return (
    <div className="space-y-3">
      {/* Top Toolbar: Spec Switcher + Search + Tree Data Controls */}
      <div className="border border-outline-variant bg-surface-container-low p-3 space-y-2.5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          {/* Spec Selector */}
          <div className="flex flex-wrap items-center gap-1.5">
            {specs.map((spec) => {
              const isSelected = spec.index === activeSpec.index;
              return (
                <button
                  key={`${spec.index}-${spec.title}`}
                  type="button"
                  onClick={() => {
                    setSelectedSpecIdx(spec.index);
                    setStepIndex(0);
                    setFocusedNodeId(null);
                  }}
                  className={`border px-2.5 py-1 text-xs font-medium cursor-pointer ${
                    isSelected
                      ? "border-primary bg-primary-container/25 text-primary"
                      : "border-outline-variant bg-surface-container-lowest text-stone-400 hover:text-stone-200"
                  }`}
                >
                  <span>{spec.title}</span>
                  <span className="ml-1.5 font-mono text-[10px] opacity-75">
                    ({spec.nodeCount})
                  </span>
                </button>
              );
            })}
          </div>

          {/* Right Actions */}
          <div className="flex flex-wrap items-center gap-1.5">
            <button
              type="button"
              onClick={() => loadTree(true)}
              disabled={loadingTree}
              title="Re-download PoE 2 tree.json from PathOfBuilding-PoE2"
              className="inline-flex items-center gap-1.5 border border-outline-variant bg-surface-container-lowest px-2.5 py-1 text-[11px] text-stone-300 hover:border-primary hover:text-primary disabled:opacity-50 cursor-pointer"
            >
              {loadingTree ? (
                <Loader2 className="h-3 w-3 animate-spin" />
              ) : dataset ? (
                <RefreshCw className="h-3 w-3" />
              ) : (
                <Download className="h-3 w-3" />
              )}
              <span>{dataset ? "Refresh Tree Data" : "Load PoE 2 Tree Data"}</span>
            </button>
            {activeSpec.url && (
              <button
                type="button"
                onClick={() =>
                  api.openExternalUrl(activeSpec.url!).catch((err) => setTreeError(String(err)))
                }
                className="inline-flex items-center gap-1.5 border border-sky-500/40 bg-sky-950/40 px-2.5 py-1 text-[11px] font-medium text-sky-200 hover:bg-sky-950/70 cursor-pointer"
              >
                <ExternalLink className="h-3 w-3" />
                <span>Open Planner URL</span>
              </button>
            )}
          </div>
        </div>

        {/* Metrics + Global Search Row */}
        <div className="flex flex-wrap items-center justify-between gap-2 border-t border-outline-variant pt-2.5">
          <div className="flex flex-wrap items-center gap-1.5 text-[11px] font-mono">
            <span className="border border-outline-variant bg-surface-container-lowest px-2 py-0.5 text-stone-200">
              v{activeSpec.treeVersion} · {activeSpec.nodeCount} nodes
            </span>
            {dataset && (
              <span
                className={`border px-2 py-0.5 ${
                  matchedAllocatedCount > 0
                    ? "border-emerald-500/40 bg-emerald-950/40 text-emerald-300"
                    : "border-amber-500/40 bg-amber-950/40 text-amber-200"
                }`}
              >
                {matchedAllocatedCount}/{allocatedIds.size || activeSpec.nodeCount} mapped on canvas
              </span>
            )}
            {activeSpec.socketCount > 0 && (
              <span className="border border-sky-500/35 bg-sky-950/35 px-2 py-0.5 text-sky-200">
                {activeSpec.socketCount} jewel socket(s)
              </span>
            )}
            {activeSpec.index > 0 && (
              <span className="inline-flex items-center gap-1 border border-emerald-500/35 bg-emerald-950/35 px-2 py-0.5 text-emerald-300">
                <GitCompare className="h-3 w-3" />+{activeSpec.addedSincePrevious}
                {activeSpec.removedSincePrevious > 0
                  ? ` / -${activeSpec.removedSincePrevious}`
                  : ""}
              </span>
            )}
            {hasSteps && stepStats.ascendCount > 0 && (
              <span className="border border-fuchsia-500/40 bg-fuchsia-950/35 px-2 py-0.5 text-fuchsia-200">
                Asc: {stepStats.ascendCount}
              </span>
            )}
          </div>

          <div className="relative">
            <Search className="pointer-events-none absolute left-2 top-1/2 h-3 w-3 -translate-y-1/2 text-stone-500" />
            <input
              type="text"
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder="Search nodes, stats, steps..."
              className="w-60 border border-outline-variant bg-surface-container-lowest pl-7 pr-2 py-1 text-[11px] text-stone-200 placeholder:text-stone-500 focus:border-primary"
            />
          </div>
        </div>
      </div>

      {/* Non-blocking status notices */}
      {treeError && (
        <div className="border border-amber-500/35 bg-amber-950/30 px-3 py-2 text-[11px] text-amber-200">
          {treeError}
        </div>
      )}
      {dataset && matchedAllocatedCount === 0 && allocatedIds.size > 0 && (
        <div className="border border-outline-variant bg-surface-container px-3 py-2 text-[11px] text-stone-300">
          Showing the full interactive PoE 2 passive tree ({dataset.source}). This build&apos;s node
          IDs did not match this tree version (for example, sample builds use placeholder IDs), so
          highlighted allocations are unavailable. You can still pan, zoom, and search the tree
          alongside the spec diff below.
        </div>
      )}

      {/* Split-View Main Area: Canvas + Side Timeline/Inspector Panel */}
      <div
        className={`grid gap-3 ${
          expanded ? "grid-cols-1" : "grid-cols-1 lg:grid-cols-[1fr_340px]"
        }`}
      >
        {/* LEFT: Interactive Pan/Zoom Tree Canvas */}
        <div className="min-w-0 space-y-2">
          {dataset ? (
            <PassiveTreeCanvas
              dataset={dataset}
              allocatedIds={allocatedIds}
              addedIds={addedIds}
              removedIds={removedIds}
              searchQuery={searchQuery}
              focusedNodeId={focusedNodeId}
              selectedNodeId={selectedNode?.id ?? null}
              stepOrderByNodeId={hasSteps ? stepOrderByNodeId : undefined}
              currentStepNumber={currentStep?.step ?? null}
              onSelectNode={handleSelectCanvasNode}
              expanded={expanded}
              onToggleExpand={() => setExpanded((v) => !v)}
              fitKey={`${activeSpec.index}-${matchedAllocatedCount}`}
            />
          ) : (
            <div className="flex h-[320px] flex-col items-center justify-center border border-dashed border-outline-variant bg-surface-container-lowest px-6 text-center">
              {loadingTree ? (
                <>
                  <Loader2 className="h-6 w-6 animate-spin text-primary" />
                  <p className="mt-2 text-xs font-medium text-stone-200">
                    Loading PoE 2 passive tree graph...
                  </p>
                  <p className="mt-1 text-[11px] text-stone-500">
                    Cached locally after the first download for 100% offline use.
                  </p>
                </>
              ) : (
                <>
                  <p className="text-xs font-medium text-stone-300">
                    Interactive PoE 2 passive tree canvas is offline
                  </p>
                  <p className="mt-1 text-[11px] text-stone-500">
                    Click &ldquo;Load PoE 2 Tree Data&rdquo; to cache the public
                    PathOfBuilding-PoE2 graph locally, or continue using the step timeline &amp;
                    spec diff panel.
                  </p>
                </>
              )}
            </div>
          )}

          {/* Dot Timeline Scrubber right below canvas for .build files */}
          {hasSteps && (
            <div className="border border-outline-variant bg-surface-container-low p-2.5 space-y-2">
              <div className="flex items-center gap-1.5">
                <ScrubBtn
                  title="First step"
                  disabled={clampedStep === 0}
                  onClick={() => handleSelectStep(0)}
                  icon={ChevronsLeft}
                />
                <ScrubBtn
                  title="Previous step"
                  disabled={clampedStep === 0}
                  onClick={() => handleSelectStep(Math.max(0, clampedStep - 1))}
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
                        onClick={() => handleSelectStep(idx)}
                        title={`#${s.step}: ${s.label}${s.note ? ` (${s.note})` : ""}`}
                        className={`shrink-0 rounded-full transition-all cursor-pointer ${
                          isCurrent
                            ? "h-3.5 w-3.5 bg-amber-400 ring-2 ring-amber-300/60"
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
                  onClick={() => handleSelectStep(Math.min(steps.length - 1, clampedStep + 1))}
                  icon={ChevronRight}
                />
                <ScrubBtn
                  title="Last step"
                  disabled={clampedStep >= steps.length - 1}
                  onClick={() => handleSelectStep(steps.length - 1)}
                  icon={ChevronsRight}
                />
              </div>

              {currentStep && (
                <div className="flex flex-wrap items-center justify-between gap-2 border border-primary/40 bg-amber-950/25 px-3 py-2">
                  <div className="flex items-center gap-2.5 min-w-0">
                    <span className="shrink-0 border border-primary/60 bg-surface-container-lowest px-2 py-0.5 font-mono text-xs font-bold text-primary">
                      #{currentStep.step}/{steps.length}
                    </span>
                    <div className="min-w-0">
                      <div className="flex flex-wrap items-center gap-1.5">
                        <span className="truncate text-xs font-bold text-stone-100">
                          {currentStep.label}
                        </span>
                        {currentStep.nodeId.startsWith("Ascendancy") && (
                          <span className="inline-flex items-center gap-0.5 border border-fuchsia-500/40 bg-fuchsia-950/60 px-1 py-0.5 text-[9px] font-semibold text-fuchsia-200">
                            <Sparkles className="h-2.5 w-2.5" />
                            Asc
                          </span>
                        )}
                      </div>
                      <p className="truncate font-mono text-[10px] text-stone-500">
                        {currentStep.nodeId}
                      </p>
                    </div>
                  </div>
                  {currentStep.note && (
                    <span className="border border-rose-500/40 bg-rose-950/45 px-2 py-0.5 text-[10px] font-semibold text-rose-200">
                      {currentStep.note}
                    </span>
                  )}
                </div>
              )}
            </div>
          )}
        </div>

        {/* RIGHT: Side Inspector + Timeline / Node List */}
        <div className="flex min-w-0 flex-col gap-3">
          {/* Selected Node Inspector */}
          {selectedNode && (
            <div className="exile-brackets border border-primary/50 bg-surface-container-low p-3 space-y-2">
              <div className="flex items-start justify-between gap-2">
                <div>
                  <h4 className="text-xs font-bold text-primary leading-tight">
                    {selectedNode.name || `Node #${selectedNode.id}`}
                  </h4>
                  <p className="mt-0.5 font-mono text-[10px] text-stone-500">
                    ID {selectedNode.id} · {selectedNode.kind}
                    {selectedNode.ascendancyName ? ` · ${selectedNode.ascendancyName}` : ""}
                  </p>
                </div>
                <button
                  type="button"
                  onClick={() => setSelectedNode(null)}
                  className="text-[10px] text-stone-500 hover:text-stone-200 cursor-pointer"
                >
                  Clear
                </button>
              </div>
              {selectedNode.stats && selectedNode.stats.length > 0 ? (
                <ul className="space-y-1 border-t border-outline-variant pt-2 text-[11px] leading-snug text-stone-200">
                  {selectedNode.stats.map((stat, i) => (
                    <li key={i}>{stat}</li>
                  ))}
                </ul>
              ) : (
                <p className="text-[11px] text-stone-500">No stat lines listed for this node.</p>
              )}
            </div>
          )}

          {/* Side List Panel */}
          <div className="flex flex-1 flex-col border border-outline-variant bg-surface-container-low overflow-hidden">
            {/* Tabs */}
            <div className="flex items-center border-b border-outline-variant bg-surface-container-lowest">
              {hasSteps && (
                <SideTabBtn
                  active={nodeTab === "steps"}
                  onClick={() => setNodeTab("steps")}
                  label={`Steps (${steps.length})`}
                />
              )}
              {dataset && matchedAllocatedCount > 0 && (
                <>
                  <SideTabBtn
                    active={nodeTab === "notables"}
                    onClick={() => setNodeTab("notables")}
                    label={`Key (${allocatedSummary.importantNodes.length})`}
                  />
                  {previousSpec && (
                    <SideTabBtn
                      active={nodeTab === "diff"}
                      onClick={() => setNodeTab("diff")}
                      label={`Diff (${addedIds.size + removedIds.size})`}
                    />
                  )}
                  <SideTabBtn
                    active={nodeTab === "all"}
                    onClick={() => setNodeTab("all")}
                    label={`All (${allocatedSummary.allMatchedNodes.length})`}
                  />
                </>
              )}
            </div>

            {/* Body */}
            <div className="max-h-[420px] flex-1 overflow-y-auto p-2 space-y-1">
              {nodeTab === "steps" && hasSteps ? (
                filteredSteps.length === 0 ? (
                  <p className="py-6 text-center text-[11px] text-stone-500">
                    No steps match &ldquo;{searchQuery}&rdquo;.
                  </p>
                ) : (
                  filteredSteps.map((st) => {
                    const isSelected = st.step - 1 === clampedStep;
                    const isAsc = st.nodeId.startsWith("Ascendancy");
                    const isMapped = stepToTreeNodeId.has(st.step);
                    return (
                      <button
                        key={`${st.step}-${st.nodeId}`}
                        type="button"
                        onClick={() => handleSelectStep(st.step - 1)}
                        className={`flex w-full items-center justify-between gap-2 border px-2 py-1.5 text-left text-[11px] cursor-pointer ${
                          isSelected
                            ? "border-primary bg-amber-950/35 text-amber-100"
                            : "border-outline-variant/60 bg-surface-container-lowest hover:border-outline"
                        }`}
                      >
                        <div className="flex items-center gap-1.5 min-w-0">
                          <span
                            className={`shrink-0 px-1 py-0.5 font-mono text-[9px] font-semibold ${
                              isAsc
                                ? "bg-fuchsia-950/80 text-fuchsia-300"
                                : "bg-surface-container-high text-primary"
                            }`}
                          >
                            #{st.step}
                          </span>
                          <span className="truncate font-medium text-stone-100">{st.label}</span>
                        </div>
                        <div className="flex shrink-0 items-center gap-1">
                          {isMapped && (
                            <span
                              title="Located on tree canvas"
                              className="h-1.5 w-1.5 rounded-full bg-emerald-400"
                            />
                          )}
                          {st.note && (
                            <span className="border border-rose-500/35 bg-rose-950/45 px-1 text-[9px] text-rose-200">
                              {st.note.replace("recommended", "rec.")}
                            </span>
                          )}
                        </div>
                      </button>
                    );
                  })
                )
              ) : dataset && matchedAllocatedCount > 0 ? (
                filteredNodesList.length === 0 ? (
                  <p className="py-6 text-center text-[11px] text-stone-500">
                    No nodes match this filter.
                  </p>
                ) : (
                  filteredNodesList.map((n) => {
                    const isAdded = addedIds.has(n.id);
                    const isRemoved = removedIds.has(n.id);
                    const isSelected = selectedNode?.id === n.id;
                    return (
                      <button
                        key={n.id}
                        type="button"
                        onClick={() => handleJumpToNode(n)}
                        className={`flex w-full items-center justify-between gap-2 border px-2 py-1.5 text-left text-[11px] cursor-pointer ${
                          isSelected
                            ? "border-primary bg-amber-950/35"
                            : "border-outline-variant/60 bg-surface-container-lowest hover:border-outline"
                        }`}
                      >
                        <div className="min-w-0">
                          <div className="flex items-center gap-1.5">
                            <span className="truncate font-medium text-stone-100">
                              {n.name || `Node #${n.id}`}
                            </span>
                          </div>
                          <p className="truncate text-[9px] font-mono text-stone-500">
                            {n.kind}
                            {n.ascendancyName ? ` · ${n.ascendancyName}` : ""}
                          </p>
                        </div>
                        {isAdded && (
                          <span className="shrink-0 font-mono text-[9px] text-emerald-300">
                            +NEW
                          </span>
                        )}
                        {isRemoved && (
                          <span className="shrink-0 font-mono text-[9px] text-rose-300">
                            -REM
                          </span>
                        )}
                      </button>
                    );
                  })
                )
              ) : (
                /* Spec Comparison Fallback Summary */
                <div className="space-y-2 p-1">
                  {specs.map((spec) => (
                    <button
                      key={`${spec.index}-${spec.title}`}
                      type="button"
                      onClick={() => setSelectedSpecIdx(spec.index)}
                      className={`w-full border p-2.5 text-left space-y-1.5 cursor-pointer ${
                        spec.index === activeSpec.index
                          ? "border-primary bg-amber-950/20"
                          : "border-outline-variant bg-surface-container-lowest hover:border-outline"
                      }`}
                    >
                      <div className="flex items-center justify-between gap-2">
                        <span className="text-xs font-bold text-stone-100">{spec.title}</span>
                        {spec.index === activeTreeSpecIndex && (
                          <span className="bg-primary/20 px-1 py-0.5 font-mono text-[9px] font-semibold text-primary">
                            Active
                          </span>
                        )}
                      </div>
                      <p className="font-mono text-[10px] text-stone-400">
                        v{spec.treeVersion} · {spec.nodeCount} nodes
                        {spec.socketCount > 0 ? ` · ${spec.socketCount} socket(s)` : ""}
                      </p>
                      {spec.index > 0 && (
                        <div className="flex flex-wrap gap-1.5 font-mono text-[10px]">
                          <span className="text-emerald-300">
                            +{spec.addedSincePrevious} new
                          </span>
                          {spec.removedSincePrevious > 0 && (
                            <span className="text-rose-300">
                              -{spec.removedSincePrevious} respecced
                            </span>
                          )}
                        </div>
                      )}
                    </button>
                  ))}
                </div>
              )}
            </div>
          </div>
        </div>
      </div>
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
      className="flex h-7 w-7 shrink-0 items-center justify-center border border-outline-variant bg-surface-container-lowest text-stone-300 hover:border-primary hover:text-primary disabled:opacity-30 cursor-pointer"
    >
      <Icon className="h-3.5 w-3.5" />
    </button>
  );
}

function SideTabBtn({
  active,
  onClick,
  label,
}: {
  active: boolean;
  onClick: () => void;
  label: string;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`flex-1 px-2 py-1.5 font-mono text-[10px] font-medium cursor-pointer border-b-2 ${
        active
          ? "border-primary bg-surface-container-low text-primary"
          : "border-transparent text-stone-500 hover:text-stone-200"
      }`}
    >
      {label}
    </button>
  );
}
