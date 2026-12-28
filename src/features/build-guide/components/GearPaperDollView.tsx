import { useMemo, useState } from "react";
import {
  CircleDot,
  Crown,
  FlaskConical,
  Footprints,
  Gem,
  Hand,
  Shield,
  Shirt,
  Sparkles,
  Swords,
  type LucideIcon,
} from "lucide-react";
import type { BuildItemSet, BuildItemSlot, BuildSummary } from "../../../core/types";

interface Props {
  itemSets: BuildItemSet[];
  selectedItemSetId: string | null;
  onSelectItemSet: (id: string) => void;
  summary: BuildSummary;
}

function slotAccent(rarity?: string): {
  border: string;
  titleColor: string;
  headerBg: string;
  glow: string;
} {
  switch ((rarity ?? "").trim().toLowerCase()) {
    case "unique":
      return {
        border: "border-orange-500/70",
        titleColor: "text-orange-300",
        headerBg: "from-orange-950/85 via-orange-950/45 to-stone-950/90",
        glow: "shadow-[0_0_16px_rgba(249,115,22,0.18)]",
      };
    case "rare":
      return {
        border: "border-amber-400/65",
        titleColor: "text-amber-200",
        headerBg: "from-amber-950/75 via-amber-950/35 to-stone-950/90",
        glow: "shadow-[0_0_14px_rgba(251,191,36,0.14)]",
      };
    case "magic":
      return {
        border: "border-sky-400/65",
        titleColor: "text-sky-200",
        headerBg: "from-sky-950/80 via-sky-950/40 to-stone-950/90",
        glow: "shadow-[0_0_14px_rgba(56,189,248,0.14)]",
      };
    default:
      return {
        border: "border-stone-700/80",
        titleColor: "text-stone-200",
        headerBg: "from-stone-900/90 to-stone-950/95",
        glow: "",
      };
  }
}

function formatStat(val: number | null | undefined, suffix = ""): string {
  if (val == null || !Number.isFinite(val)) return "—";
  return `${Math.round(val).toLocaleString()}${suffix}`;
}

