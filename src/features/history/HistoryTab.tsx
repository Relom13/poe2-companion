import { Hammer, Trash2 } from "lucide-react";
import type { ParsedItem } from "../../core/types";

interface Props {
  history: ParsedItem[];
  onClearHistory: () => void;
  onSelectItem: (item: ParsedItem) => void;
  onCraftItem?: (item: ParsedItem) => void;
}

export function HistoryTab({ history, onClearHistory, onSelectItem, onCraftItem }: Props) {
  return (
    <div className="mx-auto max-w-4xl space-y-3">
      <div className="flex items-center justify-between">
        <h2 className="text-base font-bold text-stone-100">
          Item History ({history.length}/25)
        </h2>
        {history.length > 0 && (
          <button
            onClick={onClearHistory}
            className="inline-flex items-center gap-1 rounded border border-stone-700 bg-stone-900 px-2.5 py-1 text-xs text-stone-300 hover:border-rose-500/40 hover:text-rose-300 cursor-pointer"
          >
            <Trash2 className="h-3 w-3" /> Clear
          </button>
        )}
      </div>

      {history.length === 0 ? (
        <p className="text-xs text-stone-500">
          No items copied yet. Copy any item in PoE 2 with Ctrl+C or Ctrl+Alt+C to save it here.
        </p>
      ) : (
        <div className="space-y-2">
          {history.map((h) => (
            <div
              key={h.id}
              className="flex w-full items-center justify-between gap-3 rounded-xl border border-stone-800 bg-stone-900/50 px-4 py-3 hover:border-amber-500/40 transition-colors"
            >
              <button
                onClick={() => onSelectItem(h)}
                className="min-w-0 flex-1 text-left cursor-pointer"
              >
                <p className="text-sm font-semibold text-amber-200">{h.name}</p>
                <p className="text-xs text-stone-400">
                  {h.baseType} · {h.itemClass} · iLvl {h.itemLevel ?? "?"}
                </p>
              </button>
              <div className="flex items-center gap-2 shrink-0">
                <span className="text-[11px] font-mono text-stone-500">
                  {h.modifiers.length} mods
                </span>
                {onCraftItem && (
                  <button
                    onClick={() => onCraftItem(h)}
                    className="inline-flex items-center gap-1 rounded-lg border border-amber-500/40 bg-amber-950/40 px-2.5 py-1 text-[11px] font-medium text-amber-200 hover:bg-amber-900/50 transition-colors cursor-pointer"
                  >
                    <Hammer className="h-3 w-3" />
                    <span>Craft</span>
                  </button>
                )}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
