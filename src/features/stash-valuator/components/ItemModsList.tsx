import type { ModifierKind, ParsedItem, ParsedModifier } from "../../../core/types";

const KIND_ORDER: Record<ModifierKind, number> = {
  enchant: 0,
  implicit: 1,
  rune: 2,
  fractured: 3,
  prefix: 4,
  suffix: 5,
  explicit: 6,
  crafted: 7,
  desecrated: 8,
};

function tierColor(tier: number | null): string {
  if (tier === null) return "bg-stone-800 text-stone-400";
  if (tier === 1) return "bg-amber-500/20 text-amber-300 border border-amber-400/40";
  if (tier === 2) return "bg-sky-500/20 text-sky-300 border border-sky-400/40";
  if (tier === 3) return "bg-emerald-500/20 text-emerald-300 border border-emerald-400/40";
  return "bg-stone-700/60 text-stone-300";
}

function kindBadge(kind: ModifierKind): { label: string; cls: string } {
  switch (kind) {
    case "prefix":
      return { label: "P", cls: "bg-blue-950 text-blue-300 border border-blue-500/40" };
    case "suffix":
      return { label: "S", cls: "bg-purple-950 text-purple-300 border border-purple-500/40" };
    case "implicit":
      return { label: "IMP", cls: "bg-amber-950 text-amber-300 border border-amber-500/40" };
    case "rune":
      return { label: "RUNE", cls: "bg-cyan-950 text-cyan-300 border border-cyan-500/40" };
    case "enchant":
      return { label: "ENC", cls: "bg-teal-950 text-teal-300 border border-teal-500/40" };
    case "fractured":
      return { label: "FRAC", cls: "bg-yellow-950 text-yellow-200 border border-yellow-500/40" };
    case "crafted":
      return { label: "CRF", cls: "bg-emerald-950 text-emerald-300 border border-emerald-500/40" };
    case "desecrated":
      return { label: "DES", cls: "bg-rose-950 text-rose-300 border border-rose-500/40" };
    default:
      return { label: "MOD", cls: "bg-stone-800 text-stone-400 border border-stone-700" };
  }
}

export function formatRelativeAge(isoTimestamp: string | null | undefined, nowMs: number): string {
  if (!isoTimestamp) return "";
  const ts = Date.parse(isoTimestamp);
  if (Number.isNaN(ts)) return "";
  const diffSecs = Math.max(0, Math.floor((nowMs - ts) / 1000));
  if (diffSecs < 60) return "just now";
  const diffMins = Math.floor(diffSecs / 60);
  if (diffMins < 60) return `${diffMins}m ago`;
  const diffHours = Math.floor(diffMins / 60);
  if (diffHours < 24) return `${diffHours}h ago`;
  const diffDays = Math.floor(diffHours / 24);
  const remHours = diffHours % 24;
  return remHours > 0 ? `${diffDays}d ${remHours}h ago` : `${diffDays}d ago`;
}

export function isTimestampStale(
  isoTimestamp: string | null | undefined,
  maxHours: number,
  nowMs: number
): boolean {
  if (!isoTimestamp || maxHours <= 0) return false;
  const ts = Date.parse(isoTimestamp);
  if (Number.isNaN(ts)) return false;
  return nowMs - ts > maxHours * 3600 * 1000;
}

function getSortedMods(mods: ParsedModifier[]): ParsedModifier[] {
  return [...mods].sort((a, b) => {
    const oa = KIND_ORDER[a.kind] ?? 99;
    const ob = KIND_ORDER[b.kind] ?? 99;
    if (oa !== ob) return oa - ob;
    return (a.tier ?? 99) - (b.tier ?? 99);
  });
}

interface Props {
  item: ParsedItem;
  compact?: boolean;
}

