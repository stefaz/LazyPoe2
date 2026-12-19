import { describe, it, expect } from "vitest";
import { compareEffects, compareTotals } from "./compare-effects";
import { tradeRows } from "./trade";
import { modData, readItem } from "../mod-data";
const item = (lines: string[]) => ({ ...readItem("Item Class: Gloves\nRarity: Rare\nTest\nLinen Gloves\n--------\nItem Level: 66")!, mods: [{ kind: "prefix" as const, tags: [], lines }] });
const compare = (a: string[], b: string[]) => compareEffects(item(a), item(b), modData);
describe("remaining gear effects", () => {
  it("compares leech percentages without implying recovered life", () => {
    expect(compare(["Leech 9.2(9-9.9)% of Physical Attack Damage as Life"], ["Leech 6(5-7)% of Physical Attack Damage as Life"])[0])
      .toMatchObject({ here: "9.2(9-9.9)%", mine: "6(5-7)%", diff: "+3.2%" });
  });
  it("compares both damage endpoints and retains roll ranges", () => {
    expect(compare(["Adds 13(10-15) to 25(18-26) Physical Damage to Attacks"], ["Adds 15(12-17) to 20(18-22) Physical Damage to Attacks"])[0])
      .toMatchObject({ here: "13(10-15) to 25(18-26)", mine: "15(12-17) to 20(18-22)", diff: "-2 to +5" });
  });
  it("compares generic stat amounts with unchanged conditions", () => {
    expect(compare(["18% increased Damage while moving"], ["10% increased Damage while moving"])[0].diff).toBe("+8%");
  });
  it("cancels identical effects before pairing changed duplicate rolls", () => {
    expect(compare(["Cannot be Frozen"], ["Cannot be Frozen"])).toEqual([]);
    expect(compare(["10% increased Damage", "20% increased Damage"], ["20% increased Damage", "15% increased Damage"])).toMatchObject([{ diff: "-5%" }]);
  });
  it("never subtracts different conditions, scopes, units or directions", () => {
    for (const [a, b] of [
      ["10% increased Damage while moving", "10% increased Damage while stationary"],
      ["10% increased Damage for 2 seconds", "20% increased Damage for 3 seconds"],
      ["10% increased Damage", "10% reduced Damage"],
      ["Adds 1 to 5 Physical Damage to Attacks", "Adds 1 to 5 Physical Damage to Spells"],
      ["Leech 5% of Physical Attack Damage as Life", "Leech 5% of Physical Attack Damage as Mana"],
    ]) expect(compare([a], [b]).map(r => r.diff)).toEqual(["+ Added", "− Removed"]);
  });
  it("leaves numbers in descriptive effects uninterpreted", () => {
    expect(compare(["Grants Skill: Level 17 Fireball", "Trigger a Skill every 2 seconds"], ["Grants Skill: Level 18 Fireball", "Trigger a Skill every 3 seconds"]).every(r => /Added|Removed/.test(r.diff))).toBe(true);
  });
  it("preserves nonnumeric presence and duplicate counts", () => {
    expect(compare(["Cannot be Frozen", "Cannot be Frozen"], ["Cannot be Frozen"])).toMatchObject([{ here: "Present", mine: "—", diff: "+ Added" }]);
  });
  it("excludes all original sources of merged aggregate stats", () => {
    expect(compare(["+23 to maximum Life", "+10 to maximum Life", "+27 to Dexterity"], [])).toEqual([]);
  });
  it("handles rune contributions to totals without repeating them", () => {
    const a = item([]); a.runes = ["+10 to maximum Life"];
    expect(compareEffects(a, item([]), modData)).toEqual([]);
  });
});