export function GearPaperDollView({
  itemSets,
  selectedItemSetId,
  onSelectItemSet,
  summary,
}: Props) {
  const activeItemSet = useMemo(() => {
    if (itemSets.length === 0) return null;
    return itemSets.find((s) => s.id === selectedItemSetId) ?? itemSets[0];
  }, [itemSets, selectedItemSetId]);

  const [selectedSlotKey, setSelectedSlotKey] = useState<string | null>(null);

  const byKey = useMemo(() => {
    const map = new Map<string, BuildItemSlot>();
    const extras: BuildItemSlot[] = [];
    for (const s of activeItemSet?.slots ?? []) {
      const k = s.slot.toLowerCase().trim();
      if (k === "weapon 1" && !map.has("weapon1")) map.set("weapon1", s);
      else if ((k === "offhand 1" || k === "weapon 2" || k === "shield") && !map.has("offhand1"))
        map.set("offhand1", s);
      else if (k.includes("helm") && !map.has("helm")) map.set("helm", s);
      else if (k.includes("body") && !map.has("body")) map.set("body", s);
      else if (k.includes("amulet") && !map.has("amulet")) map.set("amulet", s);
      else if (k === "ring 1" && !map.has("ring1")) map.set("ring1", s);
      else if (k === "ring 2" && !map.has("ring2")) map.set("ring2", s);
      else if (k.includes("glove") && !map.has("gloves")) map.set("gloves", s);
      else if (k.includes("belt") && !map.has("belt")) map.set("belt", s);
      else if (k.includes("boot") && !map.has("boots")) map.set("boots", s);
      else if (k.startsWith("flask") && !map.has("flask1")) map.set("flask1", s);
      else if (k.startsWith("flask") && !map.has("flask2")) map.set("flask2", s);
      else if (k.startsWith("charm") && !map.has("charm1")) map.set("charm1", s);
      else if (k.startsWith("charm") && !map.has("charm2")) map.set("charm2", s);
      else if (k.startsWith("charm") && !map.has("charm3")) map.set("charm3", s);
      else extras.push(s);
    }
    return { map, extras };
  }, [activeItemSet]);

  const inspectedItem: BuildItemSlot | null = useMemo(() => {
    if (selectedSlotKey) {
      const fromMap = byKey.map.get(selectedSlotKey);
      if (fromMap) return fromMap;
      const fromExtra = byKey.extras.find((e) => e.itemId === selectedSlotKey);
      if (fromExtra) return fromExtra;
    }
    return activeItemSet?.slots[0] ?? null;
  }, [selectedSlotKey, byKey, activeItemSet]);

  if (!activeItemSet || activeItemSet.slots.length === 0) {
    return (
      <div className="rounded-xl border border-dashed border-stone-800 py-8 text-center text-xs text-stone-500">
        No equipped items found in this build.
      </div>
    );
  }

  return (
    <div className="space-y-3">
      {itemSets.length > 1 && (
        <div className="flex flex-wrap items-center gap-1.5">
          <span className="text-[11px] font-medium text-stone-400 mr-1">Item Set:</span>
          {itemSets.map((is) => (
            <button
              key={is.id}
              type="button"
              onClick={() => {
                onSelectItemSet(is.id);
                setSelectedSlotKey(null);
              }}
              className={`rounded-lg border px-2.5 py-1 text-xs font-medium cursor-pointer ${
                is.id === activeItemSet.id
                  ? "border-amber-500/50 bg-amber-950/50 text-amber-200"
                  : "border-stone-800 bg-stone-900 text-stone-400 hover:text-stone-200"
              }`}
            >
              {is.title}
            </button>
          ))}
        </div>
      )}

      <div className="grid gap-4 lg:grid-cols-[minmax(0,1.08fr)_minmax(0,1fr)]">
        {/* LEFT: PoE 2 Equipment Paper-Doll */}
        <div className="rounded-2xl border border-stone-800 bg-[#12110f] p-4 space-y-3">
          <div className="flex items-center justify-between text-[11px] text-stone-400">
            <span className="font-semibold uppercase tracking-wider text-stone-300">
              Equipment
            </span>
            <span>Hover or click any slot to inspect</span>
          </div>

          <div className="mx-auto max-w-[430px] rounded-xl border border-stone-800/80 bg-[#0b0a09] p-3">
            {/* Main Paper-Doll Grid */}
            <div className="grid grid-cols-5 gap-2 items-start">
              {/* Weapon 1 (Tall left) */}
              <PaperDollSlot
                slotKey="weapon1"
                label="Weapon 1"
                icon={Swords}
                item={byKey.map.get("weapon1")}
                selected={inspectedItem === byKey.map.get("weapon1")}
                onSelect={setSelectedSlotKey}
                className="col-span-1 row-span-3 h-[196px]"
              />

              {/* Top-Center: Helmet */}
              <div className="col-span-1" />
              <PaperDollSlot
                slotKey="helm"
                label="Helmet"
                icon={Crown}
                item={byKey.map.get("helm")}
                selected={inspectedItem === byKey.map.get("helm")}
                onSelect={setSelectedSlotKey}
                className="col-span-1 h-[62px]"
              />
              <div className="col-span-1 flex items-end justify-center pt-5">
                <PaperDollSlot
                  slotKey="amulet"
                  label="Amulet"
                  icon={Sparkles}
                  item={byKey.map.get("amulet")}
                  selected={inspectedItem === byKey.map.get("amulet")}
                  onSelect={setSelectedSlotKey}
                  className="h-[46px] w-full"
                />
              </div>

              {/* Offhand / Weapon 2 (Tall right) */}
              <PaperDollSlot
                slotKey="offhand1"
                label="Offhand"
                icon={Shield}
                item={byKey.map.get("offhand1")}
                selected={inspectedItem === byKey.map.get("offhand1")}
                onSelect={setSelectedSlotKey}
                className="col-span-1 row-span-3 h-[196px]"
              />

              {/* Middle: Ring 1 | Body Armour | Ring 2 */}
              <div className="col-span-1 flex items-center justify-center pt-6">
                <PaperDollSlot
                  slotKey="ring1"
                  label="Ring 1"
                  icon={CircleDot}
                  item={byKey.map.get("ring1")}
                  selected={inspectedItem === byKey.map.get("ring1")}
                  onSelect={setSelectedSlotKey}
                  className="h-[46px] w-full"
                />
              </div>
              <PaperDollSlot
                slotKey="body"
                label="Body"
                icon={Shirt}
                item={byKey.map.get("body")}
                selected={inspectedItem === byKey.map.get("body")}
                onSelect={setSelectedSlotKey}
                className="col-span-1 row-span-2 h-[126px]"
              />
              <div className="col-span-1 flex items-center justify-center pt-6">
                <PaperDollSlot
                  slotKey="ring2"
                  label="Ring 2"
                  icon={CircleDot}
                  item={byKey.map.get("ring2")}
                  selected={inspectedItem === byKey.map.get("ring2")}
                  onSelect={setSelectedSlotKey}
                  className="h-[46px] w-full"
                />
              </div>

              <div className="col-span-1" />
              <div className="col-span-1" />
            </div>

            {/* Bottom Gear Row: Gloves | Belt | Boots */}
            <div className="mt-2 grid grid-cols-5 gap-2 items-center">
              <div className="col-span-1" />
              <PaperDollSlot
                slotKey="gloves"
                label="Gloves"
                icon={Hand}
                item={byKey.map.get("gloves")}
                selected={inspectedItem === byKey.map.get("gloves")}
                onSelect={setSelectedSlotKey}
                className="col-span-1 h-[66px]"
              />
              <PaperDollSlot
                slotKey="belt"
                label="Belt"
                icon={Shield}
                item={byKey.map.get("belt")}
                selected={inspectedItem === byKey.map.get("belt")}
                onSelect={setSelectedSlotKey}
                className="col-span-1 h-[42px]"
              />
              <PaperDollSlot
                slotKey="boots"
                label="Boots"
                icon={Footprints}
                item={byKey.map.get("boots")}
                selected={inspectedItem === byKey.map.get("boots")}
                onSelect={setSelectedSlotKey}
                className="col-span-1 h-[66px]"
              />
              <div className="col-span-1" />
            </div>

            {/* Flasks & Charms Strip */}
            <div className="mt-3 grid grid-cols-5 gap-2 border-t border-stone-800/80 pt-3">
              <PaperDollSlot
                slotKey="flask1"
                label="Flask 1"
                icon={FlaskConical}
                item={byKey.map.get("flask1")}
                selected={inspectedItem === byKey.map.get("flask1")}
                onSelect={setSelectedSlotKey}
                className="h-[74px]"
              />
              <PaperDollSlot
                slotKey="charm1"
                label="Charm 1"
                icon={Gem}
                item={byKey.map.get("charm1")}
                selected={inspectedItem === byKey.map.get("charm1")}
                onSelect={setSelectedSlotKey}
                className="h-[74px]"
              />
              <PaperDollSlot
                slotKey="charm2"
                label="Charm 2"
                icon={Gem}
                item={byKey.map.get("charm2")}
                selected={inspectedItem === byKey.map.get("charm2")}
                onSelect={setSelectedSlotKey}
                className="h-[74px]"
              />
              <PaperDollSlot
                slotKey="charm3"
                label="Charm 3"
                icon={Gem}
                item={byKey.map.get("charm3")}
                selected={inspectedItem === byKey.map.get("charm3")}
                onSelect={setSelectedSlotKey}
                className="h-[74px]"
              />
              <PaperDollSlot
                slotKey="flask2"
                label="Flask 2"
                icon={FlaskConical}
                item={byKey.map.get("flask2")}
                selected={inspectedItem === byKey.map.get("flask2")}
                onSelect={setSelectedSlotKey}
                className="h-[74px]"
              />
            </div>

            {byKey.extras.length > 0 && (
              <div className="mt-3 flex flex-wrap gap-1.5 border-t border-stone-800/80 pt-2.5">
                {byKey.extras.map((ex) => {
                  const accent = slotAccent(ex.rarity);
                  const active = inspectedItem === ex;
                  return (
                    <button
                      key={ex.itemId}
                      type="button"
                      onClick={() => setSelectedSlotKey(ex.itemId)}
                      className={`rounded-lg border px-2 py-1 text-[10px] font-medium cursor-pointer ${
                        active ? `${accent.border} bg-stone-900` : "border-stone-800 bg-stone-950"
                      } ${accent.titleColor}`}
                    >
                      {ex.slot}: {ex.name}
                    </button>
                  );
                })}
              </div>
            )}
          </div>
        </div>

        {/* RIGHT: PoE 2 Style Item Tooltip + Character Stats */}
        <div className="space-y-3">
          {inspectedItem && (
            <div
              className={`overflow-hidden rounded-xl border bg-[#0c0b09] shadow-xl ${
                slotAccent(inspectedItem.rarity).border
              } ${slotAccent(inspectedItem.rarity).glow}`}
            >
              <div
                className={`border-b border-stone-800/90 bg-gradient-to-b px-4 py-3 text-center ${
                  slotAccent(inspectedItem.rarity).headerBg
                }`}
              >
                <div className="text-[10px] font-mono uppercase tracking-widest text-stone-400">
                  {inspectedItem.slot} · {inspectedItem.rarity}
                </div>
                <div
                  className={`mt-0.5 text-base font-bold tracking-wide ${
                    slotAccent(inspectedItem.rarity).titleColor
                  }`}
                >
                  {inspectedItem.name}
                </div>
                {inspectedItem.baseType && inspectedItem.baseType !== inspectedItem.name && (
                  <div className="text-xs font-medium text-stone-200/90">
                    {inspectedItem.baseType}
                  </div>
                )}
              </div>

              <div className="px-4 py-3 space-y-1.5 text-center">
                {inspectedItem.keyMods.length > 0 ? (
                  inspectedItem.keyMods.map((mod, idx) => (
                    <p
                      key={idx}
                      className="text-xs leading-snug text-indigo-300"
                    >
                      {mod}
                    </p>
                  ))
                ) : (
                  <p className="text-xs italic text-stone-500">
                    {inspectedItem.rarity.toLowerCase() === "unique"
                      ? "Unique item — inspect exact rolls on PoE 2 Trade or your planner."
                      : "No modifier details included in this build export."}
                  </p>
                )}
              </div>
            </div>
          )}

          {/* Character Stats Summary Card (matches right column of screenshot) */}
          <div className="rounded-xl border border-stone-800 bg-[#141311] p-3.5 space-y-3">
            <div className="text-[10px] font-bold uppercase tracking-wider text-stone-400">
              Character Stats
            </div>

            <div className="grid grid-cols-2 gap-1.5 text-[11px]">
              <ResPill label="Fire" value={formatStat(summary.fireRes, "%")} color="text-orange-300 border-orange-500/30 bg-orange-950/25" />
              <ResPill label="Cold" value={formatStat(summary.coldRes, "%")} color="text-sky-300 border-sky-500/30 bg-sky-950/25" />
              <ResPill label="Lightning" value={formatStat(summary.lightningRes, "%")} color="text-amber-300 border-amber-500/30 bg-amber-950/25" />
              <ResPill label="Chaos" value={formatStat(summary.chaosRes, "%")} color="text-fuchsia-300 border-fuchsia-500/30 bg-fuchsia-950/25" />
            </div>

            <div className="space-y-1.5 text-[11px]">
              <StatRow label="Life" value={formatStat(summary.life)} />
              <StatRow label="Energy Shield" value={formatStat(summary.energyShield)} />
              <StatRow label="Mana" value={formatStat(summary.mana)} />
              <StatRow label="Spirit" value={formatStat(summary.spirit)} />
              <StatRow label="Armour" value={formatStat(summary.armour)} />
              <StatRow label="Evasion" value={formatStat(summary.evasion)} />
            </div>

            {summary.life == null &&
              summary.energyShield == null &&
              summary.fireRes == null && (
                <p className="text-[10px] text-stone-500">
                  Tip: PoE 2 <code>.build</code> files don&apos;t include computed stats — import a
                  PoB2 code to populate Resistances, Life, ES, and DPS here.
                </p>
              )}
          </div>
        </div>
      </div>
    </div>
  );
}

