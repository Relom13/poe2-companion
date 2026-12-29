import { describe, expect, it } from "vitest";
import type { BuildItemSlot } from "../../../../core/types";
import {
  getRarityTheme,
  mapBuildSlots,
  PAPER_DOLL_SLOT_KEYS,
  parseBuildItemDetails,
} from "../gearSlotUtils";

function makeSlot(overrides: Partial<BuildItemSlot> = {}): BuildItemSlot {
  return {
    slot: "Helmet",
    itemId: "1",
    name: "Crown of Eyes",
    baseType: "Hubris Circlet",
    rarity: "UNIQUE",
    keyMods: ["+50 to maximum Life"],
    rawText: "",
    ...overrides,
  };
}

describe("getRarityTheme", () => {
  it("returns matching theme labels case-insensitively", () => {
    expect(getRarityTheme("UNIQUE").label).toBe("Unique");
    expect(getRarityTheme("rare").label).toBe("Rare");
    expect(getRarityTheme(" Magic ").label).toBe("Magic");
    expect(getRarityTheme(undefined).label).toBe("Normal");
  });
});

describe("parseBuildItemDetails", () => {
  it("parses metadata, implicits, crafted mods, explicits, and corrupted flag", () => {
    const slot = makeSlot({
      rawText: [
        "Rarity: RARE",
        "Doom Visor",
        "Titan Helm",
        "Item Level: 82",
        "Quality: 20",
        "Sockets: S S",
        "Corrupted",
        "Implicits: 1",
        "{implicit}+10% to Fire Resistance",
        "+85 to maximum Life",
        "{crafted}+12% to Cold Resistance",
      ].join("\n"),
    });

    const parsed = parseBuildItemDetails(slot);
    expect(parsed.itemLevel).toBe("82");
    expect(parsed.quality).toBe("20");
    expect(parsed.sockets).toBe("S S");
    expect(parsed.corrupted).toBe(true);
    expect(parsed.implicits).toEqual(["+10% to Fire Resistance"]);
    expect(parsed.explicits).toEqual(["+85 to maximum Life"]);
    expect(parsed.crafted).toEqual(["+12% to Cold Resistance"]);
    expect(parsed.totalMods).toBe(3);
  });

  it("falls back to keyMods when rawText is empty", () => {
    const slot = makeSlot({ rawText: "", keyMods: ["+30 to Spirit", "+20% to Fire Resistance"] });
    const parsed = parseBuildItemDetails(slot);
    expect(parsed.explicits).toEqual(["+30 to Spirit", "+20% to Fire Resistance"]);
    expect(parsed.totalMods).toBe(2);
  });
});

describe("mapBuildSlots", () => {
  it("maps standard slots, secondary flasks/charms, extras, and rarity counts", () => {
    const slots: BuildItemSlot[] = [
      makeSlot({ slot: "Weapon 1", rarity: "UNIQUE" }),
      makeSlot({ slot: "Weapon 2", rarity: "RARE" }),
      makeSlot({ slot: "Helmet", rarity: "RARE" }),
      makeSlot({ slot: "Body Armour", rarity: "UNIQUE" }),
      makeSlot({ slot: "Ring 1", rarity: "RARE" }),
      makeSlot({ slot: "Ring 2", rarity: "MAGIC" }),
      makeSlot({ slot: "Flask 1", rarity: "MAGIC" }),
      makeSlot({ slot: "Flask 2", rarity: "NORMAL" }),
      makeSlot({ slot: "Charm 1", rarity: "MAGIC" }),
      makeSlot({ slot: "Jewel 1", rarity: "RARE" }),
    ];

    const mapped = mapBuildSlots(slots);
    expect(mapped.filledCount).toBe(9);
    expect(mapped.totalCount).toBe(PAPER_DOLL_SLOT_KEYS.length);
    expect(mapped.map.has("weapon1")).toBe(true);
    expect(mapped.map.has("offhand1")).toBe(true);
    expect(mapped.map.has("flask1")).toBe(true);
    expect(mapped.map.has("flask2")).toBe(true);
    expect(mapped.map.has("charm1")).toBe(true);
    expect(mapped.extras).toHaveLength(1);
    expect(mapped.extras[0].slot).toBe("Jewel 1");
    expect(mapped.rarityCounts).toEqual({
      unique: 2,
      rare: 4,
      magic: 3,
      normal: 1,
    });
  });
});
