import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  Crosshair,
  Eye,
  EyeOff,
  Maximize2,
  Minimize2,
  ZoomIn,
  ZoomOut,
} from "lucide-react";
import type { PassiveTreeDataset, PassiveTreeNode } from "../../../core/types";

interface Props {
  dataset: PassiveTreeDataset;
  allocatedIds: Set<number>;
  addedIds?: Set<number>;
  removedIds?: Set<number>;
  searchQuery?: string;
  focusedNodeId?: number | null;
  selectedNodeId?: number | null;
  stepOrderByNodeId?: Map<number, number>;
  currentStepNumber?: number | null;
  onSelectNode?: (node: PassiveTreeNode | null) => void;
  expanded?: boolean;
  onToggleExpand?: () => void;
  fitKey?: string | number;
}

interface Camera {
  cx: number; // world x at center of canvas
  cy: number; // world y at center of canvas
  zoom: number; // pixels per world unit
}

const COLORS = {
  bg: "#130d07",
  bgGrid: "#221a13",
  edgeBase: "rgba(130, 108, 86, 0.22)",
  edgeAlloc: "#ffb870",
  edgeAdded: "#4ade80",
  edgeRemoved: "rgba(248, 137, 126, 0.55)",
  edgeAsc: "rgba(192, 132, 252, 0.28)",
  nodeNormal: "#5c4d3f",
  nodeNotable: "#8c7258",
  nodeKeystone: "#c2ac99",
  nodeSocket: "#3b5d73",
  nodeAsc: "#6b3d7a",
  nodeAscNotable: "#a855f7",
  nodeClassStart: "#a18d7d",
  alloc: "#ffb870",
  allocCore: "#fff3e0",
  added: "#4ade80",
  removed: "#f8897e",
  search: "#81cfff",
  focus: "#fbbf24",
  ascAlloc: "#e879f9",
};

function baseRadius(kind: PassiveTreeNode["kind"]): number {
  switch (kind) {
    case "classStart":
      return 74;
    case "keystone":
      return 62;
    case "ascendancyStart":
      return 52;
    case "notable":
    case "ascendancyNotable":
      return 48;
    case "socket":
      return 46;
    case "ascendancy":
      return 34;
    default:
      return 28;
  }
}