it("compares the actual clipboard parser output, including advanced annotations", () => {
  const clipboard = (damage: string, leech: string) => readItem(`Item Class: Gloves\nRarity: Rare\nTest\nUtility Wraps\n--------\nItem Level: 66\n--------\n{ Prefix Modifier "Test" (Tier: 1) — Physical, Attack }\nAdds ${damage} Physical Damage to Attacks\n{ Suffix Modifier "Test" (Tier: 1) — Life, Physical, Attack }\nLeech ${leech}% of Physical Attack Damage as Life`)!;
  expect(compareEffects(clipboard("13(10-15) to 25(18-26)", "9.2(9-9.9)"), clipboard("10(8-12) to 20(18-22)", "5(4-6)"), modData).map(r => r.diff)).toEqual(["+3 to +5", "+4.2%"]);
});
it("keeps potentially local effects separate across item classes", () => {
  const a = item(["10% increased Attack Speed"]), b = item(["20% increased Attack Speed"]);
  b.itemClass = "One Hand Swords";
  expect(compareEffects(a, b, modData).map(r => r.diff)).toEqual(["+ Added", "− Removed"]);
});

it("groups additions and removals with neutral numeric changes", async () => {
  const { groupEffects } = await import("./compare-effects");
  const groups = groupEffects(compare(["Cannot be Frozen", "20% reduced Damage"], ["Cannot be Stunned", "10% reduced Damage"]));
  expect(groups.map(g => g.title)).toEqual(["Gains", "Losses", "Changes"]);
  expect(groups[2].rows[0]).toMatchObject({ kind: "changed", diff: "+10%", line: "20% reduced Damage" });
});
it("keeps multiline modifier descriptions together, with numbers and conditions", () => {
  const lines = ["Ambushing Hits with this Weapon inflict Corrupted Blood on", "Hit equal to 27(21-37)% of Damage dealt"];
  expect(compare(lines, [])).toMatchObject([{ kind: "added", line: lines.join("\n") }]);
  expect(compare(lines, lines)).toEqual([]);
  expect(compare([], lines)).toMatchObject([{ kind: "removed", line: lines.join("\n") }]);
});

describe("runes, granted skills and allocated passives", () => {
  const gear = (lines: string[], extra: object) => ({ ...item(lines), ...extra });
  const changes = (a: object, b: object = {}, lines: string[] = []) =>
    compareEffects(gear(lines, a) as never, gear([], b) as never, modData).map(r => `${r.kind} ${r.line}`);
  it("doesn't repeat a rune counted in a total, whatever modifiers come before it", () => {
    expect(changes({ runes: ["+10 to maximum Life"] }, {}, ["18% increased Damage"])).toEqual(["added 18% increased Damage"]);
  });
  it("keeps a rune that counts in no total next to one that does", () => {
    expect(changes({ runes: ["+10% to Fire Resistance", "12% increased Attack Speed"] }, {}, ["+20 to maximum Life"])).toEqual(["added 12% increased Attack Speed"]);
  });
  it("keeps granted skills next to modifiers and runes", () => {
    expect(changes({ grantedSkills: ["Grants Skill: Level 17 Fireball"], runes: ["+10 to maximum Life"] }, {}, ["+20 to maximum Life"])).toEqual(["added Grants Skill: Level 17 Fireball"]);
  });
  it("compares allocated passives, the item's own and anointed ones, once each", () => {
    const amulet = (lines: string) => readItem(`Item Class: Amulets\nRarity: Rare\nTest Charm\nGold Amulet\n--------\nItem Level: 75\n--------\n${lines}`)!;
    const diff = (a: string, b: string) => compareEffects(amulet(a), amulet(b), modData).map(r => `${r.kind} ${r.line}`);
    expect(diff("Allocates Succour", "Allocates Other")).toEqual(["added Allocates Succour", "removed Allocates Other"]);
    expect(diff("Allocates Succour (enchant)", "Allocates Other (enchant)")).toEqual(["added Allocates Succour", "removed Allocates Other"]);
    expect(diff("Allocates Succour (enchant)", "Allocates Succour (enchant)")).toEqual([]);
  });
});

