import { useEffect, useMemo, useState } from "react";
import {
  Check,
  CircleDot,
  Crown,
  FlaskConical,
  Footprints,
  Gem,
  Hand,
  LayoutGrid,
  List,
  Pin,
  Search,
  Shield,
  Shirt,
  Sparkles,
  Swords,
  type LucideIcon,
} from "lucide-react";
import { api } from "../../../core/bridge/tauriBridge";
import type { BuildItemSet, BuildItemSlot, BuildSummary } from "../../../core/types";
import {
  getRarityTheme,
  mapBuildSlots,
  parseBuildItemDetails,
  type PaperDollSlotKey,
} from "./gearSlotUtils";
import { itemIconMemoryCache, mergeItemIconCache } from "./iconCache";

interface Props {
  itemSets: BuildItemSet[];
  selectedItemSetId: string | null;
  onSelectItemSet: (id: string) => void;
  summary: BuildSummary;
}

type ViewMode = "paperdoll" | "ledger";
type RarityFilter = "all" | "unique" | "rare" | "magic" | "normal";

interface HoverState {
  key: string;
  item: BuildItemSlot;
  x: number;
  y: number;
}

function itemIconLookupKey(item: BuildItemSlot): string {
  const rarity = (item.rarity ?? "").trim().toLowerCase();
  const base = (item.baseType ?? "").trim().toLowerCase();
  const name = (item.name ?? "").trim().toLowerCase();
  return rarity === "unique" ? `u:${name}|${base}` : `b:${base}|${name}`;
}

function formatStat(val: number | null | undefined, suffix = ""): string {
  if (val == null || !Number.isFinite(val)) return "—";
  return `${Math.round(val).toLocaleString()}${suffix}`;
}

function formatMoveSpeed(val: number | null | undefined): string | null {
  if (val == null || !Number.isFinite(val)) return null;
  const pct = val <= 4 ? Math.round((val - 1) * 100) : Math.round(val);
  return `${pct >= 0 ? "+" : ""}${pct}%`;
}

