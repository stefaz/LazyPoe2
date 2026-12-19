// Weapon DPS from the properties the game puts in the copied text (they already include
// quality and the weapon's own mods).

import type { ParsedItem } from "./parser";

export type Range = [number, number];

export const ELEMENTS = ["fire", "cold", "lightning"] as const;
export type Element = (typeof ELEMENTS)[number];

export interface WeaponStats {
  physical?: Range;
  /** Fire, cold and lightning hits, in the order the game lists them. */
  elemental: Range[];
  /** The element of each of these hits, when its line names it ("Elemental Damage: 9-9, 2-38" doesn't). */
  elements: (Element | undefined)[];
  chaos?: Range;
  attacksPerSecond: number;
}

const NUMBER = String.raw`\d+(?:[.,]\d+)?`;
const RANGE = new RegExp(String.raw`(\d+)-(\d+)`, "g");
const LINES = {
  physical: /^(?:Physical Damage|D[ée]g[âa]ts physiques) ?: (.+)$/i,
  elemental:
    /^(?:Elemental Damage|Fire Damage|Cold Damage|Lightning Damage|D[ée]g[âa]ts (?:[ée]l[ée]mentaires|de feu|de froid|de foudre)) ?: (.+)$/i,
  chaos: /^(?:Chaos Damage|D[ée]g[âa]ts de chaos) ?: (.+)$/i,
  attacksPerSecond: new RegExp(String.raw`^(?:Attacks per Second|Attaques par seconde) ?: (${NUMBER})`, "i"),
};

const ELEMENT_LINES: Record<Element, RegExp> = {
  fire: /^(?:Fire Damage|D[ée]g[âa]ts de feu) ?:/i,
  cold: /^(?:Cold Damage|D[ée]g[âa]ts de froid) ?:/i,
  lightning: /^(?:Lightning Damage|D[ée]g[âa]ts de foudre) ?:/i,
};

const ranges = (text: string): Range[] => [...text.matchAll(RANGE)].map((m) => [Number(m[1]), Number(m[2])]);
const sum = (list: Range[]): Range | undefined =>
  list.length ? list.reduce<Range>((a, b) => [a[0] + b[0], a[1] + b[1]], [0, 0]) : undefined;

/** Reads the weapon lines of a copied item, or undefined when it has no attack speed. */
export function parseWeaponStats(lines: string[]): WeaponStats | undefined {
  let stats: WeaponStats | undefined;
  const physical: Range[] = [];
  const elemental: Range[] = [];
  const elements: (Element | undefined)[] = [];
  const chaos: Range[] = [];
  let aps: number | undefined;
  for (const line of lines) {
    const text = line.trim();
    let m: RegExpExecArray | null;
    if ((m = LINES.attacksPerSecond.exec(text))) aps = Number(m[1].replace(",", "."));
    else if ((m = LINES.physical.exec(text))) physical.push(...ranges(m[1]));
    else if ((m = LINES.chaos.exec(text))) chaos.push(...ranges(m[1]));
    else if ((m = LINES.elemental.exec(text))) {
      const element = ELEMENTS.find((e) => ELEMENT_LINES[e].test(text));
      for (const range of ranges(m[1])) {
        elemental.push(range);
        elements.push(element);
      }
    }
  }
  if (aps) stats = { physical: sum(physical), elemental, elements, chaos: sum(chaos), attacksPerSecond: aps };
  return stats;
}

export interface WeaponDps {
  physical: number;
  elemental: number;
  chaos: number;
  total: number;
  /** Physical DPS once the weapon has 20% quality, when it has less and can still get it. */
  physicalAtQ20?: number;
}

const average = (r?: Range) => (r ? (r[0] + r[1]) / 2 : 0);

export function weaponDps(item: ParsedItem): WeaponDps | undefined {
  const w = item.weapon;
  if (!w) return undefined;
  const physical = average(w.physical) * w.attacksPerSecond;
  const elemental = w.elemental.reduce((s, r) => s + average(r), 0) * w.attacksPerSecond;
  const chaos = average(w.chaos) * w.attacksPerSecond;
  const dps: WeaponDps = { physical, elemental, chaos, total: physical + elemental + chaos };
  const quality = item.quality ?? 0;
  if (physical > 0 && quality < 20 && !item.corrupted && !item.mirrored && !item.sanctified) {
    // Quality is its own multiplier in PoE2, not added to "increased Physical Damage" (checked
    // against the trade site's pdps, December 2026).
    dps.physicalAtQ20 = (physical * 120) / (100 + quality);
  }
  return dps;
}

/**
 * Elemental DPS by element, its sum being `weaponDps().elemental`. With several elements the game
 * lists their hits without naming them: each is the one whose "Adds # to #" lines (`added`, summed
 * by element) give exactly that hit. Undefined when a hit can't be told for sure.
 */
export function elementalDps(item: ParsedItem, added: Partial<Record<Element, Range>>): Partial<Record<Element, number>> | undefined {
  const w = item.weapon;
  if (!w) return {};
  const out: Partial<Record<Element, number>> = {};
  const same = (a: Range | undefined, b: Range) => !!a && a[0] === b[0] && a[1] === b[1];
  for (const [i, range] of w.elemental.entries()) {
    let element = w.elements[i];
    if (!element) {
      // Two elements with the same hit: either way round, the DPS is the same. Not if only one is listed.
      const fits = ELEMENTS.filter((e) => !w.elements.includes(e) && same(added[e], range));
      const listed = w.elemental.filter((r, j) => !w.elements[j] && same(r, range)).length;
      if (fits.length !== listed) return undefined;
      element = fits.find((e) => out[e] === undefined)!;
    }
    out[element] = (out[element] ?? 0) + average(range) * w.attacksPerSecond;
  }
  return out;
}