describe("resistances: the elemental total, then each one", () => {
  const gear = (lines: string[], extra: object = {}) => ({ ...item(lines), ...extra }) as ReturnType<typeof item>;
  type Gear = Parameters<typeof compareTotals>[0];
  const table = (a: Gear, b: Gear) =>
    compareTotals(a, b, modData).map(r => `${r.part ? "  " : ""}${r.label}: ${r.here} / ${r.mine} / ${r.diff}`);
  const effects = (a: Gear, b: Gear) => compareEffects(a, b, modData);

  it("adds up every source, and the elements give the total", () => {
    const mods = gear(["+20(16-20)% to Fire Resistance", "+10% to all Elemental Resistances", "+8% to Cold and Lightning Resistances"],
      { runes: ["+12% to Fire Resistance"], enchants: ["+5% to Cold Resistance"] });
    const a = { ...mods, mods: [...mods.mods, { kind: "implicit" as const, tags: [], lines: ["+7% to Lightning Resistance (implicit)"] }] };
    const b = gear(["+30% to Cold Resistance"]);
    expect(table(a, b)).toEqual([
      "total Elemental Resistance: 90 / 30 / 60",
      "  Fire Resistance: 42 / 0 / 42",
      "  Cold Resistance: 23 / 30 / -7",
      "  Lightning Resistance: 25 / 0 / 25",
    ]);
    for (const [x, y] of [[a, b], [b, a]]) {
      const rows = compareTotals(x, y, modData);
      for (const side of ["here", "mine", "diff"] as const)
        expect(rows.filter(r => r.part).reduce((n, r) => n + r[side], 0)).toBe(rows.find(r => r.id === "elemental")![side]);
      expect(effects(x, y)).toEqual([]);
    }
  });
  it("matches the price check's total", () => {
    const a = gear(["+20% to Fire Resistance", "+10% to all Elemental Resistances"], { runes: ["+12% to Cold Resistance"] });
    const total = tradeRows(a, modData).rows.find(r => r.target.id === "pseudo.pseudo_total_elemental_resistance")!;
    expect(compareTotals(a, gear([]), modData).find(r => r.id === "elemental")!.here).toBe(total.value);
  });
  it("compares one element against another under the same total", () => {
    expect(table(gear(["+24% to Fire Resistance"]), gear(["+20% to Cold Resistance", "+22% to Lightning Resistance"]))).toEqual([
      "total Elemental Resistance: 24 / 42 / -18", "  Fire Resistance: 24 / 0 / 24", "  Cold Resistance: 0 / 20 / -20", "  Lightning Resistance: 0 / 22 / -22",
    ]);
  });
  it("keeps chaos out of the elemental total", () => {
    const a = gear(["+15% to Fire and Chaos Resistances"]), b = gear(["+9% to Chaos Resistance"]);
    expect(table(a, b)).toEqual(["total Elemental Resistance: 15 / 0 / 15", "  Fire Resistance: 15 / 0 / 15", "Chaos Resistance: 15 / 9 / 6"]);
    expect(table(gear([]), b)).toEqual(["Chaos Resistance: 0 / 9 / -9"]);
    expect(effects(a, b)).toEqual([]);
  });
  it("shows no resistance neither item has, and leaves maximum and minion ones to the effects", () => {
    const a = gear(["+1% to Maximum Fire Resistance", "Minions have +10% to all Elemental Resistances"]);
    expect(table(a, gear([]))).toEqual([]);
    expect(effects(a, gear([])).map(r => r.kind)).toEqual(["added", "added"]);
  });
  it("reads the lines of a French item", () => {
    expect(table(gear(["+10% à toutes les résistances élémentaires"]), gear([]))[0]).toBe("total Elemental Resistance: 30 / 0 / 30");
  });
});

