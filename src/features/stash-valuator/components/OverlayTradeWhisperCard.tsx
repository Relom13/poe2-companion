import { useEffect, useMemo, useState } from "react";
import { Grid3X3, Inbox, MessageSquare, Trash2, X } from "lucide-react";
import type { TradeWhisperEvent } from "../../../core/types/buildGuide";

export interface OverlayTradeWhisperCardProps {
  whispers: TradeWhisperEvent[];
  onDismiss?: (id: string) => void;
  onClearAll?: () => void;
}

type GridSize = 12 | 24;

function formatTimeShort(value: string): string {
  const spaceIdx = value.indexOf(" ");
  if (spaceIdx >= 0 && value.length >= spaceIdx + 9) {
    return value.slice(spaceIdx + 1, spaceIdx + 9);
  }
  const tIdx = value.indexOf("T");
  if (tIdx >= 0 && value.length >= tIdx + 9) {
    return value.slice(tIdx + 1, tIdx + 9);
  }
  return value;
}

export function OverlayTradeWhisperCard({
  whispers,
  onDismiss,
  onClearAll,
}: OverlayTradeWhisperCardProps) {
  const [selectedId, setSelectedId] = useState<string | null>(
    whispers[0]?.id ?? null,
  );
  const [gridOverrideById, setGridOverrideById] = useState<
    Record<string, GridSize>
  >({});

  useEffect(() => {
    if (whispers.length === 0) {
      setSelectedId(null);
      return;
    }
    if (!selectedId || !whispers.some((w) => w.id === selectedId)) {
      setSelectedId(whispers[0].id);
    }
  }, [whispers, selectedId]);

  const selected = useMemo(
    () => whispers.find((w) => w.id === selectedId) ?? whispers[0] ?? null,
    [whispers, selectedId],
  );

  const gridSize: GridSize = useMemo(() => {
    if (!selected) return 12;
    return gridOverrideById[selected.id] ?? (selected.isQuadHint ? 24 : 12);
  }, [selected, gridOverrideById]);

  const cells = useMemo(() => {
    const total = gridSize * gridSize;
    return Array.from({ length: total }, (_, idx) => ({
      left: (idx % gridSize) + 1,
      top: Math.floor(idx / gridSize) + 1,
    }));
  }, [gridSize]);

  const handleSetGridSize = (size: GridSize) => {
    if (!selected) return;
    setGridOverrideById((prev) => ({ ...prev, [selected.id]: size }));
  };

  if (!selected) {
    return (
      <div className="flex flex-col items-center justify-center rounded-lg border border-slate-700/70 bg-slate-900/75 px-4 py-8 text-center">
        <Inbox className="mb-2 h-6 w-6 text-slate-500" />
        <p className="text-xs font-medium text-slate-300">
          No incoming trade whispers yet
        </p>
        <p className="mt-1 text-[11px] text-slate-500">
          When someone whispers you in PoE 2, the stash slot will appear here.
        </p>
        <p className="mt-3 text-[10px] text-slate-500/90">
          Passive stash locator — no chat macros or simulated input
        </p>
      </div>
    );
  }

  const hasPrice =
    selected.priceAmount.trim().length > 0 &&
    selected.priceCurrency.trim().length > 0;
  const outOfBounds = selected.left > gridSize || selected.top > gridSize;

  return (
    <div className="flex flex-col gap-2.5 rounded-lg border border-amber-500/30 bg-slate-900/90 p-3 text-slate-100 shadow-lg">
      {/* Header */}
      <div className="flex items-center justify-between gap-2">
        <div className="flex min-w-0 items-center gap-1.5">
          <MessageSquare className="h-3.5 w-3.5 shrink-0 text-amber-400" />
          <span className="truncate text-xs font-semibold text-amber-200">
            Trade Whisper
          </span>
          <span className="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] font-medium text-slate-400">
            {whispers.length}
          </span>
        </div>

        <div className="flex items-center gap-1">
          {onDismiss && (
            <button
              type="button"
              onClick={() => onDismiss(selected.id)}
              className="rounded p-1 text-slate-400 transition hover:bg-slate-800 hover:text-slate-100"
              title="Dismiss selected whisper"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          )}
          {onClearAll && whispers.length > 1 && (
            <button
              type="button"
              onClick={onClearAll}
              className="flex items-center gap-1 rounded px-1.5 py-0.5 text-[10px] font-medium text-slate-400 transition hover:bg-slate-800 hover:text-rose-300"
              title="Clear all trade whispers"
            >
              <Trash2 className="h-3 w-3" />
              Clear
            </button>
          )}
        </div>
      </div>

      {/* Selected Whisper Summary */}
      <div className="rounded-md border border-slate-700/80 bg-slate-950/75 p-2.5">
        <div className="flex items-start justify-between gap-2">
          <div className="min-w-0">
            <div className="truncate text-xs font-semibold text-slate-100">
              {selected.itemName}
            </div>
            <div className="mt-0.5 flex flex-wrap items-center gap-x-2 gap-y-0.5 text-[11px] text-slate-400">
              <span>
                Buyer:{" "}
                <span className="font-medium text-slate-200">
                  {selected.buyer}
                </span>
              </span>
              <span className="text-slate-600">•</span>
              <span className="tabular-nums text-slate-500">
                {formatTimeShort(selected.receivedAt)}
              </span>
            </div>
          </div>

          {hasPrice && (
            <span className="shrink-0 rounded-full border border-amber-400/40 bg-amber-500/15 px-2 py-0.5 text-[11px] font-semibold text-amber-300">
              {selected.priceAmount} {selected.priceCurrency}
            </span>
          )}
        </div>

        <div className="mt-2 flex items-center justify-between gap-2 border-t border-slate-800 pt-2 text-[11px]">
          <div className="min-w-0 truncate text-slate-300">
            Tab:{" "}
            <span className="font-semibold text-amber-200">
              {selected.stashTab}
            </span>
          </div>
          <div className="shrink-0 font-mono text-[10px] text-slate-400">
            L:{selected.left} T:{selected.top}
          </div>
        </div>
      </div>

      {/* Grid Controls */}
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-1.5 text-[11px] text-slate-400">
          <Grid3X3 className="h-3.5 w-3.5 text-slate-500" />
          <span>Stash Grid</span>
          {selected.isQuadHint && (
            <span className="rounded bg-amber-500/15 px-1.5 py-0.5 text-[10px] font-medium text-amber-300">
              Quad
            </span>
          )}
        </div>

        <div className="inline-flex rounded border border-slate-700 bg-slate-950 p-0.5">
          <button
            type="button"
            onClick={() => handleSetGridSize(12)}
            className={`rounded px-2 py-0.5 text-[10px] font-medium transition ${
              gridSize === 12
                ? "bg-amber-500/25 text-amber-200"
                : "text-slate-400 hover:text-slate-200"
            }`}
          >
            12×12
          </button>
          <button
            type="button"
            onClick={() => handleSetGridSize(24)}
            className={`rounded px-2 py-0.5 text-[10px] font-medium transition ${
              gridSize === 24
                ? "bg-amber-500/25 text-amber-200"
                : "text-slate-400 hover:text-slate-200"
            }`}
          >
            24×24
          </button>
        </div>
      </div>

      {/* Visual Stash Grid */}
      <div className="rounded-md border border-slate-700/80 bg-slate-950 p-1.5">
        <div
          className="grid aspect-square w-full"
          style={{
            gridTemplateColumns: `repeat(${gridSize}, minmax(0, 1fr))`,
            gridTemplateRows: `repeat(${gridSize}, minmax(0, 1fr))`,
            gap: "1px",
          }}
          role="img"
          aria-label={`Stash tab ${selected.stashTab}, left ${selected.left}, top ${selected.top}`}
        >
          {cells.map((cell) => {
            const isTarget =
              cell.left === selected.left && cell.top === selected.top;
            return (
              <div
                key={`${cell.left}-${cell.top}`}
                title={`L:${cell.left}, T:${cell.top}`}
                className={
                  isTarget
                    ? "rounded-[2px] border border-amber-200 bg-amber-400 shadow-[0_0_10px_rgba(251,191,36,0.95)] ring-1 ring-amber-300"
                    : "rounded-[1px] bg-slate-800/75"
                }
              />
            );
          })}
        </div>
      </div>

      {outOfBounds && (
        <p className="text-[10px] text-amber-300/90">
          Position ({selected.left}, {selected.top}) exceeds the 12×12 view —
          switch to 24×24 to highlight this slot.
        </p>
      )}

      {/* Recent Whisper Selector */}
      {whispers.length > 1 && (
        <div className="flex flex-col gap-1 border-t border-slate-800 pt-2">
          <span className="text-[10px] font-medium uppercase tracking-wider text-slate-500">
            Recent ({whispers.length})
          </span>
          <div className="flex max-h-24 flex-col gap-1 overflow-y-auto pr-0.5">
            {whispers.map((w) => {
              const active = w.id === selected.id;
              return (
                <button
                  key={w.id}
                  type="button"
                  onClick={() => setSelectedId(w.id)}
                  className={`flex items-center justify-between gap-2 rounded border px-2 py-1 text-left text-[11px] transition ${
                    active
                      ? "border-amber-500/50 bg-amber-500/15 text-amber-100"
                      : "border-slate-800 bg-slate-950/60 text-slate-300 hover:border-slate-700 hover:bg-slate-800/70"
                  }`}
                >
                  <span className="min-w-0 truncate">
                    <span className="font-medium">{w.itemName}</span>
                    <span className="text-slate-500"> · {w.buyer}</span>
                  </span>
                  <span className="shrink-0 font-mono text-[10px] text-slate-400">
                    {w.stashTab} ({w.left},{w.top})
                  </span>
                </button>
              );
            })}
          </div>
        </div>
      )}

      {/* Zero-Ban Note */}
      <p className="text-center text-[10px] text-slate-500">
        Passive stash locator — no chat macros or simulated input
      </p>
    </div>
  );
}
