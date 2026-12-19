import { expect, it } from "vitest";
import { parseItem } from "./parser";
import { DEFAULT_TRADE_OPTIONS, presetPicks, tradeQuery, tradeRows } from "./trade";
import type { ModData } from "./possible-mods";
import data from "../data/mod-data.json";
import fixture from "./fixtures/distorted-amulet.txt?raw";

it("preserves unheaded allocations before advanced modifiers", () => {
  const item = parseItem(fixture)!;
  expect(item.allocations).toEqual(["Allocates Valako’s Tempest", "Allocates Succour"]);
  expect(item.mods[0].lines).toEqual(["-1 Suffix Modifier allowed"]);
  expect(parseItem(fixture.replace("--------\n{ Implicit", "{ Implicit"))!.allocations).toHaveLength(2);
});
it("serializes catalogue allocation options separately from stat IDs", () => {
  const item = parseItem(fixture)!;
  const found = tradeRows(item, data as unknown as ModData);
  const picks = presetPicks(found, "exact", DEFAULT_TRADE_OPTIONS);
  const result = tradeQuery(found, picks, DEFAULT_TRADE_OPTIONS, item) as any;
  const filters = result.query.stats.flatMap((s: any) => s.filters);
  expect(filters).toContainEqual({ id: "explicit.stat_2954116742", value: { option: 19249 }, disabled: false });
  expect(filters).toContainEqual({ id: "explicit.stat_2954116742", value: { option: 30392 }, disabled: false });
  expect(JSON.stringify(result)).not.toContain("|");
});
it("reports allocations missing from the catalogue without fabricating a filter", () => {
  const item = parseItem(fixture.replace("Succour", "Unknown notable"))!;
  const found = tradeRows(item, data as unknown as ModData);
  expect(found.unknown).toContain("Allocates Unknown notable");
});

it("keeps the official explicit allocation filter when a copied implicit header surrounds it", () => {
  const item = parseItem(fixture.replace("Allocates Succour", "{ Implicit Modifier }\nAllocates Succour"))!;
  const found = tradeRows(item, data as unknown as ModData);
  expect(found.rows.filter(row => row.label === "Allocates Succour")).toHaveLength(1);
  expect(found.rows.find(row => row.label === "Allocates Succour")?.target.id).toBe("explicit.stat_2954116742|30392");
});

it("reads an anointed passive as an enchantment, even just before a modifier header", () => {
  for (const gap of ["--------\n", ""]) {
    const item = parseItem(`Item Class: Amulets\nRarity: Rare\nTest Charm\nGold Amulet\n--------\nItem Level: 75\n--------\nAllocates Succour (enchant)\n${gap}{ Prefix Modifier "Virile" (Tier: 1) — Life }\n+100(90-110) to maximum Life`)!;
    expect(item.enchants).toEqual(["Allocates Succour"]);
    expect(item.allocations).toBeUndefined();
    expect(item.mods[0].lines).toEqual(["+100(90-110) to maximum Life"]);
    expect(tradeRows(item, data as unknown as ModData).unknown).toEqual([]);
  }
});