describe("elemental DPS: the total, then each element", () => {
  /** A crossbow with these damage lines (1.5 attacks per second) and modifiers. */
  const bow = (damage: string[], mods: string[] = [], runes: string[] = []) =>
    readItem(`Item Class: Crossbows\nRarity: Rare\nTest Core\nDesolate Crossbow\n--------\n${["Physical Damage: 28-113", ...damage, "Attacks per Second: 1.50"].join("\n")}\n--------\nItem Level: 77\n`
      + (runes.length ? `--------\n${runes.map(r => `${r} (rune)`).join("\n")}\n` : "")
      + `--------\n${["+10 to Strength", ...mods].map(m => `{ Prefix Modifier "Test" (Tier: 5) }\n${m}`).join("\n")}`)!;
  const frenchBow = (damage: string, mods: string[]) => ({
    ...bow([]),
    weapon: readItem(`Classe d'objet : Arbalètes\nRareté : Rare\nNoyau\nArbalète désolée\n--------\nDégâts physiques : 28-113\n${damage}\nAttaques par seconde : 1,50\n--------\nNiveau de l'objet : 77`)!.weapon,
    mods: mods.map(line => ({ kind: "prefix" as const, tags: [], lines: [line] })),
  });
  type Gear = Parameters<typeof compareTotals>[0];
  const table = (a: Gear, b: Gear) =>
    compareTotals(a, b, modData).filter(r => /^edps/.test(r.id)).map(r => `${r.part ? "  " : ""}${r.label}: ${r.here} / ${r.mine} / ${r.diff}`);
  const plain = bow([]);
  const fire = bow(["Fire Damage: 10-20 (augmented)"], ["Adds 10(8-12) to 20(18-22) Fire Damage"]);

  it("names a single element", () => {
    expect(table(fire, plain)).toEqual(["Elemental DPS: 22.5 / 0 / 22.5", "  Fire DPS: 22.5 / 0 / 22.5"]);
  });
  it("tells several elements apart by the lines that add them, runes included", () => {
    const a = bow(["Elemental Damage: 15-25 (augmented), 2-38 (augmented)"], ["Adds 2(1-3) to 38(28-40) Lightning Damage", "Adds 10 to 18 Fire Damage"], ["Adds 5 to 7 Fire Damage"]);
    expect(table(a, plain)).toEqual(["Elemental DPS: 60 / 0 / 60", "  Fire DPS: 30 / 0 / 30", "  Lightning DPS: 30 / 0 / 30"]);
  });
  it("shows the elements of both weapons, 0 on the side without it", () => {
    const b = bow(["Elemental Damage: 4-8 (augmented), 1-9 (augmented)"], ["Adds 4 to 8 Cold Damage", "Adds 1 to 9 Lightning Damage"]);
    expect(table(fire, b)).toEqual(["Elemental DPS: 22.5 / 16.5 / 6", "  Fire DPS: 22.5 / 0 / 22.5", "  Cold DPS: 0 / 9 / -9", "  Lightning DPS: 0 / 7.5 / -7.5"]);
    for (const side of ["here", "mine", "diff"] as const) {
      const rows = compareTotals(fire, b, modData).filter(r => /^edps/.test(r.id));
      expect(rows.slice(1).reduce((n, r) => n + r[side], 0)).toBeCloseTo(rows[0][side], 0);
    }
  });
  it("reads a French copy, one element or several", () => {
    expect(table(frenchBow("Dégâts de froid : 10-20 (augmented)", []), plain)).toEqual(["Elemental DPS: 22.5 / 0 / 22.5", "  Cold DPS: 22.5 / 0 / 22.5"]);
    expect(table(frenchBow("Dégâts élémentaires : 10-20 (augmented), 2-38 (augmented)", ["Ajoute 10(8-12) à 20(18-22) Dégâts de Feu", "Ajoute 2(1-3) à 38(28-40) Dégâts de Foudre"]), plain))
      .toEqual(["Elemental DPS: 52.5 / 0 / 52.5", "  Fire DPS: 22.5 / 0 / 22.5", "  Lightning DPS: 30 / 0 / 30"]);
  });
  it("keeps the total alone when the text doesn't tell the elements apart", () => {
    const total = ["Elemental DPS: 52.5 / 22.5 / 30"];
    expect(table(bow(["Elemental Damage: 10-20, 2-38"]), fire)).toEqual(total); // no line adds them
    expect(table(bow(["Elemental Damage: 10-20, 2-38"], ["Adds 10 to 20 Fire Damage", "Adds 10 to 20 Cold Damage", "Adds 2 to 38 Lightning Damage"]), fire)).toEqual(total);
  });
  it("shows nothing for weapons without elemental damage", () => {
    expect(table(plain, plain)).toEqual([]);
  });
  it("counts chaos in the total DPS only, its line staying in the effects", () => {
    const a = bow(["Chaos Damage: 10-20 (augmented)"], ["Adds 10 to 20 Chaos Damage"]);
    const total = (x: Gear) => compareTotals(x, plain, modData).find(r => r.id === "dps")!.diff;
    expect([table(a, plain), total(a)]).toEqual([[], 22.5]);
    expect(compareEffects(a, plain, modData).map(r => r.line)).toEqual(["Adds 10 to 20 Chaos Damage"]);
  });
});
