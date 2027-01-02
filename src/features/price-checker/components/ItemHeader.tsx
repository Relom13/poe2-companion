import type { ItemRarity, ParsedItem } from "../../../core/types";

const RARITY_STYLES: Record<
  ItemRarity,
  { border: string; bg: string; text: string }
> = {
  normal: {
    border: "border-stone-700/70",
    bg: "from-stone-900/75 to-stone-950/90",
    text: "text-stone-200",
  },
  magic: {
    border: "border-sky-500/45",
    bg: "from-sky-950/45 to-stone-950/90",
    text: "text-sky-300",
  },
  rare: {
    border: "border-amber-400/45",
    bg: "from-amber-950/40 to-stone-950/95",
    text: "text-amber-300",
  },
  unique: {
    border: "border-orange-500/55",
    bg: "from-orange-950/50 to-stone-950/95",
    text: "text-orange-400",
  },
  currency: {
    border: "border-yellow-600/45",
    bg: "from-yellow-950/35 to-stone-950/90",
    text: "text-yellow-300",
  },
  gem: {
    border: "border-teal-500/45",
    bg: "from-teal-950/40 to-stone-950/90",
    text: "text-teal-300",
  },
  quest: {
    border: "border-lime-500/45",
    bg: "from-lime-950/35 to-stone-950/90",
    text: "text-lime-300",
  },
  unknown: {
    border: "border-stone-700/60",
    bg: "from-stone-900/50 to-stone-950/90",
    text: "text-stone-300",
  },
};

interface Props {
  item: ParsedItem;
  icon?: string | null;
  compact?: boolean;
}

