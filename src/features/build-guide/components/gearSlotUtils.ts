import type { BuildItemSlot } from "../../../core/types";

export interface RarityTheme {
  label: string;
  border: string;
  topAccent: string;
  titleColor: string;
  headerBg: string;
  badgeClass: string;
  dotClass: string;
}

export function getRarityTheme(rarity?: string): RarityTheme {
  switch ((rarity ?? "").trim().toLowerCase()) {
    case "unique":
      return {
        label: "Unique",
        border: "border-[#b85a26]/80",
        topAccent: "border-t-2 border-t-[#f07d3a]",
        titleColor: "text-[#f6a56e]",
        headerBg: "bg-[#2c170b]",
        badgeClass: "border-[#b85a26]/70 bg-[#2c170b] text-[#f6a56e]",
        dotClass: "bg-[#f07d3a]",
      };
    case "rare":
      return {
        label: "Rare",
        border: "border-[#9a7c38]/80",
        topAccent: "border-t-2 border-t-[#e5c064]",
        titleColor: "text-[#f2d68b]",
        headerBg: "bg-[#272010]",
        badgeClass: "border-[#9a7c38]/70 bg-[#272010] text-[#f2d68b]",
        dotClass: "bg-[#e5c064]",
      };
    case "magic":
      return {
        label: "Magic",
        border: "border-[#3c6f91]/80",
        topAccent: "border-t-2 border-t-[#81cfff]",
        titleColor: "text-[#9cd9ff]",
        headerBg: "bg-[#0d2230]",
        badgeClass: "border-[#3c6f91]/70 bg-[#0d2230] text-[#9cd9ff]",
        dotClass: "bg-[#81cfff]",
      };
    default:
      return {
        label: rarity?.trim() || "Normal",
        border: "border-outline-variant",
        topAccent: "border-t-2 border-t-outline",
        titleColor: "text-stone-100",
        headerBg: "bg-surface-container",
        badgeClass: "border-outline-variant bg-surface-container text-stone-300",
        dotClass: "bg-stone-400",
      };
  }
}

export interface ParsedBuildItemDetails {
  itemLevel: string | null;
  quality: string | null;
  sockets: string | null;
  corrupted: boolean;
  implicits: string[];
  explicits: string[];
  crafted: string[];
  flavour: string[];
  totalMods: number;
}

const SKIP_HEADER_PREFIXES = [
  "rarity:",
  "unique id:",
  "armour:",
  "evasion:",
  "energy shield:",
  "ward:",
  "item class:",
  "selected variant:",
  "variant:",
  "prefix:",
  "suffix:",
  "catalyst:",
  "catalystquality:",
  "levelreq:",
  "crafted:",
];

function stripPobTags(line: string): string {
  return line
    .replace(/\{[^}]*\}/g, "")
    .replace(/\s+/g, " ")
    .trim();
}

export function parseBuildItemDetails(item: BuildItemSlot): ParsedBuildItemDetails {
  const result: ParsedBuildItemDetails = {
    itemLevel: null,
    quality: null,
    sockets: null,
    corrupted: false,
    implicits: [],
    explicits: [],
    crafted: [],
    flavour: [],
    totalMods: 0,
  };

  const raw = (item.rawText ?? "").trim();
  if (!raw) {
    result.explicits = [...item.keyMods];
    result.totalMods = result.explicits.length;
    return result;
  }

  const lines = raw
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter((l) => l.length > 0);

  let implicitCount = 0;
  let readingImplicits = 0;
  let headerPassed = false;

  for (const rawLine of lines) {
    const lower = rawLine.toLowerCase();

    if (lower.startsWith("item level:")) {
      result.itemLevel = rawLine.slice("item level:".length).trim() || null;
      headerPassed = true;
      continue;
    }
    if (lower.startsWith("quality:")) {
      result.quality = rawLine.slice("quality:".length).trim() || null;
      continue;
    }
    if (lower.startsWith("sockets:")) {
      result.sockets = rawLine.slice("sockets:".length).trim() || null;
      continue;
    }
    if (lower === "corrupted") {
      result.corrupted = true;
      continue;
    }
    if (lower.startsWith("implicits:")) {
      const n = parseInt(rawLine.slice("implicits:".length).trim(), 10);
      implicitCount = Number.isFinite(n) && n > 0 ? n : 0;
      readingImplicits = implicitCount;
      headerPassed = true;
      continue;
    }
    if (SKIP_HEADER_PREFIXES.some((p) => lower.startsWith(p))) {
      continue;
    }
    if (rawLine === "--------") {
      headerPassed = true;
      continue;
    }

    // Skip name / base type lines before we see metadata or implicits
    if (!headerPassed) {
      if (rawLine === item.name || rawLine === item.baseType) {
        continue;
      }
      // If we haven't seen metadata yet and it looks like a modifier, start reading mods
      if (/[+\-%0-9]/.test(rawLine)) {
        headerPassed = true;
      } else {
        continue;
      }
    }

    const isCrafted = lower.startsWith("{crafted}");
    const isImplicitTag = lower.startsWith("{implicit}");
    const clean = stripPobTags(rawLine);
    if (!clean) continue;

    if (readingImplicits > 0 || isImplicitTag) {
      result.implicits.push(clean);
      if (readingImplicits > 0) readingImplicits -= 1;
    } else if (isCrafted) {
      result.crafted.push(clean);
    } else {
      result.explicits.push(clean);
    }
  }

  // Fallback to keyMods if rawText yielded nothing
  if (
    result.implicits.length === 0 &&
    result.explicits.length === 0 &&
    result.crafted.length === 0 &&
    item.keyMods.length > 0
  ) {
    result.explicits = [...item.keyMods];
  }

  result.totalMods =
    result.implicits.length + result.explicits.length + result.crafted.length;
  return result;
}

export const PAPER_DOLL_SLOT_KEYS = [
  "weapon1",
  "offhand1",
  "helm",
  "amulet",
  "body",
  "ring1",
  "ring2",
  "gloves",
  "belt",
  "boots",
  "flask1",
  "charm1",
  "charm2",
  "charm3",
  "flask2",
] as const;

export type PaperDollSlotKey = (typeof PAPER_DOLL_SLOT_KEYS)[number];

export interface MappedGearSlots {
  map: Map<PaperDollSlotKey, BuildItemSlot>;
  extras: BuildItemSlot[];
  filledCount: number;
  totalCount: number;
  rarityCounts: {
    unique: number;
    rare: number;
    magic: number;
    normal: number;
  };
}

export function mapBuildSlots(slots: BuildItemSlot[]): MappedGearSlots {
  const map = new Map<PaperDollSlotKey, BuildItemSlot>();
  const extras: BuildItemSlot[] = [];

  for (const s of slots) {
    const k = s.slot.toLowerCase().trim();
    if (k === "weapon 1" && !map.has("weapon1")) map.set("weapon1", s);
    else if (
      (k === "offhand 1" || k === "weapon 2" || k === "shield") &&
      !map.has("offhand1")
    )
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

  const rarityCounts = { unique: 0, rare: 0, magic: 0, normal: 0 };
  for (const s of slots) {
    const r = (s.rarity ?? "").trim().toLowerCase();
    if (r === "unique") rarityCounts.unique += 1;
    else if (r === "rare") rarityCounts.rare += 1;
    else if (r === "magic") rarityCounts.magic += 1;
    else rarityCounts.normal += 1;
  }

  return {
    map,
    extras,
    filledCount: map.size,
    totalCount: PAPER_DOLL_SLOT_KEYS.length,
    rarityCounts,
  };
}
