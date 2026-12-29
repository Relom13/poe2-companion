import type { ItemValuationPlan } from "./valuation";

export type ItemRarity =
  | "normal"
  | "magic"
  | "rare"
  | "unique"
  | "currency"
  | "gem"
  | "quest"
  | "unknown";

export type ModifierKind =
  | "prefix"
  | "suffix"
  | "implicit"
  | "enchant"
  | "rune"
  | "explicit"
  | "crafted"
  | "fractured"
  | "desecrated";

export interface DamageRange {
  min: number;
  max: number;
}

export interface WeaponStats {
  physicalDamage: DamageRange | null;
  fireDamage: DamageRange | null;
  coldDamage: DamageRange | null;
  lightningDamage: DamageRange | null;
  extraElementalDamage?: DamageRange | null;
  chaosDamage: DamageRange | null;
  criticalHitChance: number | null;
  attacksPerSecond: number | null;
  physicalDps: number | null;
  elementalDps: number | null;
  chaosDps: number | null;
  totalDps: number | null;
}

export interface DefenceStats {
  armour: number | null;
  evasion: number | null;
  energyShield: number | null;
  ward: number | null;
  blockChance: number | null;
  spirit: number | null;
  charmSlots?: number | null;
}

export interface ItemRequirements {
  level: number | null;
  str: number | null;
  dex: number | null;
  int: number | null;
}

export interface ItemFlags {
  corrupted: boolean;
  unidentified: boolean;
  mirrored: boolean;
  fractured: boolean;
  sanitised: boolean;
  sanctified?: boolean;
  split?: boolean;
}

export interface ParsedModifier {
  id: string;
  kind: ModifierKind;
  text: string;
  normalizedText: string;
  values: number[];
  primaryValue: number | null;
  rollMin: number | null;
  rollMax: number | null;
  rollPercentile: number | null;
  isOverRolled: boolean;
  isUnscalable: boolean;
  tier: number | null;
  modName: string | null;
  tags: string[];
  isFractured: boolean;
  tradeStatId: string | null;
  tradeStatText: string | null;
}

export interface ParsedItem {
  id: string;
  parsedAt: string;
  rawText: string;
  itemClass: string;
  rarity: ItemRarity;
  name: string;
  baseType: string;
  itemLevel: number | null;
  quality: number | null;
  waystoneTier: number | null;
  stackSize: string | null;
  socketsCount: number;
  weapon: WeaponStats;
  defences: DefenceStats;
  requirements: ItemRequirements;
  flags: ItemFlags;
  modifiers: ParsedModifier[];
  prefixCount: number | null;
  suffixCount: number | null;
  maxPrefixes: number | null;
  maxSuffixes: number | null;
  openPrefixes: number | null;
  openSuffixes: number | null;
  hasAdvancedModInfo: boolean;
  valuation: ItemValuationPlan | null;
}