export function PassiveTreeCanvas({
  dataset,
  allocatedIds,
  addedIds,
  removedIds,
  searchQuery = "",
  focusedNodeId = null,
  selectedNodeId = null,
  stepOrderByNodeId,
  currentStepNumber = null,
  onSelectNode,
  expanded = false,
  onToggleExpand,
  fitKey,
}: Props) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const cameraRef = useRef<Camera>({ cx: 0, cy: 0, zoom: 0.04 });
  const dragRef = useRef<{
    active: boolean;
    moved: boolean;
    startX: number;
    startY: number;
    startCx: number;
    startCy: number;
  }>({ active: false, moved: false, startX: 0, startY: 0, startCx: 0, startCy: 0 });
  const rafRef = useRef<number | null>(null);

  const [size, setSize] = useState({ width: 800, height: 500 });
  const [hoveredNode, setHoveredNode] = useState<PassiveTreeNode | null>(null);
  const [hoverPos, setHoverPos] = useState<{ x: number; y: number }>({ x: 0, y: 0 });
  const [showUnallocated, setShowUnallocated] = useState(true);
  const [zoomPct, setZoomPct] = useState(4);

  // Fast node lookup map
  const nodeById = useMemo(() => {
    const map = new Map<number, PassiveTreeNode>();
    for (const n of dataset.nodes) {
      map.set(n.id, n);
    }
    return map;
  }, [dataset.nodes]);

  const searchMatches = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    const set = new Set<number>();
    if (!q) return set;
    for (const n of dataset.nodes) {
      if (n.isOnlyImage) continue;
      if (
        n.name.toLowerCase().includes(q) ||
        (n.ascendancyName && n.ascendancyName.toLowerCase().includes(q)) ||
        (n.stats && n.stats.some((s) => s.toLowerCase().includes(q)))
      ) {
        set.add(n.id);
      }
    }
    return set;
  }, [dataset.nodes, searchQuery]);

  const draw = useCallback(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const dpr = window.devicePixelRatio || 1;
    const width = canvas.width / dpr;
    const height = canvas.height / dpr;
    const cam = cameraRef.current;

    ctx.save();
    ctx.scale(dpr, dpr);

    // 1. Background
    ctx.fillStyle = COLORS.bg;
    ctx.fillRect(0, 0, width, height);

    // Subtle radial depth vignette
    const grad = ctx.createRadialGradient(
      width * 0.5,
      height * 0.5,
      Math.min(width, height) * 0.1,
      width * 0.5,
      height * 0.5,
      Math.max(width, height) * 0.72
    );
    grad.addColorStop(0, "rgba(49, 40, 33, 0.22)");
    grad.addColorStop(1, "rgba(10, 6, 3, 0.55)");
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, width, height);

    // Transform into world coords
    const toScreenX = (wx: number) => (wx - cam.cx) * cam.zoom + width * 0.5;
    const toScreenY = (wy: number) => (wy - cam.cy) * cam.zoom + height * 0.5;

    const halfW = (width * 0.5) / cam.zoom + 300;
    const halfH = (height * 0.5) / cam.zoom + 300;
    const visMinX = cam.cx - halfW;
    const visMaxX = cam.cx + halfW;
    const visMinY = cam.cy - halfH;
    const visMaxY = cam.cy + halfH;

    // 2. Subtle world-space concentric guide rings around origin
    if (cam.zoom > 0.015) {
      ctx.strokeStyle = "rgba(83, 68, 54, 0.18)";
      ctx.lineWidth = 1;
      for (const r of [1800, 3800, 6000, 8200]) {
        ctx.beginPath();
        ctx.arc(toScreenX(0), toScreenY(0), r * cam.zoom, 0, Math.PI * 2);
        ctx.stroke();
      }
    }

    // 3. Draw Edges (batched by visual state for crisp 60fps rendering)
    const baseEdgePath = new Path2D();
    const ascEdgePath = new Path2D();
    const allocEdgePath = new Path2D();
    const addedEdgePath = new Path2D();
    const removedEdgePath = new Path2D();

    for (let i = 0; i < dataset.edges.length; i++) {
      const [aId, bId] = dataset.edges[i];
      const a = nodeById.get(aId);
      const b = nodeById.get(bId);
      if (!a || !b || a.isOnlyImage || b.isOnlyImage) continue;

      if (
        (a.x < visMinX && b.x < visMinX) ||
        (a.x > visMaxX && b.x > visMaxX) ||
        (a.y < visMinY && b.y < visMinY) ||
        (a.y > visMaxY && b.y > visMaxY)
      ) {
        continue;
      }

      const aAlloc = allocatedIds.has(aId);
      const bAlloc = allocatedIds.has(bId);
      const aAdd = addedIds?.has(aId) ?? false;
      const bAdd = addedIds?.has(bId) ?? false;
      const aRem = removedIds?.has(aId) ?? false;
      const bRem = removedIds?.has(bId) ?? false;

      const x1 = toScreenX(a.x);
      const y1 = toScreenY(a.y);
      const x2 = toScreenX(b.x);
      const y2 = toScreenY(b.y);

      if (aRem || bRem) {
        removedEdgePath.moveTo(x1, y1);
        removedEdgePath.lineTo(x2, y2);
      } else if (aAlloc && bAlloc) {
        if (aAdd || bAdd) {
          addedEdgePath.moveTo(x1, y1);
          addedEdgePath.lineTo(x2, y2);
        } else {
          allocEdgePath.moveTo(x1, y1);
          allocEdgePath.lineTo(x2, y2);
        }
      } else if (showUnallocated) {
        if (a.ascendancyName || b.ascendancyName) {
          ascEdgePath.moveTo(x1, y1);
          ascEdgePath.lineTo(x2, y2);
        } else {
          baseEdgePath.moveTo(x1, y1);
          baseEdgePath.lineTo(x2, y2);
        }
      }
    }

    if (showUnallocated) {
      ctx.strokeStyle = COLORS.edgeBase;
      ctx.lineWidth = Math.max(0.75, Math.min(2.2, 22 * cam.zoom));
      ctx.stroke(baseEdgePath);

      ctx.strokeStyle = COLORS.edgeAsc;
      ctx.lineWidth = Math.max(0.75, Math.min(2.0, 20 * cam.zoom));
      ctx.stroke(ascEdgePath);
    }

    ctx.strokeStyle = COLORS.edgeRemoved;
    ctx.lineWidth = Math.max(1.25, Math.min(3.0, 32 * cam.zoom));
    ctx.setLineDash([4, 4]);
    ctx.stroke(removedEdgePath);
    ctx.setLineDash([]);

    ctx.strokeStyle = COLORS.edgeAlloc;
    ctx.lineWidth = Math.max(1.8, Math.min(4.2, 42 * cam.zoom));
    ctx.stroke(allocEdgePath);

    ctx.strokeStyle = COLORS.edgeAdded;
    ctx.lineWidth = Math.max(2.0, Math.min(4.5, 46 * cam.zoom));
    ctx.stroke(addedEdgePath);

    // 4. Draw Nodes
    const showLabelsZoom = cam.zoom >= 0.11;
    const showNotableLabelsZoom = cam.zoom >= 0.055;

    for (let i = 0; i < dataset.nodes.length; i++) {
      const n = dataset.nodes[i];
      if (n.isOnlyImage) continue;
      if (n.x < visMinX || n.x > visMaxX || n.y < visMinY || n.y > visMaxY) continue;

      const isAlloc = allocatedIds.has(n.id);
      const isAdded = addedIds?.has(n.id) ?? false;
      const isRemoved = removedIds?.has(n.id) ?? false;
      const isMatch = searchMatches.has(n.id);
      const isHover = hoveredNode?.id === n.id;
      const isSelected = selectedNodeId === n.id || focusedNodeId === n.id;
      const stepNum = stepOrderByNodeId?.get(n.id);
      const isCurrentStep =
        currentStepNumber != null && stepNum != null && stepNum === currentStepNumber;
      const isPastStep =
        currentStepNumber != null && stepNum != null && stepNum <= currentStepNumber;

      if (!showUnallocated && !isAlloc && !isRemoved && !isMatch && !isSelected) {
        continue;
      }

      const sx = toScreenX(n.x);
      const sy = toScreenY(n.y);
      const r = Math.max(
        isAlloc || isMatch || isSelected ? 2.6 : 1.5,
        Math.min(baseRadius(n.kind) * cam.zoom * 1.15, n.kind === "normal" ? 13 : 24)
      );

      // Search glow ring
      if (isMatch) {
        ctx.beginPath();
        ctx.arc(sx, sy, r + 5, 0, Math.PI * 2);
        ctx.strokeStyle = COLORS.search;
        ctx.lineWidth = 2;
        ctx.stroke();
      }

      // Focus / current step reticle
      if (isCurrentStep || isSelected) {
        ctx.beginPath();
        ctx.arc(sx, sy, r + 6, 0, Math.PI * 2);
        ctx.strokeStyle = COLORS.focus;
        ctx.lineWidth = 2.2;
        ctx.stroke();
        ctx.beginPath();
        ctx.arc(sx, sy, r + 10, 0, Math.PI * 2);
        ctx.strokeStyle = "rgba(251, 191, 36, 0.35)";
        ctx.lineWidth = 1.5;
        ctx.stroke();
      }

      // Determine fill & stroke
      let fill = COLORS.nodeNormal;
      let stroke = "#2b221a";
      let lineW = 1;

      if (isRemoved) {
        fill = "rgba(248, 137, 126, 0.25)";
        stroke = COLORS.removed;
        lineW = 1.6;
      } else if (isAdded) {
        fill = COLORS.added;
        stroke = "#052e16";
        lineW = 1.6;
      } else if (isAlloc) {
        const isAsc = Boolean(n.ascendancyName);
        if (currentStepNumber != null && stepNum != null && !isPastStep) {
          fill = isAsc ? "rgba(232, 121, 249, 0.45)" : "rgba(255, 184, 112, 0.45)";
          stroke = isAsc ? COLORS.ascAlloc : COLORS.alloc;
        } else {
          fill = isAsc ? COLORS.ascAlloc : COLORS.alloc;
          stroke = COLORS.allocCore;
        }
        lineW = n.kind === "keystone" || n.kind === "notable" ? 2 : 1.4;
      } else {
        switch (n.kind) {
          case "classStart":
            fill = COLORS.nodeClassStart;
            stroke = "#efe0d4";
            lineW = 1.5;
            break;
          case "keystone":
            fill = COLORS.nodeKeystone;
            stroke = "#534436";
            lineW = 1.5;
            break;
          case "notable":
            fill = COLORS.nodeNotable;
            stroke = "#534436";
            break;
          case "ascendancyNotable":
            fill = COLORS.nodeAscNotable;
            stroke = "#3b154c";
            break;
          case "ascendancy":
          case "ascendancyStart":
            fill = COLORS.nodeAsc;
            break;
          case "socket":
            fill = COLORS.nodeSocket;
            stroke = "#81cfff";
            break;
          default:
            fill = COLORS.nodeNormal;
        }
      }

      if (isHover) {
        stroke = "#fff7ed";
        lineW = 2.4;
      }

      ctx.fillStyle = fill;
      ctx.strokeStyle = stroke;
      ctx.lineWidth = lineW;

      if (n.kind === "keystone") {
        // Diamond / rotated square for Keystones
        const kr = r * 1.15;
        ctx.beginPath();
        ctx.moveTo(sx, sy - kr);
        ctx.lineTo(sx + kr, sy);
        ctx.lineTo(sx, sy + kr);
        ctx.lineTo(sx - kr, sy);
        ctx.closePath();
        ctx.fill();
        ctx.stroke();
      } else if (n.kind === "socket") {
        // Sharp square for Jewel Sockets
        const sr = r * 0.92;
        ctx.beginPath();
        ctx.rect(sx - sr, sy - sr, sr * 2, sr * 2);
        ctx.fill();
        ctx.stroke();
      } else {
        ctx.beginPath();
        ctx.arc(sx, sy, r, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();
      }

      // Notable / Keystone inner ring
      if (isAlloc && (n.kind === "notable" || n.kind === "keystone" || n.kind === "ascendancyNotable")) {
        ctx.beginPath();
        ctx.arc(sx, sy, Math.max(1, r * 0.45), 0, Math.PI * 2);
        ctx.fillStyle = "#19120c";
        ctx.fill();
      }

      // Labels at higher zoom
      const shouldLabel =
        n.name &&
        (isHover ||
          isCurrentStep ||
          (showNotableLabelsZoom &&
            (n.kind === "keystone" ||
              n.kind === "classStart" ||
              ((n.kind === "notable" || n.kind === "ascendancyNotable") && (isAlloc || showLabelsZoom)))));

      if (shouldLabel) {
        ctx.font =
          n.kind === "keystone" || n.kind === "classStart"
            ? "600 11px Inter, sans-serif"
            : "500 10px Inter, sans-serif";
        ctx.textAlign = "center";
        ctx.textBaseline = "top";
        const labelText = stepNum != null ? `#${stepNum} ${n.name}` : n.name;
        const tw = ctx.measureText(labelText).width;
        const lx = sx;
        const ly = sy + r + 4;
        ctx.fillStyle = "rgba(19, 13, 7, 0.86)";
        ctx.fillRect(lx - tw * 0.5 - 3, ly - 1, tw + 6, 13);
        ctx.fillStyle = isCurrentStep
          ? COLORS.focus
          : isAlloc
          ? "#f6d9bc"
          : "#c2ac99";
        ctx.fillText(labelText, lx, ly);
      }
    }

    ctx.restore();
  }, [
    dataset,
    nodeById,
    allocatedIds,
    addedIds,
    removedIds,
    searchMatches,
    hoveredNode,
    selectedNodeId,
    focusedNodeId,
    stepOrderByNodeId,
    currentStepNumber,
    showUnallocated,
  ]);

  const scheduleDraw = useCallback(() => {
    if (rafRef.current != null) return;
    rafRef.current = window.requestAnimationFrame(() => {
      rafRef.current = null;
      draw();
    });
  }, [draw]);

  const fitBounds = useCallback(
    (onlyAllocated: boolean) => {
      let minX = Infinity;
      let maxX = -Infinity;
      let minY = Infinity;
      let maxY = -Infinity;
      let found = false;

      if (onlyAllocated && allocatedIds.size > 0) {
        for (const id of allocatedIds) {
          const n = nodeById.get(id);
          if (!n || n.isOnlyImage) continue;
          found = true;
          if (n.x < minX) minX = n.x;
          if (n.x > maxX) maxX = n.x;
          if (n.y < minY) minY = n.y;
          if (n.y > maxY) maxY = n.y;
        }
      }

      if (!found) {
        minX = dataset.minX;
        maxX = dataset.maxX;
        minY = dataset.minY;
        maxY = dataset.maxY;
      }

      const spanX = Math.max(800, maxX - minX);
      const spanY = Math.max(800, maxY - minY);
      const pad = onlyAllocated ? 1.28 : 1.08;
      const zoomX = size.width / (spanX * pad);
      const zoomY = size.height / (spanY * pad);
      const zoom = Math.max(0.015, Math.min(0.35, Math.min(zoomX, zoomY)));

      cameraRef.current = {
        cx: (minX + maxX) * 0.5,
        cy: (minY + maxY) * 0.5,
        zoom,
      };
      setZoomPct(Math.round(zoom * 100));
      scheduleDraw();
    },
    [allocatedIds, dataset, nodeById, size.height, size.width, scheduleDraw]
  );

  // Resize observer
  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    const ro = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const w = Math.max(200, Math.floor(entry.contentRect.width));
        const h = Math.max(200, Math.floor(entry.contentRect.height));
        setSize({ width: w, height: h });
      }
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  // Update canvas backing buffer on resize
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const dpr = window.devicePixelRatio || 1;
    canvas.width = Math.floor(size.width * dpr);
    canvas.height = Math.floor(size.height * dpr);
    scheduleDraw();
  }, [size, scheduleDraw]);

  // Fit on initial load or spec switch
  useEffect(() => {
    if (size.width <= 0 || size.height <= 0) return;
    fitBounds(allocatedIds.size > 0);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [dataset.version, fitKey]);

  // Pan smoothly to focusedNodeId when requested from timeline/list
  useEffect(() => {
    if (focusedNodeId == null) return;
    const n = nodeById.get(focusedNodeId);
    if (!n) return;
    cameraRef.current = {
      cx: n.x,
      cy: n.y,
      zoom: Math.max(cameraRef.current.zoom, 0.095),
    };
    setZoomPct(Math.round(cameraRef.current.zoom * 100));
    scheduleDraw();
  }, [focusedNodeId, nodeById, scheduleDraw]);

  // Redraw when visual state changes
  useEffect(() => {
    scheduleDraw();
  }, [scheduleDraw]);

  const findNodeAt = useCallback(
    (clientX: number, clientY: number): PassiveTreeNode | null => {
      const canvas = canvasRef.current;
      if (!canvas) return null;
      const rect = canvas.getBoundingClientRect();
      const sx = clientX - rect.left;
      const sy = clientY - rect.top;
      const cam = cameraRef.current;
      const wx = (sx - size.width * 0.5) / cam.zoom + cam.cx;
      const wy = (sy - size.height * 0.5) / cam.zoom + cam.cy;

      let closest: PassiveTreeNode | null = null;
      let bestDistSq = Infinity;
      const hitRadiusWorld = Math.max(85, 16 / cam.zoom);
      const maxSq = hitRadiusWorld * hitRadiusWorld;

      for (let i = 0; i < dataset.nodes.length; i++) {
        const n = dataset.nodes[i];
        if (n.isOnlyImage) continue;
        if (
          !showUnallocated &&
          !allocatedIds.has(n.id) &&
          !(removedIds?.has(n.id) ?? false) &&
          !searchMatches.has(n.id)
        ) {
          continue;
        }
        const dx = n.x - wx;
        const dy = n.y - wy;
        const dSq = dx * dx + dy * dy;
        if (dSq < maxSq && dSq < bestDistSq) {
          bestDistSq = dSq;
          closest = n;
        }
      }
      return closest;
    },
    [dataset.nodes, size.width, size.height, showUnallocated, allocatedIds, removedIds, searchMatches]
  );

  const handlePointerDown = (e: React.PointerEvent<HTMLCanvasElement>) => {
    if (e.button !== 0) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    dragRef.current = {
      active: true,
      moved: false,
      startX: e.clientX,
      startY: e.clientY,
      startCx: cameraRef.current.cx,
      startCy: cameraRef.current.cy,
    };
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLCanvasElement>) => {
    const rect = e.currentTarget.getBoundingClientRect();
    setHoverPos({ x: e.clientX - rect.left, y: e.clientY - rect.top });

    if (dragRef.current.active) {
      const dx = e.clientX - dragRef.current.startX;
      const dy = e.clientY - dragRef.current.startY;
      if (Math.abs(dx) > 3 || Math.abs(dy) > 3) {
        dragRef.current.moved = true;
      }
      cameraRef.current.cx = dragRef.current.startCx - dx / cameraRef.current.zoom;
      cameraRef.current.cy = dragRef.current.startCy - dy / cameraRef.current.zoom;
      scheduleDraw();
      return;
    }

    const hit = findNodeAt(e.clientX, e.clientY);
    if (hit?.id !== hoveredNode?.id) {
      setHoveredNode(hit);
    }
  };

  const handlePointerUp = (e: React.PointerEvent<HTMLCanvasElement>) => {
    const wasMoved = dragRef.current.moved;
    dragRef.current.active = false;
    try {
      e.currentTarget.releasePointerCapture(e.pointerId);
    } catch {
      // ignore if capture was already released
    }
    if (!wasMoved) {
      const hit = findNodeAt(e.clientX, e.clientY);
      onSelectNode?.(hit);
    }
  };

  const handleWheel = (e: React.WheelEvent<HTMLCanvasElement>) => {
    e.preventDefault();
    const rect = e.currentTarget.getBoundingClientRect();
    const mx = e.clientX - rect.left;
    const my = e.clientY - rect.top;
    const cam = cameraRef.current;

    const factor = e.deltaY < 0 ? 1.18 : 1 / 1.18;
    const nextZoom = Math.max(0.015, Math.min(0.42, cam.zoom * factor));

    // Anchor zoom on pointer world coordinate
    const wxBefore = (mx - size.width * 0.5) / cam.zoom + cam.cx;
    const wyBefore = (my - size.height * 0.5) / cam.zoom + cam.cy;
    cam.zoom = nextZoom;
    cam.cx = wxBefore - (mx - size.width * 0.5) / nextZoom;
    cam.cy = wyBefore - (my - size.height * 0.5) / nextZoom;

    setZoomPct(Math.round(nextZoom * 100));
    scheduleDraw();
  };

  const zoomStep = (factor: number) => {
    const cam = cameraRef.current;
    cam.zoom = Math.max(0.015, Math.min(0.42, cam.zoom * factor));
    setZoomPct(Math.round(cam.zoom * 100));
    scheduleDraw();
  };

  return (
    <div
      ref={containerRef}
      className={`exile-brackets relative w-full overflow-hidden border border-outline-variant bg-surface-container-lowest select-none ${
        expanded ? "h-[680px]" : "h-[520px]"
      }`}
    >
      <canvas
        ref={canvasRef}
        style={{ width: size.width, height: size.height }}
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onPointerLeave={() => {
          dragRef.current.active = false;
          setHoveredNode(null);
        }}
        onWheel={handleWheel}
        className="block cursor-grab active:cursor-grabbing"
      />

      {/* Top-left Dataset & Search Badge */}
      <div className="pointer-events-none absolute top-2.5 left-2.5 flex flex-wrap items-center gap-1.5 text-[10px] font-mono">
        <span className="border border-outline-variant bg-surface-container-lowest/90 px-2 py-0.5 text-stone-300">
          PoE 2 Tree {dataset.version} · {dataset.nodeCount.toLocaleString()} nodes
        </span>
        {searchQuery.trim() && (
          <span className="border border-sky-500/40 bg-sky-950/85 px-2 py-0.5 text-sky-200">
            {searchMatches.size} match{searchMatches.size === 1 ? "" : "es"}
          </span>
        )}
      </div>

      {/* Top-right Controls */}
      <div className="absolute top-2.5 right-2.5 flex items-center gap-1">
        <CtrlBtn
          title="Zoom in"
          onClick={() => zoomStep(1.25)}
          icon={ZoomIn}
        />
        <span className="border border-outline-variant bg-surface-container-lowest/90 px-1.5 py-1 font-mono text-[10px] text-stone-400">
          {zoomPct}%
        </span>
        <CtrlBtn
          title="Zoom out"
          onClick={() => zoomStep(1 / 1.25)}
          icon={ZoomOut}
        />
        <CtrlBtn
          title="Fit allocated build"
          onClick={() => fitBounds(true)}
          icon={Crosshair}
        />
        <CtrlBtn
          title={showUnallocated ? "Hide unallocated nodes" : "Show full tree"}
          onClick={() => setShowUnallocated((v) => !v)}
          icon={showUnallocated ? Eye : EyeOff}
        />
        {onToggleExpand && (
          <CtrlBtn
            title={expanded ? "Restore split view" : "Expand canvas"}
            onClick={onToggleExpand}
            icon={expanded ? Minimize2 : Maximize2}
          />
        )}
      </div>

      {/* Bottom-left Legend */}
      <div className="pointer-events-none absolute bottom-2.5 left-2.5 flex flex-wrap items-center gap-2 border border-outline-variant bg-surface-container-lowest/90 px-2.5 py-1 text-[10px] text-stone-400">
        <LegendDot color={COLORS.alloc} label="Allocated" />
        <LegendDot color={COLORS.ascAlloc} label="Ascendancy" />
        {addedIds && addedIds.size > 0 && (
          <LegendDot color={COLORS.added} label={`+${addedIds.size} Added`} />
        )}
        {removedIds && removedIds.size > 0 && (
          <LegendDot color={COLORS.removed} label={`-${removedIds.size} Removed`} />
        )}
        {searchQuery.trim() && (
          <LegendDot color={COLORS.search} label="Match" />
        )}
      </div>

      {/* Bottom-right Quick Action */}
      <button
        type="button"
        onClick={() => fitBounds(false)}
        className="absolute bottom-2.5 right-2.5 border border-outline-variant bg-surface-container-lowest/90 px-2 py-1 text-[10px] font-mono text-stone-300 hover:border-primary hover:text-primary cursor-pointer"
      >
        Fit Full Tree
      </button>

      {/* Hover Tooltip */}
      {hoveredNode && (
        <div
          className="pointer-events-none absolute z-20 w-64 border border-primary/60 bg-surface-container-lowest/95 p-2.5 text-xs"
          style={{
            left: Math.min(hoverPos.x + 14, Math.max(8, size.width - 270)),
            top: Math.min(hoverPos.y + 14, Math.max(8, size.height - 160)),
          }}
        >
          <div className="flex items-start justify-between gap-2">
            <span className="font-bold text-amber-200 leading-tight">
              {hoveredNode.name || `Node #${hoveredNode.id}`}
            </span>
            <span className="shrink-0 border border-outline-variant bg-surface-container px-1 py-0.5 font-mono text-[9px] uppercase text-stone-300">
              {hoveredNode.kind}
            </span>
          </div>
          {hoveredNode.ascendancyName && (
            <p className="mt-0.5 text-[10px] font-semibold text-fuchsia-300">
              {hoveredNode.ascendancyName}
            </p>
          )}
          <div className="mt-1 flex flex-wrap gap-1 font-mono text-[9px]">
            <span className="text-stone-500">ID {hoveredNode.id}</span>
            {allocatedIds.has(hoveredNode.id) && (
              <span className="text-amber-300">· Allocated</span>
            )}
            {addedIds?.has(hoveredNode.id) && (
              <span className="text-emerald-300">· +New</span>
            )}
            {removedIds?.has(hoveredNode.id) && (
              <span className="text-rose-300">· -Removed</span>
            )}
            {stepOrderByNodeId?.has(hoveredNode.id) && (
              <span className="text-sky-300">
                · Step #{stepOrderByNodeId.get(hoveredNode.id)}
              </span>
            )}
          </div>
          {hoveredNode.stats && hoveredNode.stats.length > 0 && (
            <ul className="mt-1.5 space-y-0.5 border-t border-outline-variant pt-1.5 text-[11px] leading-snug text-stone-200">
              {hoveredNode.stats.slice(0, 6).map((stat, idx) => (
                <li key={idx}>{stat}</li>
              ))}
              {hoveredNode.stats.length > 6 && (
                <li className="text-[10px] text-stone-500">
                  +{hoveredNode.stats.length - 6} more stat(s)
                </li>
              )}
            </ul>
          )}
        </div>
      )}
    </div>
  );
}

function CtrlBtn({
  title,
  onClick,
  icon: Icon,
}: {
  title: string;
  onClick: () => void;
  icon: typeof ZoomIn;
}) {
  return (
    <button
      type="button"
      title={title}
      onClick={onClick}
      className="flex h-7 w-7 items-center justify-center border border-outline-variant bg-surface-container-lowest/90 text-stone-300 hover:border-primary hover:text-primary cursor-pointer"
    >
      <Icon className="h-3.5 w-3.5" />
    </button>
  );
}

function LegendDot({ color, label }: { color: string; label: string }) {
  return (
    <span className="inline-flex items-center gap-1">
      <span
        className="inline-block h-2 w-2 rounded-full"
        style={{ backgroundColor: color }}
      />
      <span>{label}</span>
    </span>
  );
}
