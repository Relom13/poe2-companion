import type { ItemRarity, ParsedItem } from "../../../core/types";

const RARITY_STYLES: Record<ItemRarity, { border: string; bg: string; text: string; badge: string }> = {
  normal: {
    border: "border-stone-600/60",
    bg: "from-stone-800/70 to-stone-900/90",
    text: "text-stone-200",
    badge: "bg-stone-700/70 text-stone-200",
  },
  magic: {
    border: "border-sky-500/50",
    bg: "from-sky-950/60 to-stone-900/90",
    text: "text-sky-300",
    badge: "bg-sky-900/70 text-sky-200",
  },
  rare: {
    border: "border-amber-400/50",
    bg: "from-amber-950/50 to-stone-900/95",
    text: "text-amber-300",
    badge: "bg-amber-900/60 text-amber-200",
  },
  unique: {
    border: "border-orange-500/60",
    bg: "from-orange-950/60 to-stone-900/95",
    text: "text-orange-400",
    badge: "bg-orange-900/60 text-orange-200",
  },
  currency: {
    border: "border-yellow-600/50",
    bg: "from-yellow-950/40 to-stone-900/90",
    text: "text-yellow-300",
    badge: "bg-yellow-900/60 text-yellow-200",
  },
  gem: {
    border: "border-teal-500/50",
    bg: "from-teal-950/50 to-stone-900/90",
    text: "text-teal-300",
    badge: "bg-teal-900/60 text-teal-200",
  },
  quest: {
    border: "border-lime-500/50",
    bg: "from-lime-950/40 to-stone-900/90",
    text: "text-lime-300",
    badge: "bg-lime-900/60 text-lime-200",
  },
  unknown: {
    border: "border-stone-600/50",
    bg: "from-stone-800/50 to-stone-900/90",
    text: "text-stone-300",
    badge: "bg-stone-700/60 text-stone-300",
  },
};

interface Props {
  item: ParsedItem;
  icon?: string | null;
  compact?: boolean;
}