export function ItemHeader({ item, icon, compact = false }: Props) {
  const s = RARITY_STYLES[item.rarity] ?? RARITY_STYLES.unknown;

  const keyStats: Array<{ label: string; value: string; accent?: "amber" | "sky" }> = [];
  if (item.weapon.totalDps !== null) {
    keyStats.push({
      label: "DPS",
      value: item.weapon.totalDps.toFixed(1),
      accent: "amber",
    });
  }
  if (!compact && item.weapon.physicalDps !== null) {
    keyStats.push({ label: "pDPS", value: item.weapon.physicalDps.toFixed(1) });
  }
  if (!compact && item.weapon.elementalDps !== null) {
    keyStats.push({
      label: "eDPS",
      value: item.weapon.elementalDps.toFixed(1),
      accent: "sky",
    });
  }
  if (item.weapon.criticalHitChance !== null) {
    keyStats.push({
      label: "Crit",
      value: `${item.weapon.criticalHitChance.toFixed(compact ? 1 : 2)}%`,
    });
  }
  if (item.defences.armour !== null) {
    keyStats.push({ label: compact ? "AR" : "Armour", value: String(item.defences.armour) });
  }
  if (item.defences.evasion !== null) {
    keyStats.push({ label: compact ? "EV" : "Evasion", value: String(item.defences.evasion) });
  }
  if (item.defences.energyShield !== null) {
    keyStats.push({
      label: "ES",
      value: String(item.defences.energyShield),
      accent: "sky",
    });
  }
  if (item.defences.spirit !== null) {
    keyStats.push({
      label: "Spirit",
      value: String(item.defences.spirit),
      accent: "amber",
    });
  }

  const metaParts: string[] = [];
  if (item.itemLevel !== null) metaParts.push(`iLvl ${item.itemLevel}`);
  if (item.quality !== null && item.quality > 0) metaParts.push(`Q+${item.quality}%`);
  if (item.socketsCount > 0) metaParts.push(`${item.socketsCount}S`);
  if (item.waystoneTier !== null) metaParts.push(`T${item.waystoneTier}`);

  const hasSlots =
    item.openPrefixes !== null &&
    item.maxPrefixes !== null &&
    item.openSuffixes !== null &&
    item.maxSuffixes !== null;

  const hasOpenSlots =
    (item.openPrefixes !== null && item.openPrefixes > 0) ||
    (item.openSuffixes !== null && item.openSuffixes > 0);

  // Ultra-sleek 2-line layout for In-Game Overlay
  if (compact) {
    return (
      <div
        className={`border ${s.border} bg-gradient-to-b ${s.bg} px-2.5 py-2 space-y-1`}
      >
        {/* Line 1: Name + Critical Flags + Muted Metadata */}
        <div className="flex items-baseline justify-between gap-2">
          <div className="flex min-w-0 items-center gap-1.5">
            <h2 className={`truncate text-sm font-bold leading-tight ${s.text}`}>
              {item.name}
            </h2>
            {item.flags.corrupted && (
              <span className="shrink-0 border border-rose-500/45 bg-rose-950/75 px-1 py-px text-[9px] font-bold uppercase text-rose-300">
                Corrupted
              </span>
            )}
            {item.flags.fractured && (
              <span className="shrink-0 border border-amber-400/45 bg-amber-950/75 px-1 py-px text-[9px] font-bold uppercase text-amber-200">
                Fractured
              </span>
            )}
          </div>

          <div className="flex shrink-0 items-center gap-1.5 font-mono text-[10px] text-stone-400">
            {metaParts.length > 0 && <span>{metaParts.join(" · ")}</span>}
            {hasSlots && (
              <span
                title={
                  item.hasAdvancedModInfo
                    ? "Exact Prefix/Suffix slots (Ctrl+Alt+C)"
                    : "Estimated Prefix/Suffix slots from Ctrl+C"
                }
                className={hasOpenSlots ? "text-emerald-300/90" : "text-stone-500"}
              >
                {metaParts.length > 0 ? "· " : ""}
                P{item.prefixCount}/{item.maxPrefixes} S{item.suffixCount}/{item.maxSuffixes}
              </span>
            )}
          </div>
        </div>

        {/* Line 2: Base/Class + Inline Key Stats */}
        <div className="flex flex-wrap items-center justify-between gap-x-2 gap-y-0.5 text-[11px]">
          <span className="truncate text-stone-400">
            {item.baseType !== item.name ? `${item.baseType} · ` : ""}
            {item.itemClass}
          </span>

          {keyStats.length > 0 && (
            <div className="flex flex-wrap items-center gap-x-2 font-mono text-[10px]">
              {keyStats.map((st) => (
                <span key={st.label} className="inline-flex items-baseline gap-1">
                  <span className="text-stone-500 font-sans">{st.label}</span>
                  <span
                    className={
                      st.accent === "amber"
                        ? "font-semibold text-amber-300"
                        : st.accent === "sky"
                        ? "font-semibold text-sky-300"
                        : "text-stone-200"
                    }
                  >
                    {st.value}
                  </span>
                </span>
              ))}
            </div>
          )}
        </div>
      </div>
    );
  }

  // Full desktop layout (clean hierarchy, neutral metadata, zero badge bloat)
  return (
    <div className={`border ${s.border} bg-gradient-to-b ${s.bg} p-3.5`}>
      <div className="flex items-start justify-between gap-3">
        <div className="flex min-w-0 items-start gap-3">
          {icon && (
            <div className="relative flex h-16 w-16 shrink-0 items-center justify-center border border-stone-700/80 bg-gradient-to-b from-stone-900 to-black p-1.5">
              <img
                src={icon}
                alt={item.baseType}
                referrerPolicy="no-referrer"
                className="max-h-full max-w-full object-contain"
              />
              {item.socketsCount > 0 && (
                <div className="pointer-events-none absolute inset-0 flex flex-wrap items-center justify-center gap-1 p-1">
                  {Array.from({ length: item.socketsCount }, (_, idx) => (
                    <span
                      key={idx}
                      title="Rune Socket"
                      className="h-4 w-4 rounded-full border-2 border-stone-400/85 bg-black/70"
                    />
                  ))}
                </div>
              )}
            </div>
          )}

          <div className="min-w-0">
            <div className="flex flex-wrap items-center gap-1.5 text-[11px]">
              <span className={`font-semibold uppercase tracking-wider text-[10px] ${s.text}`}>
                {item.rarity}
              </span>
              <span className="text-stone-600">·</span>
              <span className="text-stone-400">{item.itemClass}</span>
              {item.flags.corrupted && (
                <span className="border border-rose-500/45 bg-rose-950/75 px-1.5 py-px text-[10px] font-semibold uppercase text-rose-300">
                  Corrupted
                </span>
              )}
              {item.flags.fractured && (
                <span className="border border-amber-400/45 bg-amber-950/75 px-1.5 py-px text-[10px] font-semibold uppercase text-amber-200">
                  Fractured
                </span>
              )}
            </div>

            <h2 className={`mt-0.5 truncate text-lg font-bold leading-snug ${s.text}`}>
              {item.name}
            </h2>
            {item.baseType !== item.name && (
              <p className="text-xs text-stone-300/85">{item.baseType}</p>
            )}
          </div>
        </div>

        {/* Muted neutral secondary metadata */}
        <div className="flex shrink-0 flex-col items-end gap-0.5 text-right font-mono text-[11px] text-stone-400">
          {metaParts.length > 0 && (
            <span className="text-stone-300">{metaParts.join(" · ")}</span>
          )}
          {hasSlots && (
            <span
              title={
                item.hasAdvancedModInfo
                  ? "Exact Prefix/Suffix slots from Ctrl+Alt+C"
                  : "Prefix/Suffix slots estimated offline from Ctrl+C. Press Ctrl+Alt+C in PoE 2 for exact tiers."
              }
              className="text-[10px] text-stone-400"
            >
              P {item.prefixCount}/{item.maxPrefixes}
              {item.openPrefixes! > 0 && (
                <span className="text-emerald-300"> ({item.openPrefixes} open)</span>
              )}
              {" · "}S {item.suffixCount}/{item.maxSuffixes}
              {item.openSuffixes! > 0 && (
                <span className="text-emerald-300"> ({item.openSuffixes} open)</span>
              )}
              {!item.hasAdvancedModInfo && (
                <span className="ml-1 text-stone-500">(est.)</span>
              )}
            </span>
          )}
        </div>
      </div>

      {keyStats.length > 0 && (
        <div className="mt-2.5 flex flex-wrap items-center gap-x-3.5 gap-y-1 border-t border-white/10 pt-2 font-mono text-xs">
          {keyStats.map((st) => (
            <span key={st.label} className="inline-flex items-baseline gap-1.5">
              <span className="font-sans text-[11px] text-stone-400">{st.label}</span>
              <span
                className={
                  st.accent === "amber"
                    ? "font-semibold text-amber-300"
                    : st.accent === "sky"
                    ? "font-semibold text-sky-300"
                    : "font-medium text-stone-200"
                }
              >
                {st.value}
              </span>
            </span>
          ))}
        </div>
      )}
    </div>
  );
}
