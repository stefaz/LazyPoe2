import { describe, expect, it } from "vitest";
import { affixSlots, parseItem } from "./parser";
import rareBoots from "./fixtures/rare-boots.txt?raw";
import rareGloves from "./fixtures/rare-gloves.txt?raw";

const fixtures: Record<string, string> = { "rare-gloves.txt": rareGloves, "rare-boots.txt": rareBoots };
const fixture = (name: string) => fixtures[name];
it("parses copied socket counts without inventing installed augment identities", () => {
  expect(parseItem(rareGloves)!.augmentSockets).toBe(1);
  expect(parseItem(rareGloves.replace("Sockets: S ", "Sockets: S S "))!.augmentSockets).toBe(2);
  expect(parseItem(rareGloves.replace("Sockets: S ", "Sockets: "))!.augmentSockets).toBe(0);
  expect(parseItem(rareGloves.replace("Sockets: S ", ""))!.augmentSockets).toBeUndefined();
});
it("keeps catalyst quality type and amount from a public clipboard format", () => {
  // Format: public item copy https://www.reddit.com/r/PathOfExile2/comments/1x3ql94/
  const item=parseItem(rareGloves.replace("Quality: +20% (augmented)","Quality (Attack Modifiers): +61% (augmented)"))!;
  expect(item.quality).toBe(61);
  expect(item.qualityType).toBe("Attack Modifiers");
});

describe("parseItem", () => {
  it("parses a rare item from the advanced copy", () => {
    const item = parseItem(fixture("rare-gloves.txt"))!;
    expect(item).toMatchObject({
      itemClass: "Gloves",
      rarity: "Rare",
      name: "Vortex Grip",
      baseType: "Utility Wraps",
      itemLevel: 71,
      quality: 20,
      isAdvancedCopy: true,
      runes: ["+18% to Lightning Resistance"],
    });
    expect(item.mods).toHaveLength(6);
    expect(item.mods[0]).toEqual({
      kind: "prefix",
      qualifier: undefined,
      name: "Minstrel's",
      tier: 2,
      tags: ["Life", "Evasion", "Energy Shield"],
      lines: ["37(33-38)% increased Evasion and Energy Shield", "+36(33-41) to maximum Life"],
    });
    // Suffix without tags.
    expect(item.mods[4]).toMatchObject({ kind: "suffix", name: "of Raiding", tier: 2, tags: [] });
  });

  it("counts used and free affix slots", () => {
    const gloves = parseItem(fixture("rare-gloves.txt"))!;
    const boots = parseItem(fixture("rare-boots.txt"))!;
    expect(affixSlots(gloves)).toEqual({ prefixes: { used: 3, max: 3 }, suffixes: { used: 3, max: 3 } });
    expect(affixSlots(boots)).toEqual({ prefixes: { used: 3, max: 3 }, suffixes: { used: 3, max: 3 } });
  });

  it("handles a rare item with free slots and CRLF line endings", () => {
    const text = [
      "Item Class: Boots",
      "Rarity: Rare",
      "Test Name",
      "Charmed Shoes",
      "--------",
      "Item Level: 80",
      "--------",
      '{ Prefix Modifier "Rotund" (Tier: 3) — Life }',
      "+108(100-119) to maximum Life",
    ].join("\r\n");
    const item = parseItem(text)!;
    expect(item.baseType).toBe("Charmed Shoes");
    expect(affixSlots(item)).toEqual({ prefixes: { used: 1, max: 3 }, suffixes: { used: 0, max: 3 } });
  });

  it("returns null for text that is not an item", () => {
    expect(parseItem("hello world")).toBeNull();
  });
});
