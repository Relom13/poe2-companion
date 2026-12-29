import { Check } from "lucide-react";
import type { OverlayPickListPayload } from "../../core/types";

interface OverlayPickListViewProps {
  pickList: OverlayPickListPayload;
  pickedIds: Record<string, boolean>;
  onTogglePicked: (listingId: string) => void;
}

export function OverlayPickListView({
  pickList,
  pickedIds,
  onTogglePicked,
}: OverlayPickListViewProps) {
  const pickedCount = pickList.items.filter((i) => pickedIds[i.listingId]).length;

  return (
    <div className="space-y-2.5">
      <div className="flex items-center justify-between text-[11px]">
        <span className="font-semibold text-amber-200 truncate">
          {pickList.tabName} · ≥ {pickList.minSellExalted} Ex
        </span>
        <span className="font-mono text-[10px] text-stone-400">
          {pickedCount}/{pickList.items.length} picked
        </span>
      </div>

      {pickList.items.length === 0 ? (
        <div className="rounded-xl border border-dashed border-stone-800 py-8 text-center text-xs text-stone-500">
          No items ≥ {pickList.minSellExalted} Ex in this tab.
        </div>
      ) : (
        <>
          <div
            className="relative aspect-square w-full max-w-[320px] mx-auto rounded-none border border-outline-variant bg-surface-container-lowest"
            style={{
              backgroundImage:
                "linear-gradient(to right, rgba(255,255,255,0.06) 1px, transparent 1px), linear-gradient(to bottom, rgba(255,255,255,0.06) 1px, transparent 1px)",
              backgroundSize: `${100 / pickList.gridSize}% ${100 / pickList.gridSize}%`,
            }}
          >
            {pickList.items.map((it) => {
              const done = Boolean(pickedIds[it.listingId]);
              const cellCls = done
                ? "border-stone-700 bg-stone-900/40 opacity-30"
                : it.isAlert
                ? "border-rose-400 bg-rose-900/75 shadow-[0_0_8px_rgba(251,113,133,0.45)]"
                : "border-emerald-400 bg-emerald-900/70 shadow-[0_0_8px_rgba(52,211,153,0.35)]";
              return (
                <button
                  key={it.listingId}
                  type="button"
                  onClick={() => onTogglePicked(it.listingId)}
                  title={`${it.name} (${it.x}, ${it.y}) — ${it.valueLabel}`}
                  style={{
                    left: `${(it.x / pickList.gridSize) * 100}%`,
                    top: `${(it.y / pickList.gridSize) * 100}%`,
                    width: `${(it.w / pickList.gridSize) * 100}%`,
                    height: `${(it.h / pickList.gridSize) * 100}%`,
                  }}
                  className={`absolute flex items-center justify-center rounded border p-0.5 cursor-pointer transition-opacity ${cellCls}`}
                >
                  {it.icon ? (
                    <img
                      src={it.icon}
                      alt={it.name}
                      referrerPolicy="no-referrer"
                      className="max-h-full max-w-full object-contain"
                    />
                  ) : (
                    <span className="h-1.5 w-1.5 rounded-full bg-white" />
                  )}
                </button>
              );
            })}
          </div>

          <div className="space-y-1">
            {pickList.items.map((it) => {
              const done = Boolean(pickedIds[it.listingId]);
              return (
                <button
                  key={it.listingId}
                  type="button"
                  onClick={() => onTogglePicked(it.listingId)}
                  className={`flex w-full items-center justify-between gap-2 rounded-lg border px-2.5 py-1.5 text-left text-[11px] cursor-pointer transition-opacity ${
                    done
                      ? "border-stone-800 bg-stone-950/50 opacity-45 line-through"
                      : it.isAlert
                      ? "border-rose-500/45 bg-rose-950/25 hover:bg-rose-950/40"
                      : "border-emerald-500/35 bg-emerald-950/15 hover:bg-emerald-950/30"
                  }`}
                >
                  <div className="flex min-w-0 items-center gap-2">
                    <span
                      className={`flex h-4 w-4 shrink-0 items-center justify-center rounded border ${
                        done
                          ? "border-emerald-500 bg-emerald-500/30 text-emerald-300"
                          : "border-stone-600 bg-stone-900"
                      }`}
                    >
                      {done && <Check className="h-2.5 w-2.5" />}
                    </span>
                    <div className="min-w-0">
                      <div className="truncate font-semibold text-stone-100">
                        {it.name}
                      </div>
                      <div className="font-mono text-[9px] text-stone-400">
                        Pos ({it.x}, {it.y})
                        {it.badge ? ` · ${it.badge}` : ""}
                      </div>
                    </div>
                  </div>
                  <span className="shrink-0 font-mono text-[11px] font-bold text-amber-300">
                    {it.valueLabel}
                  </span>
                </button>
              );
            })}
          </div>
        </>
      )}
    </div>
  );
}