export function ItemHeader({ item, icon, compact = false }: Props) {
  const s = RARITY_STYLES[item.rarity] ?? RARITY_STYLES.unknown;
  const hasDps = item.weapon.totalDps !== null;
  const hasDef =
    item.defences.armour !== null ||
    item.defences.evasion !== null ||
    item.defences.energyShield !== null ||
    item.defences.spirit !== null;

  return (
    <div className={`rounded-xl border ${s.border} bg-gradient-to-b ${s.bg} ${compact ? "p-3" : "p-4"}`}>
      <div className="flex items-start justify-between gap-3">
        <div className="flex min-w-0 items-start gap-3">
          {icon && (
            <div
              className={`relative flex shrink-0 items-center justify-center rounded-xl border border-stone-700/80 bg-gradient-to-b from-stone-900 to-black p-1.5 ${
                compact ? "h-16 w-16" : "h-20 w-20"
              }`}
            >
              <img
                src={icon}
                alt={item.baseType}
                referrerPolicy="no-referrer"
                className="max-h-full max-w-full object-contain drop-shadow-[0_0_8px_rgba(0,0,0,0.9)]"
              />
              {item.socketsCount > 0 && (
                <div className="absolute inset-0 flex flex-wrap items-center justify-center gap-1 p-1 pointer-events-none">
                  {Array.from({ length: item.socketsCount }, (_, idx) => (
                    <span
                      key={idx}
                      title="Rune Socket"
                      className="h-5 w-5 rounded-full border-2 border-stone-400/85 bg-black/70 shadow-[0_0_5px_rgba(0,0,0,0.95)]"
                    />
                  ))}
                </div>
              )}
            </div>
          )}
          <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-1.5">
            <span className={`rounded px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wider ${s.badge}`}>
              {item.rarity}
            </span>
            <span className="text-[11px] font-medium text-stone-400">{item.itemClass}</span>
            {item.flags.corrupted && (
              <span className="rounded bg-rose-950/80 border border-rose-500/40 px-1.5 py-0.5 text-[10px] font-semibold uppercase text-rose-300">
                Corrupted
              </span>
            )}
            {item.flags.fractured && (
              <span className="rounded bg-amber-950/80 border border-amber-400/40 px-1.5 py-0.5 text-[10px] font-semibold uppercase text-amber-200">
                Fractured
              </span>
            )}
            {item.hasAdvancedModInfo ? (
              <span className="rounded bg-indigo-950/70 border border-indigo-500/30 px-1.5 py-0.5 text-[10px] font-medium text-indigo-300">
                Ctrl+Alt+C
              </span>
            ) : (
              (item.openPrefixes !== null || item.openSuffixes !== null) && (
                <span
                  title="Prefix/Suffix slots and Tiers estimated offline from plain Ctrl+C. Press Ctrl+Alt+C in PoE 2 for exact in-game tiers."
                  className="rounded bg-sky-950/70 border border-sky-500/30 px-1.5 py-0.5 text-[10px] font-medium text-sky-300"
                >
                  Ctrl+C (Est. Tiers)
                </span>
              )
            )}
          </div>
          <h2 className={`mt-1 truncate font-bold ${s.text} ${compact ? "text-base" : "text-xl"}`}>
            {item.name}
          </h2>
          {item.baseType !== item.name && (
            <p className="text-xs font-medium text-stone-300/90">{item.baseType}</p>
          )}
          </div>
        </div>

        <div className="flex flex-col items-end gap-1 text-right text-xs text-stone-400 shrink-0">
          {item.itemLevel !== null && (
            <span className="rounded bg-stone-900/80 px-2 py-0.5 font-mono text-stone-200">
              iLvl {item.itemLevel}
            </span>
          )}
          <div className="flex gap-1.5">
            {item.quality !== null && <span>Q +{item.quality}%</span>}
            {item.socketsCount > 0 && <span>{item.socketsCount}S</span>}
            {item.waystoneTier !== null && <span className="text-amber-300">T{item.waystoneTier}</span>}
          </div>
        </div>
      </div>

      {(hasDps || hasDef || item.openPrefixes !== null || item.openSuffixes !== null) && (
        <div className="mt-3 flex flex-wrap gap-2 border-t border-white/10 pt-2.5 text-xs">
          {item.weapon.totalDps !== null && (
            <StatPill label="Total DPS" value={item.weapon.totalDps.toFixed(1)} accent="amber" />
          )}
          {item.weapon.physicalDps !== null && (
            <StatPill label="pDPS" value={item.weapon.physicalDps.toFixed(1)} />
          )}
          {item.weapon.elementalDps !== null && (
            <StatPill label="eDPS" value={item.weapon.elementalDps.toFixed(1)} accent="sky" />
          )}
          {item.weapon.criticalHitChance !== null && (
            <StatPill label="Crit" value={`${item.weapon.criticalHitChance.toFixed(2)}%`} />
          )}
          {item.defences.armour !== null && (
            <StatPill label="Armour" value={String(item.defences.armour)} />
          )}
          {item.defences.evasion !== null && (
            <StatPill label="Evasion" value={String(item.defences.evasion)} />
          )}
          {item.defences.energyShield !== null && (
            <StatPill label="ES" value={String(item.defences.energyShield)} accent="sky" />
          )}
          {item.defences.spirit !== null && (
            <StatPill label="Spirit" value={String(item.defences.spirit)} accent="amber" />
          )}

          {item.openPrefixes !== null && item.maxPrefixes !== null && (
            <StatPill
              label="Prefixes"
              value={`${item.prefixCount}/${item.maxPrefixes} (${item.openPrefixes} open)`}
              accent={item.openPrefixes > 0 ? "emerald" : "stone"}
            />
          )}
          {item.openSuffixes !== null && item.maxSuffixes !== null && (
            <StatPill
              label="Suffixes"
              value={`${item.suffixCount}/${item.maxSuffixes} (${item.openSuffixes} open)`}
              accent={item.openSuffixes > 0 ? "emerald" : "stone"}
            />
          )}
        </div>
      )}
    </div>
  );
}

function StatPill({
  label,
  value,
  accent = "stone",
}: {
  label: string;
  value: string;
  accent?: "stone" | "amber" | "sky" | "emerald";
}) {
  const colors = {
    stone: "bg-stone-900/70 text-stone-200 border-stone-700/60",
    amber: "bg-amber-950/60 text-amber-200 border-amber-500/30",
    sky: "bg-sky-950/60 text-sky-200 border-sky-500/30",
    emerald: "bg-emerald-950/60 text-emerald-200 border-emerald-500/30",
  };
  return (
    <span className={`inline-flex items-center gap-1 rounded-md border px-2 py-0.5 font-mono text-[11px] ${colors[accent]}`}>
      <span className="text-stone-400 font-sans">{label}:</span>
      <span>{value}</span>
    </span>
  );
}
