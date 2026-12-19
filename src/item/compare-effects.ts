import type { ParsedItem } from "./parser";
import type { ModData } from "./possible-mods";
import { ELEMENTS, elementalDps, type Element } from "./weapon";
import { RESISTANCES, addedElemental, lineResistances, tradeRows, type Resistance } from "./trade";

const number = String.raw`[+-]?\d+(?:\.\d+)?(?:\([+-]?\d+(?:\.\d+)?-[+-]?\d+(?:\.\d+)?\))?`;
const scalar = new RegExp(`^(${number})(%?)( .+)$`);
const added = new RegExp(`^(Adds )(${number})( to )(${number})( .+)$`);
const leech = new RegExp(`^(Leech )(${number})(% of .+)$`);
const roll = (s: string) => Number(s.replace(/\(.*\)/, ""));
const signed = (n: number) => `${n > 0 ? "+" : ""}${Math.round(n * 1000) / 1000}`;

/** Only stat-value positions are variable. Numbers in conditions, skill names,
 * durations and descriptions stay in the identity, never become operands. */
function numeric(line: string) {
  let m = added.exec(line);
  if (m) return { key: `Adds # to #${m[5]}`, values: [roll(m[2]), roll(m[4])], display: `${m[2]} to ${m[4]}`, unit: "", range: true };
  m = leech.exec(line);
  if (m) return { key: `Leech #${m[3]}`, values: [roll(m[2])], display: `${m[2]}%`, unit: "%", range: false };
  m = scalar.exec(line);
  // A leading stat amount, not an arbitrary count in prose (e.g. "2 Projectiles...").
  if (m && /^(?: to | increased | reduced | more | less )/.test(m[3]))
    return { key: `#${m[2]}${m[3]}`, values: [roll(m[1])], display: `${m[1]}${m[2]}`, unit: m[2], range: false };
}

export interface CompareRow {
  id: string;
  label: string;
  here: number;
  mine: number;
  diff: number;
  /** Counted in the total above it. */
  part?: boolean;
}

const RESISTANCE_NAMES: Record<Resistance, string> = {
  fire: "Fire Resistance",
  cold: "Cold Resistance",
  lightning: "Lightning Resistance",
  chaos: "Chaos Resistance",
};

const DPS_NAMES: Record<Element, string> = { fire: "Fire DPS", cold: "Cold DPS", lightning: "Lightning DPS" };

/** Each resistance of the item, all its lines added up (modifiers, runes, enchantments). */
function resistancesOf(item: ParsedItem, data: ModData): Map<Resistance, number> {
  const sums = new Map<Resistance, number>();
  for (const line of [...item.mods.flatMap((m) => m.lines), ...item.runes, ...item.enchants])
    for (const { resistance, value } of lineResistances(line, data)) sums.set(resistance, (sums.get(resistance) ?? 0) + value);
  return sums;
}

/** Weapon (elemental DPS by element too), defence and total values of both items (the price check's rows), then their resistances:
 * the elemental total with each element under it, and chaos on its own (it isn't in that total). */
export function compareTotals(here: ParsedItem, mine: ParsedItem, data: ModData): CompareRow[] {
  const round = (n: number) => Math.round(n * 10) / 10;
  const row = (id: string, label: string, a: number, b: number): CompareRow => ({ id, label, here: round(a), mine: round(b), diff: round(a - b) });
  const pick = (item: ParsedItem) =>
    tradeRows(item, data).rows.filter((r) => /^(?:weapon|defence|total)$/.test(r.group) && !/_resistance$/.test(r.target.id));
  const [a, b] = [pick(here), pick(mine)];
  const rows = [...new Set([...a, ...b].map((r) => r.target.id))].map((id) => {
    const [x, y] = [a, b].map((list) => list.find((r) => r.target.id === id));
    return row(id, (x ?? y)!.label, x?.value ?? 0, y?.value ?? 0);
  });

  // The elemental DPS by element, when the copied text tells them apart on both weapons.
  const [left, right] = [here, mine].map((item) => elementalDps(item, addedElemental(item, data)));
  const edps = rows.findIndex((r) => r.id === "edps");
  if (edps >= 0 && left && right) {
    const parts = ELEMENTS.filter((e) => left[e] || right[e]).map((e) => ({ ...row(`edps-${e}`, DPS_NAMES[e], left[e] ?? 0, right[e] ?? 0), part: true }));
    rows.splice(edps + 1, 0, ...parts);
  }

  const [ours, theirs] = [resistancesOf(here, data), resistancesOf(mine, data)];
  const shown = RESISTANCES.filter((r) => ours.has(r) || theirs.has(r));
  const elements = shown.filter((r) => r !== "chaos");
  const sum = (of: Map<Resistance, number>) => elements.reduce((n, r) => n + (of.get(r) ?? 0), 0);
  if (elements.length) rows.push(row("elemental", "total Elemental Resistance", sum(ours), sum(theirs)));
  for (const r of shown) {
    const line = row(r, RESISTANCE_NAMES[r], ours.get(r) ?? 0, theirs.get(r) ?? 0);
    rows.push(r === "chaos" ? line : { ...line, part: true });
  }
  return rows;
}