function getSlotIcon(slotName: string): LucideIcon {
  const k = slotName.toLowerCase();
  if (k.includes("weapon 1") || k.includes("bow") || k.includes("staff")) return Swords;
  if (
    k.includes("offhand") ||
    k.includes("weapon 2") ||
    k.includes("shield") ||
    k.includes("quiver")
  )
    return Shield;
  if (k.includes("helm")) return Crown;
  if (k.includes("amulet")) return Sparkles;
  if (k.includes("body")) return Shirt;
  if (k.includes("ring")) return CircleDot;
  if (k.includes("glove")) return Hand;
  if (k.includes("belt")) return Shield;
  if (k.includes("boot")) return Footprints;
  if (k.includes("flask")) return FlaskConical;
  if (k.includes("charm") || k.includes("jewel")) return Gem;
  return Shield;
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

  const [viewMode, setViewMode] = useState<ViewMode>("paperdoll");
  const [pinnedKey, setPinnedKey] = useState<string | null>(null);
  const [hoverState, setHoverState] = useState<HoverState | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [rarityFilter, setRarityFilter] = useState<RarityFilter>("all");
  const [inspectedActionId, setInspectedActionId] = useState<string | null>(null);
  const [itemIcons, setItemIcons] = useState<Record<string, string>>(() => ({
    ...itemIconMemoryCache,
  }));

  // Lazily fetch & disk-cache real PoE 2 item artwork from poe2db.tw in small parallel batches.
  useEffect(() => {
    const slots = activeItemSet?.slots ?? [];
    if (slots.length === 0) return;

    const seen = new Set<string>();
    const queries: Array<{ key: string; name: string; baseType: string; rarity: string }> = [];
    for (const s of slots) {
      const k = itemIconLookupKey(s);
      if (seen.has(k) || itemIconMemoryCache[k]) continue;
      seen.add(k);
      queries.push({
        key: k,
        name: s.name,
        baseType: s.baseType,
        rarity: s.rarity,
      });
    }
    if (queries.length === 0) return;

    let cancelled = false;
    const BATCH_SIZE = 6;
    const batches: (typeof queries)[] = [];
    for (let i = 0; i < queries.length; i += BATCH_SIZE) {
      batches.push(queries.slice(i, i + BATCH_SIZE));
    }

    (async () => {
      await Promise.all(
        batches.map(async (batch) => {
          try {
            const resolved = await api.resolveItemIcons(batch);
            if (!cancelled && Object.keys(resolved).length > 0) {
              setItemIcons(mergeItemIconCache(resolved));
            }
          } catch {
            // Silently fall back to vector icons when offline.
          }
        })
      );
    })();

    return () => {
      cancelled = true;
    };
  }, [activeItemSet]); // eslint-disable-line react-hooks/exhaustive-deps

  const mapped = useMemo(
    () => mapBuildSlots(activeItemSet?.slots ?? []),
    [activeItemSet]
  );

  const resolveByKey = (key: string | null): BuildItemSlot | null => {
    if (!key) return null;
    const fromMap = mapped.map.get(key as PaperDollSlotKey);
    if (fromMap) return fromMap;
    return mapped.extras.find((e) => e.itemId === key) ?? null;
  };

  // Fixed right-side inspector stays on the pinned item (or first item by default).
  const inspectedItem: BuildItemSlot | null = useMemo(() => {
    return resolveByKey(pinnedKey) ?? activeItemSet?.slots[0] ?? null;
  }, [pinnedKey, mapped, activeItemSet]);

  const inspectedDetails = useMemo(
    () => (inspectedItem ? parseBuildItemDetails(inspectedItem) : null),
    [inspectedItem]
  );

  const isPinnedActive = Boolean(pinnedKey && resolveByKey(pinnedKey) === inspectedItem);

  const hoveredDetails = useMemo(
    () => (hoverState ? parseBuildItemDetails(hoverState.item) : null),
    [hoverState]
  );

  const filteredLedgerSlots = useMemo(() => {
    const slots = activeItemSet?.slots ?? [];
    const q = searchQuery.trim().toLowerCase();
    return slots.filter((s) => {
      const r = (s.rarity ?? "normal").trim().toLowerCase();
      if (rarityFilter !== "all" && r !== rarityFilter) return false;
      if (!q) return true;
      return (
        s.slot.toLowerCase().includes(q) ||
        s.name.toLowerCase().includes(q) ||
        s.baseType.toLowerCase().includes(q) ||
        s.keyMods.some((m) => m.toLowerCase().includes(q))
      );
    });
  }, [activeItemSet, searchQuery, rarityFilter]);

  const handleInspectItem = async (item: BuildItemSlot) => {
    const text =
      item.rawText?.trim() ||
      [
        `Rarity: ${item.rarity.toUpperCase()}`,
        item.name,
        item.baseType && item.baseType !== item.name ? item.baseType : null,
        "--------",
        ...item.keyMods,
      ]
        .filter(Boolean)
        .join("\n");
    try {
      await api.parseItemText(text, true);
      setInspectedActionId(item.itemId);
      window.setTimeout(
        () => setInspectedActionId((prev) => (prev === item.itemId ? null : prev)),
        1800
      );
    } catch {
      // Non-parseable item summary text is safely ignored.
    }
  };

  const handleSelectItemSet = (id: string) => {
    onSelectItemSet(id);
    setPinnedKey(null);
    setHoverState(null);
  };

  const handleSlotHover = (
    key: string,
    item: BuildItemSlot,
    e: React.MouseEvent<HTMLElement>
  ) => {
    setHoverState({ key, item, x: e.clientX, y: e.clientY });
  };

  const moveSpeedText = formatMoveSpeed(summary.movementSpeed);
  const hasAnyStats =
    summary.life != null ||
    summary.energyShield != null ||
    summary.fireRes != null ||
    summary.totalDps != null;

  if (!activeItemSet || activeItemSet.slots.length === 0) {
    return (
      <div className="border border-dashed border-outline-variant bg-surface-container-low py-10 text-center">
        <Shield className="mx-auto mb-2 h-5 w-5 text-outline" />
        <p className="text-xs font-medium text-stone-300">No equipped items found in this build.</p>
        <p className="mt-1 text-[11px] text-stone-500">
          Import a PoB2 code or PoE 2 <code className="text-stone-400">.build</code> file with gear
          to populate the equipment ledger.
        </p>
      </div>
    );
  }

  return (
    <div className="space-y-3">
      {/* Top Toolbar: Item Sets, Summary Breakdown, View Switcher */}
      <div className="flex flex-wrap items-center justify-between gap-2.5 border border-outline-variant bg-surface-container-low px-3.5 py-2.5">
        <div className="flex flex-wrap items-center gap-2">
          {itemSets.length > 1 ? (
            <div className="flex flex-wrap items-center gap-1">
              <span className="mr-1 font-mono text-[10px] uppercase tracking-wider text-stone-500">
                Item Set
              </span>
              {itemSets.map((is) => (
                <button
                  key={is.id}
                  type="button"
                  onClick={() => handleSelectItemSet(is.id)}
                  className={`border px-2.5 py-1 text-[11px] font-medium cursor-pointer ${
                    is.id === activeItemSet.id
                      ? "border-primary/70 bg-amber-950/60 text-primary"
                      : "border-outline-variant bg-surface-container-lowest text-stone-400 hover:text-stone-200"
                  }`}
                >
                  {is.title}
                </button>
              ))}
            </div>
          ) : (
            <span className="font-mono text-[11px] font-semibold uppercase tracking-wider text-primary">
              {activeItemSet.title}
            </span>
          )}

          <span className="hidden h-3.5 w-px bg-outline-variant sm:inline-block" />

          {/* Slot & Rarity Counts */}
          <div className="flex flex-wrap items-center gap-2 font-mono text-[10px] text-stone-400">
            <span className="border border-outline-variant bg-surface-container-lowest px-2 py-0.5 text-stone-200">
              {mapped.filledCount}/{mapped.totalCount} Slots
            </span>
            {mapped.rarityCounts.unique > 0 && (
              <span className="inline-flex items-center gap-1 text-[#f6a56e]">
                <span className="h-1.5 w-1.5 rounded-full bg-[#f07d3a]" />
                {mapped.rarityCounts.unique} Unique
              </span>
            )}
            {mapped.rarityCounts.rare > 0 && (
              <span className="inline-flex items-center gap-1 text-[#f2d68b]">
                <span className="h-1.5 w-1.5 rounded-full bg-[#e5c064]" />
                {mapped.rarityCounts.rare} Rare
              </span>
            )}
            {mapped.rarityCounts.magic > 0 && (
              <span className="inline-flex items-center gap-1 text-[#9cd9ff]">
                <span className="h-1.5 w-1.5 rounded-full bg-[#81cfff]" />
                {mapped.rarityCounts.magic} Magic
              </span>
            )}
            {mapped.extras.length > 0 && (
              <span className="text-stone-500">+{mapped.extras.length} Extra</span>
            )}
          </div>
        </div>

        {/* View Mode Switcher */}
        <div className="flex items-center border border-outline-variant bg-surface-container-lowest">
          <button
            type="button"
            onClick={() => setViewMode("paperdoll")}
            className={`inline-flex items-center gap-1.5 px-2.5 py-1 text-[11px] font-medium cursor-pointer ${
              viewMode === "paperdoll"
                ? "bg-primary-container/25 text-primary"
                : "text-stone-400 hover:text-stone-200"
            }`}
          >
            <LayoutGrid className="h-3.5 w-3.5" />
            <span>Paper-Doll</span>
          </button>
          <span className="h-4 w-px bg-outline-variant" />
          <button
            type="button"
            onClick={() => setViewMode("ledger")}
            className={`inline-flex items-center gap-1.5 px-2.5 py-1 text-[11px] font-medium cursor-pointer ${
              viewMode === "ledger"
                ? "bg-primary-container/25 text-primary"
                : "text-stone-400 hover:text-stone-200"
            }`}
          >
            <List className="h-3.5 w-3.5" />
            <span>Slot Ledger</span>
          </button>
        </div>
      </div>

      {/* Main Content Split */}
      <div className="grid gap-4 lg:grid-cols-[minmax(0,1.12fr)_minmax(0,1fr)]">
        {/* LEFT COLUMN */}
        {viewMode === "paperdoll" ? (
          <div className="exile-brackets border border-outline-variant bg-surface-container-low p-4 space-y-3">
            <div className="flex items-center justify-between text-[11px]">
              <span className="font-mono font-bold uppercase tracking-widest text-stone-300">
                Equipment Layout
              </span>
              <span className="text-stone-500">
                Hover for in-game tooltip · Click to pin
              </span>
            </div>

            <div
              className="mx-auto max-w-[460px] border border-outline-variant bg-surface-container-lowest p-3.5"
              onMouseLeave={() => setHoverState(null)}
            >
              {/* Upper Paper-Doll: Weapons | Helm + Amulet | Rings + Body Armour */}
              <div className="grid grid-cols-5 grid-rows-[68px_54px_68px] gap-2">
                <PaperDollSlot
                  slotKey="weapon1"
                  label="Weapon 1"
                  icon={Swords}
                  item={mapped.map.get("weapon1")}
                  iconSrc={
                    mapped.map.get("weapon1")
                      ? itemIcons[itemIconLookupKey(mapped.map.get("weapon1")!)]
                      : undefined
                  }
                  selected={inspectedItem === mapped.map.get("weapon1")}
                  pinned={pinnedKey === "weapon1"}
                  onHover={handleSlotHover}
                  onLeave={() => setHoverState(null)}
                  onPin={setPinnedKey}
                  className="col-start-1 row-start-1 row-span-3"
                />

                <PaperDollSlot
                  slotKey="helm"
                  label="Helmet"
                  icon={Crown}
                  item={mapped.map.get("helm")}
                  iconSrc={
                    mapped.map.get("helm")
                      ? itemIcons[itemIconLookupKey(mapped.map.get("helm")!)]
                      : undefined
                  }
                  selected={inspectedItem === mapped.map.get("helm")}
                  pinned={pinnedKey === "helm"}
                  onHover={handleSlotHover}
                  onLeave={() => setHoverState(null)}
                  onPin={setPinnedKey}
                  className="col-start-3 row-start-1"
                />

                <div className="col-start-4 row-start-1 flex items-end">
                  <PaperDollSlot
                    slotKey="amulet"
                    label="Amulet"
                    icon={Sparkles}
                    item={mapped.map.get("amulet")}
                    iconSrc={
                      mapped.map.get("amulet")
                        ? itemIcons[itemIconLookupKey(mapped.map.get("amulet")!)]
                        : undefined
                    }
                    selected={inspectedItem === mapped.map.get("amulet")}
                    pinned={pinnedKey === "amulet"}
                    onHover={handleSlotHover}
                    onLeave={() => setHoverState(null)}
                    onPin={setPinnedKey}
                    className="h-[48px] w-full"
                    compact
                  />
                </div>

                <PaperDollSlot
                  slotKey="offhand1"
                  label="Offhand"
                  icon={Shield}
                  item={mapped.map.get("offhand1")}
                  iconSrc={
                    mapped.map.get("offhand1")
                      ? itemIcons[itemIconLookupKey(mapped.map.get("offhand1")!)]
                      : undefined
                  }
                  selected={inspectedItem === mapped.map.get("offhand1")}
                  pinned={pinnedKey === "offhand1"}
                  onHover={handleSlotHover}
                  onLeave={() => setHoverState(null)}
                  onPin={setPinnedKey}
                  className="col-start-5 row-start-1 row-span-3"
                />

                <div className="col-start-2 row-start-2 flex items-center">
                  <PaperDollSlot
                    slotKey="ring1"
                    label="Ring 1"
                    icon={CircleDot}
                    item={mapped.map.get("ring1")}
                    iconSrc={
                      mapped.map.get("ring1")
                        ? itemIcons[itemIconLookupKey(mapped.map.get("ring1")!)]
                        : undefined
                    }
                    selected={inspectedItem === mapped.map.get("ring1")}
                    pinned={pinnedKey === "ring1"}
                    onHover={handleSlotHover}
                    onLeave={() => setHoverState(null)}
                    onPin={setPinnedKey}
                    className="h-[48px] w-full"
                    compact
                  />
                </div>

                <PaperDollSlot
                  slotKey="body"
                  label="Body Armour"
                  icon={Shirt}
                  item={mapped.map.get("body")}
                  iconSrc={
                    mapped.map.get("body")
                      ? itemIcons[itemIconLookupKey(mapped.map.get("body")!)]
                      : undefined
                  }
                  selected={inspectedItem === mapped.map.get("body")}
                  pinned={pinnedKey === "body"}
                  onHover={handleSlotHover}
                  onLeave={() => setHoverState(null)}
                  onPin={setPinnedKey}
                  className="col-start-3 row-start-2 row-span-2"
                />

                <div className="col-start-4 row-start-2 flex items-center">
                  <PaperDollSlot
                    slotKey="ring2"
                    label="Ring 2"
                    icon={CircleDot}
                    item={mapped.map.get("ring2")}
                    iconSrc={
                      mapped.map.get("ring2")
                        ? itemIcons[itemIconLookupKey(mapped.map.get("ring2")!)]
                        : undefined
                    }
                    selected={inspectedItem === mapped.map.get("ring2")}
                    pinned={pinnedKey === "ring2"}
                    onHover={handleSlotHover}
                    onLeave={() => setHoverState(null)}
                    onPin={setPinnedKey}
                    className="h-[48px] w-full"
                    compact
                  />
                </div>
              </div>

              {/* Lower Gear Row: Gloves | Belt | Boots */}
              <div className="mt-2 grid grid-cols-5 grid-rows-[68px] gap-2">
                <PaperDollSlot
                  slotKey="gloves"
                  label="Gloves"
                  icon={Hand}
                  item={mapped.map.get("gloves")}
                  iconSrc={
                    mapped.map.get("gloves")
                      ? itemIcons[itemIconLookupKey(mapped.map.get("gloves")!)]
                      : undefined
                  }
                  selected={inspectedItem === mapped.map.get("gloves")}
                  pinned={pinnedKey === "gloves"}
                  onHover={handleSlotHover}
                  onLeave={() => setHoverState(null)}
                  onPin={setPinnedKey}
                  className="col-start-2"
                />
                <div className="col-start-3 flex items-end">
                  <PaperDollSlot
                    slotKey="belt"
                    label="Belt"
                    icon={Shield}
                    item={mapped.map.get("belt")}
                    iconSrc={
                      mapped.map.get("belt")
                        ? itemIcons[itemIconLookupKey(mapped.map.get("belt")!)]
                        : undefined
                    }
                    selected={inspectedItem === mapped.map.get("belt")}
                    pinned={pinnedKey === "belt"}
                    onHover={handleSlotHover}
                    onLeave={() => setHoverState(null)}
                    onPin={setPinnedKey}
                    className="h-[44px] w-full"
                    compact
                  />
                </div>
                <PaperDollSlot
                  slotKey="boots"
                  label="Boots"
                  icon={Footprints}
                  item={mapped.map.get("boots")}
                  iconSrc={
                    mapped.map.get("boots")
                      ? itemIcons[itemIconLookupKey(mapped.map.get("boots")!)]
                      : undefined
                  }
                  selected={inspectedItem === mapped.map.get("boots")}
                  pinned={pinnedKey === "boots"}
                  onHover={handleSlotHover}
                  onLeave={() => setHoverState(null)}
                  onPin={setPinnedKey}
                  className="col-start-4"
                />
              </div>

              {/* Flasks & Charms Tray */}
              <div className="mt-3.5 border-t border-outline-variant pt-2.5">
                <div className="mb-2 flex items-center justify-between font-mono text-[9px] uppercase tracking-widest text-stone-500">
                  <span>Flask</span>
                  <span>Charms</span>
                  <span>Flask</span>
                </div>
                <div className="grid grid-cols-5 gap-2">
                  {(
                    [
                      ["flask1", "Flask 1", FlaskConical],
                      ["charm1", "Charm 1", Gem],
                      ["charm2", "Charm 2", Gem],
                      ["charm3", "Charm 3", Gem],
                      ["flask2", "Flask 2", FlaskConical],
                    ] as const
                  ).map(([slotKey, label, Icon]) => {
                    const slotItem = mapped.map.get(slotKey);
                    return (
                      <PaperDollSlot
                        key={slotKey}
                        slotKey={slotKey}
                        label={label}
                        icon={Icon}
                        item={slotItem}
                        iconSrc={slotItem ? itemIcons[itemIconLookupKey(slotItem)] : undefined}
                        selected={inspectedItem === slotItem}
                        pinned={pinnedKey === slotKey}
                        onHover={handleSlotHover}
                        onLeave={() => setHoverState(null)}
                        onPin={setPinnedKey}
                        className="h-[72px]"
                      />
                    );
                  })}
                </div>
              </div>

              {/* Extra / Jewels Strip */}
              {mapped.extras.length > 0 && (
                <div className="mt-3.5 border-t border-outline-variant pt-2.5">
                  <div className="mb-1.5 font-mono text-[9px] uppercase tracking-widest text-stone-500">
                    Jewels &amp; Additional Slots
                  </div>
                  <div className="flex flex-wrap gap-1.5">
                    {mapped.extras.map((ex) => {
                      const theme = getRarityTheme(ex.rarity);
                      const isSelected = inspectedItem === ex;
                      const src = itemIcons[itemIconLookupKey(ex)];
                      return (
                        <button
                          key={ex.itemId}
                          type="button"
                          onMouseEnter={(e) => handleSlotHover(ex.itemId, ex, e)}
                          onMouseMove={(e) => handleSlotHover(ex.itemId, ex, e)}
                          onMouseLeave={() => setHoverState(null)}
                          onClick={() => setPinnedKey(ex.itemId)}
                          className={`inline-flex items-center gap-1.5 border px-2 py-1 text-[10px] font-medium cursor-pointer ${
                            isSelected
                              ? `${theme.border} ${theme.headerBg} ${theme.titleColor}`
                              : "border-outline-variant bg-surface-container-low text-stone-300 hover:border-outline"
                          }`}
                        >
                          {src ? (
                            <img src={src} alt="" className="h-4 w-4 shrink-0 object-contain" />
                          ) : (
                            <span className={`h-1.5 w-1.5 rounded-full ${theme.dotClass}`} />
                          )}
                          <span className="font-mono text-[9px] text-stone-500">{ex.slot}:</span>
                          <span>{ex.name}</span>
                        </button>
                      );
                    })}
                  </div>
                </div>
              )}
            </div>
          </div>
        ) : (
          /* SLOT LEDGER VIEW */
          <div className="border border-outline-variant bg-surface-container-low p-4 space-y-3">
            <div className="flex flex-wrap items-center gap-2">
              <div className="relative flex-1 min-w-[180px]">
                <Search className="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-stone-500" />
                <input
                  type="text"
                  value={searchQuery}
                  onChange={(e) => setSearchQuery(e.target.value)}
                  placeholder="Filter slot, item name, or mod..."
                  className="w-full border border-outline-variant bg-surface-container-lowest py-1.5 pl-8 pr-2.5 text-xs text-stone-100 placeholder:text-stone-500"
                />
              </div>
              <div className="flex flex-wrap items-center gap-1">
                {(["all", "unique", "rare", "magic", "normal"] as const).map((rf) => (
                  <button
                    key={rf}
                    type="button"
                    onClick={() => setRarityFilter(rf)}
                    className={`border px-2 py-1 font-mono text-[10px] uppercase cursor-pointer ${
                      rarityFilter === rf
                        ? "border-primary/70 bg-amber-950/60 text-primary"
                        : "border-outline-variant bg-surface-container-lowest text-stone-400 hover:text-stone-200"
                    }`}
                  >
                    {rf}
                  </button>
                ))}
              </div>
            </div>

            {filteredLedgerSlots.length === 0 ? (
              <div className="border border-dashed border-outline-variant bg-surface-container-lowest py-8 text-center text-xs text-stone-500">
                No equipped items match your filter.
              </div>
            ) : (
              <div className="max-h-[430px] divide-y divide-outline-variant overflow-y-auto border border-outline-variant bg-surface-container-lowest">
                {filteredLedgerSlots.map((item) => {
                  const theme = getRarityTheme(item.rarity);
                  const Icon = getSlotIcon(item.slot);
                  const isSelected = inspectedItem === item;
                  const topMod = item.keyMods[0] ?? null;
                  const src = itemIcons[itemIconLookupKey(item)];
                  return (
                    <button
                      key={`${item.slot}-${item.itemId}`}
                      type="button"
                      onMouseEnter={(e) => handleSlotHover(item.itemId, item, e)}
                      onMouseMove={(e) => handleSlotHover(item.itemId, item, e)}
                      onMouseLeave={() => setHoverState(null)}
                      onClick={() => setPinnedKey(item.itemId)}
                      className={`flex w-full items-start gap-3 px-3 py-2.5 text-left cursor-pointer ${
                        isSelected
                          ? `${theme.headerBg} border-l-2 border-l-primary`
                          : "hover:bg-surface-container-low"
                      }`}
                    >
                      <div
                        className={`mt-0.5 flex h-8 w-8 shrink-0 items-center justify-center border ${theme.border} ${theme.headerBg} p-0.5`}
                      >
                        {src ? (
                          <img src={src} alt={item.name} className="h-full w-full object-contain" />
                        ) : (
                          <Icon className={`h-3.5 w-3.5 ${theme.titleColor}`} />
                        )}
                      </div>
                      <div className="min-w-0 flex-1">
                        <div className="flex flex-wrap items-center justify-between gap-2">
                          <div className="flex items-center gap-2 min-w-0">
                            <span className={`truncate text-xs font-semibold ${theme.titleColor}`}>
                              {item.name}
                            </span>
                            {item.baseType && item.baseType !== item.name && (
                              <span className="hidden truncate text-[10px] text-stone-500 sm:inline">
                                {item.baseType}
                              </span>
                            )}
                          </div>
                          <span className="shrink-0 font-mono text-[9px] uppercase tracking-wider text-stone-400">
                            {item.slot}
                          </span>
                        </div>
                        <div className="mt-1 flex items-center justify-between gap-2">
                          <span className="truncate text-[11px] text-stone-300/90">
                            {topMod ?? "No modifier preview"}
                          </span>
                          <span
                            className={`shrink-0 border px-1.5 py-0.2 font-mono text-[9px] uppercase ${theme.badgeClass}`}
                          >
                            {theme.label}
                          </span>
                        </div>
                      </div>
                    </button>
                  );
                })}
              </div>
            )}
          </div>
        )}

        {/* RIGHT COLUMN: ITEM INSPECTOR + CHARACTER STATS */}
        <div className="space-y-3">
          {inspectedItem && inspectedDetails && (
            <ItemInspectorCard
              item={inspectedItem}
              iconSrc={itemIcons[itemIconLookupKey(inspectedItem)]}
              details={inspectedDetails}
              isPinned={isPinnedActive}
              isInspected={inspectedActionId === inspectedItem.itemId}
              onInspect={() => handleInspectItem(inspectedItem)}
              onUnpin={() => setPinnedKey(null)}
            />
          )}

          {/* Character Stats & Resistances */}
          <div className="border border-outline-variant bg-surface-container-low p-3.5 space-y-3">
            <div className="flex items-center justify-between">
              <span className="font-mono text-[10px] font-bold uppercase tracking-widest text-stone-300">
                Character Vitals &amp; Caps
              </span>
              {summary.totalDps != null && (
                <span className="font-mono text-[11px] font-bold text-primary">
                  {formatStat(summary.totalDps)} DPS
                </span>
              )}
            </div>

            <div className="grid grid-cols-2 gap-2">
              <ResBar
                label="Fire"
                value={summary.fireRes}
                barColor="bg-[#f07d3a]"
                textColor="text-[#f6a56e]"
              />
              <ResBar
                label="Cold"
                value={summary.coldRes}
                barColor="bg-[#81cfff]"
                textColor="text-[#9cd9ff]"
              />
              <ResBar
                label="Lightning"
                value={summary.lightningRes}
                barColor="bg-[#e5c064]"
                textColor="text-[#f2d68b]"
              />
              <ResBar
                label="Chaos"
                value={summary.chaosRes}
                barColor="bg-[#c084fc]"
                textColor="text-[#d8b4fe]"
              />
            </div>

            <div className="grid grid-cols-2 gap-1.5 text-[11px]">
              <StatCell label="Life" value={formatStat(summary.life)} accent="text-[#ffb4ab]" />
              <StatCell
                label="Energy Shield"
                value={formatStat(summary.energyShield)}
                accent="text-[#81cfff]"
              />
              <StatCell label="Mana" value={formatStat(summary.mana)} accent="text-stone-100" />
              <StatCell label="Spirit" value={formatStat(summary.spirit)} accent="text-[#6ee7a0]" />
              <StatCell label="Armour" value={formatStat(summary.armour)} accent="text-stone-200" />
              <StatCell label="Evasion" value={formatStat(summary.evasion)} accent="text-stone-200" />
              {moveSpeedText && (
                <StatCell
                  label="Move Speed"
                  value={moveSpeedText}
                  accent="text-primary"
                  className="col-span-2"
                />
              )}
            </div>

            {!hasAnyStats && (
              <p className="border-t border-outline-variant pt-2 text-[10px] leading-relaxed text-stone-500">
                PoE 2 <code className="text-stone-400">.build</code> files do not include computed
                stats. Import a Path of Building 2 code to populate Resistances, Life, ES, Spirit,
                and DPS.
              </p>
            )}
          </div>
        </div>
      </div>

      {/* Floating In-Game Style Hover Tooltip */}
      {hoverState && hoveredDetails && (
        <FloatingItemTooltip
          item={hoverState.item}
          details={hoveredDetails}
          iconSrc={itemIcons[itemIconLookupKey(hoverState.item)]}
          x={hoverState.x}
          y={hoverState.y}
        />
      )}
    </div>
  );
}

