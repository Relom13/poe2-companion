export interface SampleItem {
  label: string;
  mode: "Ctrl+Alt+C" | "Ctrl+C";
  rawText: string;
}

export const SAMPLE_ITEMS: SampleItem[] = [
  {
    label: "Rare Quarterstaff",
    mode: "Ctrl+Alt+C",
    rawText: `Item Class: Quarterstaves
Rarity: Rare
Storm Song
Gothic Quarterstaff
--------
Quality: +20% (augmented)
Physical Damage: 85-142 (augmented)
Elemental Damage: 24-48 (lightning), 12-30 (cold)
Critical Hit Chance: 12.50%
Attacks per Second: 1.50
--------
Requirements:
Level: 65
Dex: 72
Int: 72
--------
Sockets: S S
--------
Item Level: 79
--------
{ Prefix Modifier "Tempered" (Tier: 2) — Damage, Physical }
Adds 22(18-24) to 38(32-44) Physical Damage
{ Prefix Modifier "Shocking" (Tier: 1) — Damage, Elemental, Lightning }
Adds 24(20-26) to 48(42-55) Lightning Damage
{ Suffix Modifier "of Mastery" (Tier: 1) — Attack, Speed }
24(20-25)% increased Attack Speed
{ Suffix Modifier "of the Tempest" (Tier: 3) — Elemental, Lightning, Resistance }
+29(25-32)% to Lightning Resistance`,
  },
  {
    label: "Rare Body Armour",
    mode: "Ctrl+Alt+C",
    rawText: `Item Class: Body Armours
Rarity: Rare
Brimstone Shell
Advanced Expert Robe
--------
Quality: +20% (augmented)
Energy Shield: 548 (augmented)
Spirit: 54
--------
Requirements:
Level: 72
Int: 142
--------
Sockets: S S
--------
Item Level: 82
--------
{ Prefix Modifier "Unassailable" (Tier: 1) — Defences, Energy Shield }
+112(95-120) to maximum Energy Shield
{ Prefix Modifier "Invincible" (Tier: 2) — Defences, Energy Shield }
94(80-100)% increased Energy Shield
{ Suffix Modifier "of the Volcano" (Tier: 2) — Elemental, Fire, Resistance }
+38(35-40)% to Fire Resistance
{ Suffix Modifier "of the Glacier" (Tier: 1) — Elemental, Cold, Resistance }
+43(41-45)% to Cold Resistance
{ Suffix Modifier "of the Genius" (Tier: 2) — Attribute }
+28(25-30) to Intelligence`,
  },
  {
    label: "Simple Gloves",
    mode: "Ctrl+C",
    rawText: `Item Class: Gloves
Rarity: Rare
Dragon Vise
Moulded Mitts
--------
Quality: +6% (augmented)
Armour: 148 (augmented)
--------
Requirements:
Level: 33
Str: 53
--------
Item Level: 44
--------
+32 to maximum Life
+29% to Lightning Resistance
+14% to Cold Resistance`,
  },
  {
    label: "Unique Ring",
    mode: "Ctrl+C",
    rawText: `Item Class: Rings
Rarity: Unique
Thief's Torment
Emerald Ring
--------
Requirements:
Level: 30
--------
Item Level: 68
--------
+24% to Accuracy Rating (implicit)
--------
+18% to all Elemental Resistances
+35% increased Rarity of Items found
--------
The greedy hand always finds the sharpest blade.`,
  },
  {
    label: "White Stellar Amulet",
    mode: "Ctrl+C",
    rawText: `Item Class: Amulets
Rarity: Normal
Stellar Amulet
--------
Requirements:
Level: 25
--------
Item Level: 66
--------
+7 to all Attributes (implicit)`,
  },
  {
    label: "iLvl 82 2S White Helmet",
    mode: "Ctrl+C",
    rawText: `Item Class: Helmets
Rarity: Normal
Expert Feathered Tiara
--------
Quality: +24% (augmented)
Energy Shield: 192 (augmented)
--------
Sockets: S S
--------
Item Level: 82`,
  },
  {
    label: "Vaal Widowhail (Over-Roll)",
    mode: "Ctrl+Alt+C",
    rawText: `Item Class: Bows
Rarity: Unique
Widowhail
Crude Bow
--------
Sockets: S S S
--------
Item Level: 74
--------
Bow Attacks fire an additional Arrow (enchant)
--------
{ Unique Modifier }
286(150-250)% increased bonuses gained from Equipped Quiver
--------
Corrupted`,
  },
  {
    label: "Unfinished 0%Q T1 ES Chest",
    mode: "Ctrl+Alt+C",
    rawText: `Item Class: Body Armours
Rarity: Rare
Astral Shroud
Expert Robe
--------
Energy Shield: 340 (augmented)
--------
Item Level: 82
--------
{ Prefix Modifier "Unassailable" (Tier: 1) — Defences, Energy Shield }
+112(95-120) to maximum Energy Shield
{ Prefix Modifier "Invincible" (Tier: 2) — Defences, Energy Shield }
100(85-105)% increased Energy Shield
{ Suffix Modifier "of the Glacier" (Tier: 2) — Elemental, Cold, Resistance }
+38(35-40)% to Cold Resistance`,
  },
  {
    label: "Fractured T1 Boots (Omen Split)",
    mode: "Ctrl+Alt+C",
    rawText: `Item Class: Boots
Rarity: Rare
Tempest Tread
Expert Greaves
--------
Armour: 240 (augmented)
--------
Item Level: 82
--------
{ Prefix Modifier "Bumpy" (Tier: 7) }
+14(10-18) to Armour
{ Prefix Modifier "Tiny" (Tier: 8) }
+12(10-18) to maximum Life
{ Suffix Modifier "of the Cheetah" (Tier: 1) }
35% increased Movement Speed (fractured)
{ Suffix Modifier "of the Glacier" (Tier: 1) }
+43(41-45)% to Cold Resistance
{ Suffix Modifier "of the Volcano" (Tier: 2) }
+38(35-40)% to Fire Resistance`,
  },
  {
    label: "Against the Darkness (Variant Unique)",
    mode: "Ctrl+C",
    rawText: `Item Class: Jewels
Rarity: Unique
Against the Darkness
Time-Lost Diamond
--------
Limited to: 1
Radius: Large
--------
Item Level: 82
--------
Small Passives in Radius also grant 4% increased Maximum Energy Shield
Notable Passives in Radius also grant +12 to Spirit
--------
Corrupted`,
  },
  {
    label: "Breach Precursor Tablet (Endgame)",
    mode: "Ctrl+C",
    rawText: `Item Class: Tablets
Rarity: Magic
Bountiful Breach Precursor Tablet of the Swarm
--------
Item Level: 80
--------
18% increased Quantity of Items found in your Maps
Areas contain an additional Breach`,
  },
];