export function compareEffects(here: ParsedItem, mine: ParsedItem, data: ModData) {
  const effects = (item: ParsedItem) => {
    // Source identities survive trade-row merging; labels cannot identify hybrid/duplicate contributions.
    const covered = new Set(tradeRows(item, data).rows.filter(r => r.partOf?.length).flatMap(r => r.sourceKeys ?? [r.key]));
    // Every resistance is in the table (compareTotals), wherever it comes from.
    const isResistance = (line: string) => lineResistances(line, data).length > 0;
    return [
      ...item.mods.flatMap((m, i) => {
        const lines = m.lines.filter((line, j) => !covered.has(`m${i}l${j}`) && !isResistance(line));
        return lines.reduce<string[]>((joined, line) => {
          const previous = joined[joined.length - 1];
          if (previous && /\b(?:on|to|of|with|as|and|or|the|a|an)\s*$/i.test(previous) && !numeric(line)) joined[joined.length - 1] += `\n${line}`;
          else joined.push(line);
          return joined;
        }, []);
      }),
      ...item.runes.filter((line, i) => !covered.has(`rune${i}`) && !isResistance(line)),
      ...item.enchants.filter((line) => !isResistance(line)),
      ...(item.allocations ?? []).filter((_, i) => !covered.has(`alloc${i}`)),
      ...(item.grantedSkills ?? []).filter((_, i) => !covered.has(`skill${i}`)),
    ].map(line => ({ line, num: numeric(line), // Item classes are kept separate conservatively, including local weapon/armour stats.
      scope: item.itemClass }));
  };
  const a = effects(here), b = effects(mine);
  const out: EffectChange[] = [];
  // Cancel exact copies first, then pair changed values; keep duplicate counts.
  const pending = a.filter(x => {
    const i = b.findIndex(y => y.line === x.line && y.scope === x.scope);
    if (i < 0) return true;
    b.splice(i, 1); return false;
  });
  for (const x of pending) {
    const i = x.num ? b.findIndex(y => y.scope === x.scope && y.num?.key === x.num!.key) : -1;
    if (i >= 0) {
      const y = b.splice(i, 1)[0];
      const n = x.num!, old = y.num!;
      out.push({ kind: "changed", line: x.line, here: n.display, mine: old.display,
        diff: n.values.map((v, j) => signed(v - old.values[j])).join(n.range ? " to " : " / ") + n.unit });
    } else out.push({ kind: "added", line: x.line, here: x.num?.display ?? "Present", mine: "—", diff: "+ Added" });
  }
  for (const y of b) out.push({ kind: "removed", line: y.line, here: "—", mine: y.num?.display ?? "Present", diff: "− Removed" });
  return out;
}


export interface EffectChange {
  kind: "added" | "removed" | "changed";
  line: string;
  here: string;
  mine: string;
  diff: string;
}

/** Presence colours describe additions/removals, never a judgment of benefit. */
export function groupEffects(rows: EffectChange[]) {
  return [
    { title: "Gains", kind: "added", rows: rows.filter(r => r.kind === "added") },
    { title: "Losses", kind: "removed", rows: rows.filter(r => r.kind === "removed") },
    { title: "Changes", kind: "changed", rows: rows.filter(r => r.kind === "changed") },
  ].filter(group => group.rows.length);
}