function PaperDollSlot({
  slotKey,
  label,
  icon: Icon,
  item,
  iconSrc,
  selected,
  pinned,
  onHover,
  onLeave,
  onPin,
  className = "",
  compact = false,
}: {
  slotKey: PaperDollSlotKey;
  label: string;
  icon: LucideIcon;
  item?: BuildItemSlot;
  iconSrc?: string;
  selected: boolean;
  pinned: boolean;
  onHover: (k: string, item: BuildItemSlot, e: React.MouseEvent<HTMLElement>) => void;
  onLeave: () => void;
  onPin: (k: string) => void;
  className?: string;
  compact?: boolean;
}) {
  const theme = getRarityTheme(item?.rarity);

  return (
    <button
      type="button"
      disabled={!item}
      onMouseEnter={(e) => item && onHover(slotKey, item, e)}
      onMouseMove={(e) => item && onHover(slotKey, item, e)}
      onMouseLeave={onLeave}
      onClick={() => item && onPin(slotKey)}
      className={`group relative flex flex-col items-center justify-center overflow-hidden border p-1 text-center ${className} ${
        item
          ? `cursor-pointer ${theme.headerBg} ${theme.border} ${theme.topAccent} ${
              selected
                ? "outline outline-1 outline-primary outline-offset-[-1px] brightness-115"
                : "hover:brightness-115"
            }`
          : "cursor-default border-dashed border-outline-variant/60 bg-surface-container-low/40 opacity-50"
      }`}
    >
      {pinned && item && (
        <Pin className="absolute right-1 top-1 z-10 h-2.5 w-2.5 text-primary" />
      )}

      {item && iconSrc ? (
        <>
          <img
            src={iconSrc}
            alt={item.name}
            className="h-full w-full object-contain p-0.5 transition-transform duration-100 group-hover:scale-105"
          />
          {!compact && (
            <span className="pointer-events-none absolute inset-x-0 bottom-0 truncate bg-[#130d07]/85 px-1 py-0.5 text-[8.5px] font-medium text-stone-100">
              {item.name}
            </span>
          )}
        </>
      ) : (
        <>
          <Icon
            className={`${compact ? "h-3.5 w-3.5" : "h-4 w-4"} shrink-0 ${
              item ? theme.titleColor : "text-stone-600"
            }`}
          />
          <span
            className={`mt-1 line-clamp-2 font-medium leading-tight ${
              compact ? "text-[8.5px]" : "text-[9.5px]"
            } ${item ? "text-stone-100" : "text-stone-600"}`}
          >
            {item ? item.name : label}
          </span>
        </>
      )}
    </button>
  );
}

