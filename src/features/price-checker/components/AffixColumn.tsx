import type { ParsedItem } from "../../../core/types";

interface Props {
  title: string;
  mods: ParsedItem["modifiers"];
  maxSlots: number;
  hasAdvanced: boolean;
}

export function AffixColumn({ title, mods, maxSlots, hasAdvanced }: Props) {
  const slots = Array.from({ length: maxSlots }, (_, idx) => mods[idx] ?? null);
  return (
    <div className="rounded-xl border border-stone-800 bg-stone-900/50 p-4">
      <h3 className="mb-3 text-xs font-semibold uppercase tracking-wider text-stone-300">
        {title}
      </h3>
      {!hasAdvanced ? (
        <p className="text-xs text-stone-500">
          Copy with <kbd className="rounded bg-stone-800 px-1 font-mono text-amber-300">Ctrl+Alt+C</kbd> to
          identify exact Prefix/Suffix slots.
        </p>
      ) : (
        <div className="space-y-2">
          {slots.map((mod, idx) =>
            mod ? (
              <div
                key={mod.id}
                className="rounded-lg border border-stone-700/80 bg-stone-950/70 p-2.5 text-xs"
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="font-medium text-stone-200">{mod.text}</span>
                  {mod.tier !== null && (
                    <span className="rounded bg-amber-500/20 px-1.5 py-0.5 text-[10px] font-bold text-amber-300">
                      T{mod.tier}
                    </span>
                  )}
                </div>
                {mod.modName && (
                  <p className="mt-1 text-[10px] text-stone-400">
                    &ldquo;{mod.modName}&rdquo;{" "}
                    {mod.tags.length > 0 && `· ${mod.tags.join(", ")}`}
                  </p>
                )}
              </div>
            ) : (
              <div
                key={`open-${idx}`}
                className="rounded-lg border border-dashed border-emerald-500/35 bg-emerald-950/15 px-3 py-2.5 text-xs font-medium text-emerald-300"
              >
                Open {title.slice(0, -1)} Slot
              </div>
            )
          )}
        </div>
      )}
    </div>
  );
}