function PaperDollSlot({
  slotKey,
  label,
  icon: Icon,
  item,
  selected,
  onSelect,
  className = "",
}: {
  slotKey: string;
  label: string;
  icon: LucideIcon;
  item?: BuildItemSlot;
  selected: boolean;
  onSelect: (k: string) => void;
  className?: string;
}) {
  const accent = slotAccent(item?.rarity);
  return (
    <button
      type="button"
      disabled={!item}
      onMouseEnter={() => item && onSelect(slotKey)}
      onClick={() => item && onSelect(slotKey)}
      title={item ? `${item.slot}: ${item.name}` : `${label} (Empty)`}
      className={`group relative flex flex-col items-center justify-center rounded-lg border px-1 py-1 text-center transition-all ${className} ${
        item
          ? `cursor-pointer bg-gradient-to-b ${accent.headerBg} ${accent.border} ${
              selected ? "ring-2 ring-amber-400/70 scale-[1.02]" : "hover:brightness-125"
            }`
          : "cursor-default border-stone-800/70 bg-stone-950/60 opacity-45"
      }`}
    >
      <Icon
        className={`h-4 w-4 shrink-0 ${
          item ? accent.titleColor : "text-stone-600"
        }`}
      />
      <span
        className={`mt-1 line-clamp-2 text-[9px] font-medium leading-tight ${
          item ? "text-stone-200" : "text-stone-600"
        }`}
      >
        {item ? item.name : label}
      </span>
    </button>
  );
}

function ResPill({ label, value, color }: { label: string; value: string; color: string }) {
  return (
    <div className={`flex items-center justify-between rounded-md border px-2 py-1 ${color}`}>
      <span className="opacity-80">{label}</span>
      <span className="font-mono font-bold">{value}</span>
    </div>
  );
}

function StatRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-center justify-between rounded-md border border-stone-800/80 bg-stone-950/70 px-2.5 py-1">
      <span className="text-stone-400">{label}</span>
      <span className="font-mono font-semibold text-stone-100">{value}</span>
    </div>
  );
}