function FloatingItemTooltip({
  item,
  details,
  iconSrc,
  x,
  y,
}: {
  item: BuildItemSlot;
  details: ReturnType<typeof parseBuildItemDetails>;
  iconSrc?: string;
  x: number;
  y: number;
}) {
  const theme = getRarityTheme(item.rarity);
  const hasMeta = details.itemLevel || details.quality || details.sockets || details.corrupted;

  // Keep tooltip cleanly inside the viewport.
  const tooltipWidth = 310;
  const estHeight = 260;
  const vw = typeof window !== "undefined" ? window.innerWidth : 1280;
  const vh = typeof window !== "undefined" ? window.innerHeight : 720;

  let left = x + 18;
  if (left + tooltipWidth > vw - 12) {
    left = Math.max(12, x - tooltipWidth - 18);
  }
  let top = y - 24;
  if (top + estHeight > vh - 12) {
    top = Math.max(12, vh - estHeight - 12);
  }
  if (top < 12) top = 12;

  return (
    <div
      style={{ left, top, width: tooltipWidth }}
      className={`pointer-events-none fixed z-50 border bg-[#100a06]/96 ${theme.border} ${theme.topAccent}`}
    >
      <div className={`border-b border-outline-variant px-3 py-2 text-center ${theme.headerBg}`}>
        <div className="font-mono text-[9px] uppercase tracking-widest text-stone-400">
          {item.slot} · <span className={theme.titleColor}>{theme.label}</span>
        </div>
        <div className={`mt-0.5 font-display text-base font-semibold leading-tight ${theme.titleColor}`}>
          {item.name}
        </div>
        {item.baseType && item.baseType !== item.name && (
          <div className="text-[11px] font-medium text-stone-200/90">{item.baseType}</div>
        )}
      </div>

      {(hasMeta || iconSrc) && (
        <div className="flex items-center justify-center gap-2 border-b border-outline-variant bg-surface-container-low px-3 py-1.5">
          {iconSrc && (
            <img src={iconSrc} alt="" className="h-9 w-9 shrink-0 object-contain" />
          )}
          {hasMeta && (
            <div className="flex flex-wrap items-center justify-center gap-1 font-mono text-[9.5px]">
              {details.itemLevel && (
                <span className="border border-outline-variant bg-surface-container-lowest px-1.5 py-0.5 text-stone-300">
                  iLvl {details.itemLevel}
                </span>
              )}
              {details.quality && (
                <span className="border border-outline-variant bg-surface-container-lowest px-1.5 py-0.5 text-[#9cd9ff]">
                  Q {details.quality}
                </span>
              )}
              {details.sockets && (
                <span className="border border-outline-variant bg-surface-container-lowest px-1.5 py-0.5 text-stone-300">
                  {details.sockets}
                </span>
              )}
              {details.corrupted && (
                <span className="border border-rose-500/50 bg-rose-950/70 px-1.5 py-0.5 font-bold uppercase text-rose-300">
                  Corrupted
                </span>
              )}
            </div>
          )}
        </div>
      )}

      <div className="divide-y divide-outline-variant/80 px-3 py-2 text-center">
        {details.implicits.length > 0 && (
          <div className="space-y-0.5 py-1.5 first:pt-0.5 last:pb-0.5">
            {details.implicits.map((mod, idx) => (
              <p key={`tip-imp-${idx}`} className="text-[11px] leading-snug text-[#9cd9ff]">
                {mod}
              </p>
            ))}
          </div>
        )}
        {details.explicits.length > 0 && (
          <div className="space-y-0.5 py-1.5 first:pt-0.5 last:pb-0.5">
            {details.explicits.map((mod, idx) => (
              <p key={`tip-exp-${idx}`} className="text-[11px] leading-snug text-[#b9d9f5]">
                {mod}
              </p>
            ))}
          </div>
        )}
        {details.crafted.length > 0 && (
          <div className="space-y-0.5 py-1.5 first:pt-0.5 last:pb-0.5">
            {details.crafted.map((mod, idx) => (
              <p key={`tip-crf-${idx}`} className="text-[11px] leading-snug text-[#81cfff]">
                {mod}
              </p>
            ))}
          </div>
        )}
        {details.totalMods === 0 && (
          <p className="py-1 text-[11px] italic text-stone-500">
            No modifier details in this export.
          </p>
        )}
      </div>

      <div className="border-t border-outline-variant bg-surface-container-low px-3 py-1 text-center font-mono text-[8.5px] uppercase tracking-wider text-stone-500">
        Click to pin in Inspector
      </div>
    </div>
  );
}