export function ItemModsList({ item, compact = false }: Props) {
  const mods = getSortedMods(item.modifiers);
  const metaParts: string[] = [];

  if (item.quality !== null && item.quality > 0) {
    metaParts.push(`Quality +${item.quality}%`);
  }
  if (item.socketsCount > 0) {
    metaParts.push(`${item.socketsCount} Socket${item.socketsCount === 1 ? "" : "s"}`);
  }
  if (item.openPrefixes !== null || item.openSuffixes !== null) {
    metaParts.push(`${item.openPrefixes ?? 0}P / ${item.openSuffixes ?? 0}S open`);
  }

  return (
    <div className={compact ? "space-y-1.5" : "space-y-2"}>
      {(metaParts.length > 0 ||
        item.flags.corrupted ||
        item.flags.fractured ||
        item.flags.mirrored ||
        item.flags.unidentified) && (
        <div className="flex flex-wrap items-center gap-1.5 text-[10px]">
          {metaParts.map((part) => (
            <span
              key={part}
              className="rounded border border-stone-700/80 bg-stone-900 px-1.5 py-0.5 font-mono text-stone-300"
            >
              {part}
            </span>
          ))}
          {item.flags.corrupted && (
            <span className="rounded border border-rose-500/40 bg-rose-950/70 px-1.5 py-0.5 font-bold uppercase text-rose-300">
              Corrupted
            </span>
          )}
          {item.flags.fractured && (
            <span className="rounded border border-yellow-500/40 bg-yellow-950/70 px-1.5 py-0.5 font-bold uppercase text-yellow-200">
              Fractured
            </span>
          )}
          {item.flags.mirrored && (
            <span className="rounded border border-sky-500/40 bg-sky-950/70 px-1.5 py-0.5 font-bold uppercase text-sky-200">
              Mirrored
            </span>
          )}
          {item.flags.unidentified && (
            <span className="rounded border border-amber-500/40 bg-amber-950/70 px-1.5 py-0.5 font-bold uppercase text-amber-200">
              Unidentified
            </span>
          )}
        </div>
      )}

      {mods.length === 0 ? (
        <div className="text-[11px] italic text-stone-500">
          No modifiers on this item.
        </div>
      ) : (
        <div className={compact ? "space-y-1" : "grid grid-cols-1 gap-1 sm:grid-cols-2"}>
          {mods.map((mod) => {
            const kb = kindBadge(mod.kind);
            return (
              <div
                key={mod.id}
                className="flex items-start gap-1.5 rounded-md border border-stone-800/80 bg-stone-900/60 px-2 py-1 text-[11px]"
              >
                <span
                  className={`mt-0.5 inline-flex min-w-[24px] shrink-0 justify-center rounded px-1 py-px text-[9px] font-bold ${kb.cls}`}
                >
                  {kb.label}
                </span>
                {mod.tier !== null && (
                  <span
                    className={`mt-0.5 shrink-0 rounded px-1 py-px text-[9px] font-bold ${tierColor(mod.tier)}`}
                  >
                    T{mod.tier}
                  </span>
                )}
                {mod.isFractured &&
                  (mod.kind === "prefix" || mod.kind === "suffix") && (
                    <span className="mt-0.5 shrink-0 rounded border border-yellow-500/40 bg-yellow-950/80 px-1 py-px text-[9px] font-bold text-yellow-200">
                      FRAC
                    </span>
                  )}
                <div className="min-w-0 flex-1">
                  <div className="leading-snug text-stone-200">{mod.text}</div>
                  {(mod.rollMin !== null && mod.rollMax !== null) || mod.modName ? (
                    <div className="mt-0.5 flex flex-wrap items-center gap-1.5 text-[9px] text-stone-500">
                      {mod.modName && (
                        <span className="text-stone-400">&ldquo;{mod.modName}&rdquo;</span>
                      )}
                      {mod.rollMin !== null && mod.rollMax !== null && (
                        <span className="font-mono">
                          [{mod.rollMin}–{mod.rollMax}]
                        </span>
                      )}
                      {mod.isOverRolled && (
                        <span className="rounded border border-rose-400/50 bg-rose-950/80 px-1 text-[8px] font-bold uppercase text-rose-200">
                          Over-Roll
                        </span>
                      )}
                    </div>
                  ) : null}
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
