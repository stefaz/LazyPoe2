// A special stash tab read on screen (Currency, Essence, Runes…): the value of each cell's
// stack, drawn on the cell, and the tab's total.
import { PRICE_UNITS, formatPrice, type PriceUnit } from "../prices";

/** One cell, as the screen read found it (screen pixels). */
export interface StashSlot {
  key: string;
  /** The item the tab keeps in this cell, when known. */
  name: string | null;
  /** 0: empty; null: covered, or the count couldn't be read. */
  count: number | null;
  /** The count is shown rounded ("21.6K"). */
  approx: boolean;
  /** Seen, but its count couldn't be read. */
  unreadable: boolean;
  x: number;
  y: number;
  size: number;
}

export interface CellLabel {
  x: number;
  y: number;
  width: number;
  height: number;
  text: string;
  muted: boolean;
  best: boolean;
  cell: true;
}

/** One stack in the tab's list: what it is, how many, the price of one and the stack's value. */
export interface StashRow {
  name: string;
  count: number;
  /** One item's price, in the prices' primary currency. */
  price: number;
  value: number;
  /** The count is shown rounded ("21.6K"). */
  approx: boolean;
}

export interface StashValue {
  labels: CellLabel[];
  /** The priced stacks, the most valuable first. */
  rows: StashRow[];
  /** Named stacks whose count couldn't be read (their price of one, when known). */
  unreadableRows: { name: string; price?: number }[];
  /** Named stacks with no price. */
  unpricedRows: { name: string; count: number }[];
  /** The counts in cells the layout doesn't name. */
  unnamedCounts: number[];
  /** The priced stacks' value, in the prices' primary currency. */
  total: number;
  /** Some counts are rounded ("21.6K"): the total is too. */
  approx: boolean;
  /** Stacks whose count couldn't be read, or with no price: not in the total. */
  unreadable: number;
  unpriced: number;
  /** Stacks in cells the layout doesn't name (the Currency tab's free cells). */
  unnamed: number;
}

/**
 * "241 div", "3.4 ex": a value in the largest chosen unit it reaches one of, else the smallest.
 * `rates`: each unit's value in the prices' primary currency.
 */
export function compactValue(value: number, units: PriceUnit[], rates: Partial<Record<PriceUnit, number>>): string {
  const usable = PRICE_UNITS.filter((u) => units.includes(u.id) && Number.isFinite(rates[u.id]) && rates[u.id]! > 0).sort((a, b) => rates[b.id]! - rates[a.id]!);
  if (!usable.length || !Number.isFinite(value) || value <= 0) return "";
  const unit = usable.find((u) => value / rates[u.id]! >= 1) ?? usable[usable.length - 1];
  return `${formatPrice(value / rates[unit.id]!)} ${unit.short}`;
}

/** Each stack's value on its cell, and the tab's total. `best`: the most valuable stack stands out. */
export function stashValue(slots: StashSlot[], values: Record<string, number>, units: PriceUnit[], rates: Partial<Record<PriceUnit, number>>, best = false): StashValue {
  const labels: (CellLabel & { value?: number })[] = [];
  const rows = new Map<string, StashRow>();
  const unreadableRows: StashValue["unreadableRows"] = [];
  const unpricedRows: StashValue["unpricedRows"] = [];
  const unnamedCounts: number[] = [];
  let total = 0;
  let approx = false;
  let unreadable = 0;
  let unpriced = 0;
  let unnamed = 0;
  for (const s of slots) {
    const price = s.name ? values[s.name] : undefined;
    const at = { x: s.x, y: s.y, width: s.size, height: s.size, cell: true as const, best: false };
    if (s.unreadable) {
      // Seen, its count not read: the price of one, greyed.
      if (price) labels.push({ ...at, text: `? × ${compactValue(price, units, rates)}`, muted: true });
      if (s.name) {
        unreadable++;
        unreadableRows.push({ name: s.name, ...(price ? { price } : {}) });
      }
      continue;
    }
    if (!s.count) continue;
    if (!s.name) {
      unnamed++;
      unnamedCounts.push(s.count);
      continue;
    }
    if (!price) {
      unpriced++;
      unpricedRows.push({ name: s.name, count: s.count });
      continue;
    }
    const value = price * s.count;
    total += value;
    approx ||= s.approx;
    // One row per item: a name in two cells adds up.
    const row = rows.get(s.name);
    if (row) Object.assign(row, { count: row.count + s.count, value: row.value + value, approx: row.approx || s.approx });
    else rows.set(s.name, { name: s.name, count: s.count, price, value, approx: s.approx });
    labels.push({ ...at, text: `${s.approx ? "~" : ""}${compactValue(value, units, rates)}`, muted: false, value });
  }
  if (best) {
    const top = Math.max(...labels.map((l) => l.value ?? 0));
    for (const l of labels) l.best = top > 0 && l.value === top && labels.filter((o) => o.value !== undefined).length > 1;
  }
  return {
    labels: labels.map(({ value: _, ...l }) => l),
    rows: [...rows.values()].sort((a, b) => b.value - a.value || a.name.localeCompare(b.name)),
    unreadableRows,
    unpricedRows,
    unnamedCounts,
    total,
    approx,
    unreadable,
    unpriced,
    unnamed,
  };
}