function ItemInspectorCard({
  item,
  iconSrc,
  details,
  isPinned,
  isInspected,
  onInspect,
  onUnpin,
}: {
  item: BuildItemSlot;
  iconSrc?: string;
  details: ReturnType<typeof parseBuildItemDetails>;
  isPinned: boolean;
  isInspected: boolean;
  onInspect: () => void;
  onUnpin: () => void;
}) {
  const theme = getRarityTheme(item.rarity);
  const hasMeta = details.itemLevel || details.quality || details.sockets || details.corrupted;

  return (
    <div
      className={`exile-brackets border bg-surface-container-lowest ${theme.border} ${theme.topAccent}`}
    >
      <div className={`border-b border-outline-variant px-4 py-3 text-center ${theme.headerBg}`}>
        <div className="flex items-center justify-center gap-2 font-mono text-[9.5px] uppercase tracking-widest text-stone-400">
          <span>{item.slot}</span>
          <span>·</span>
          <span className={theme.titleColor}>{theme.label}</span>
          {isPinned && (
            <span className="inline-flex items-center gap-0.5 border border-primary/50 bg-amber-950/70 px-1 py-0.2 text-[8.5px] text-primary">
              <Pin className="h-2.5 w-2.5" />
              PIN
            </span>
          )}
        </div>
        <h4
          className={`mt-1 font-display text-lg font-semibold leading-tight tracking-wide ${theme.titleColor}`}
        >
          {item.name}
        </h4>
        {item.baseType && item.baseType !== item.name && (
          <div className="mt-0.5 text-xs font-medium text-stone-200/90">{item.baseType}</div>
        )}
      </div>

      {iconSrc && (
        <div className="flex justify-center border-b border-outline-variant bg-[#100b07] py-2">
          <img
            src={iconSrc}
            alt={item.name}
            className="h-20 max-w-[140px] object-contain"
          />
        </div>
      )}

      {hasMeta && (
        <div className="flex flex-wrap items-center justify-center gap-1.5 border-b border-outline-variant bg-surface-container-low px-3 py-1.5 font-mono text-[10px]">
          {details.itemLevel && (
            <span className="border border-outline-variant bg-surface-container-lowest px-1.5 py-0.5 text-stone-300">
              iLvl {details.itemLevel}
            </span>
          )}
          {details.quality && (
            <span className="border border-outline-variant bg-surface-container-lowest px-1.5 py-0.5 text-[#9cd9ff]">
              Quality {details.quality}
            </span>
          )}
          {details.sockets && (
            <span className="border border-outline-variant bg-surface-container-lowest px-1.5 py-0.5 text-stone-300">
              Sockets {details.sockets}
            </span>
          )}
          {details.corrupted && (
            <span className="border border-rose-500/50 bg-rose-950/60 px-1.5 py-0.5 font-bold uppercase text-rose-300">
              Corrupted
            </span>
          )}
        </div>
      )}

      <div className="divide-y divide-outline-variant/80 px-4 py-2.5 text-center">
        {details.implicits.length > 0 && (
          <div className="space-y-1 py-2 first:pt-1 last:pb-1">
            <div className="font-mono text-[8.5px] uppercase tracking-widest text-stone-500">
              Implicit
            </div>
            {details.implicits.map((mod, idx) => (
              <p key={`imp-${idx}`} className="text-xs leading-snug text-[#9cd9ff]">
                {mod}
              </p>
            ))}
          </div>
        )}

        {details.explicits.length > 0 && (
          <div className="space-y-1 py-2 first:pt-1 last:pb-1">
            {details.implicits.length > 0 && (
              <div className="font-mono text-[8.5px] uppercase tracking-widest text-stone-500">
                Explicit
              </div>
            )}
            {details.explicits.map((mod, idx) => (
              <p key={`exp-${idx}`} className="text-xs leading-snug text-[#b9d9f5]">
                {mod}
              </p>
            ))}
          </div>
        )}

        {details.crafted.length > 0 && (
          <div className="space-y-1 py-2 first:pt-1 last:pb-1">
            <div className="font-mono text-[8.5px] uppercase tracking-widest text-stone-500">
              Crafted
            </div>
            {details.crafted.map((mod, idx) => (
              <p key={`crf-${idx}`} className="text-xs leading-snug text-[#81cfff]">
                {mod}
              </p>
            ))}
          </div>
        )}

        {details.totalMods === 0 && (
          <p className="py-2 text-xs italic text-stone-500">
            {item.rarity.toLowerCase() === "unique"
              ? "Unique item — inspect exact rolls in PoB2 or PoE 2 Trade."
              : "No modifier details included in this build export."}
          </p>
        )}
      </div>

      <div className="flex items-center justify-between border-t border-outline-variant bg-surface-container-low px-3 py-1.5">
        <span className="font-mono text-[9.5px] text-stone-500">
          {details.totalMods} mod{details.totalMods === 1 ? "" : "s"}
        </span>
        <div className="flex items-center gap-1.5">
          {isPinned && (
            <button
              type="button"
              onClick={onUnpin}
              className="border border-outline-variant bg-surface-container-lowest px-2 py-0.5 text-[10px] text-stone-400 hover:text-stone-100 cursor-pointer"
            >
              Unpin
            </button>
          )}
          <button
            type="button"
            onClick={onInspect}
            title="Send item into Price Checker & Crafting (zero OS clipboard writes)"
            className={`inline-flex items-center gap-1 border px-2 py-0.5 text-[10px] font-medium cursor-pointer ${
              isInspected
                ? "border-emerald-500/50 bg-emerald-950/60 text-emerald-300"
                : "border-outline-variant bg-surface-container-lowest text-stone-200 hover:border-primary/60 hover:text-primary"
            }`}
          >
            {isInspected ? (
              <>
                <Check className="h-3 w-3" />
                <span>Sent</span>
              </>
            ) : (
              <>
                <Search className="h-3 w-3" />
                <span>Inspect</span>
              </>
            )}
          </button>
        </div>
      </div>
    </div>
  );
}

function ResBar({
  label,
  value,
  barColor,
  textColor,
}: {
  label: string;
  value: number | null | undefined;
  barColor: string;
  textColor: string;
}) {
  const hasValue = value != null && Number.isFinite(value);
  const pct = hasValue ? Math.max(0, Math.min(100, (value / 75) * 100)) : 0;
  const isUncapped = hasValue && label !== "Chaos" && value < 75;

  return (
    <div className="border border-outline-variant bg-surface-container-lowest px-2.5 py-1.5">
      <div className="flex items-center justify-between text-[10px]">
        <span className="uppercase tracking-wider text-stone-400">{label}</span>
        <span
          className={`font-mono font-bold ${
            isUncapped ? "text-rose-300" : hasValue ? textColor : "text-stone-600"
          }`}
        >
          {hasValue ? `${Math.round(value)}%` : "—"}
        </span>
      </div>
      <div className="mt-1 h-1 w-full bg-surface-container-high">
        <div
          className={`h-full transition-all ${isUncapped ? "bg-rose-400/80" : barColor}`}
          style={{ width: `${pct}%` }}
        />
      </div>
    </div>
  );
}

function StatCell({
  label,
  value,
  accent,
  className = "",
}: {
  label: string;
  value: string;
  accent: string;
  className?: string;
}) {
  return (
    <div
      className={`flex items-center justify-between border border-outline-variant bg-surface-container-lowest px-2.5 py-1.5 ${className}`}
    >
      <span className="text-stone-400">{label}</span>
      <span className={`font-mono font-semibold ${accent}`}>{value}</span>
    </div>
  );
}
