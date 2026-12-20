import { describe, expect, it, vi } from "vitest";
// prices.ts (the units, the number format) listens to the window's storage when loaded.
vi.hoisted(() => {
  vi.stubGlobal("window", { addEventListener: () => {} });
  vi.stubGlobal("localStorage", { getItem: () => null, setItem: () => {}, removeItem: () => {} });
});
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
vi.mock("../debug", () => ({ debugLog: vi.fn() }));
import { compactValue, stashValue, type StashSlot } from "./stash";

// Rates in the prices' primary currency (here exalted): 1 div = 200 ex, 1 chaos = 20 ex.
const rates = { exalted: 1, chaos: 20, divine: 200 };
const slot = (key: string, name: string | null, count: number | null, more: Partial<StashSlot> = {}): StashSlot => ({
  key, name, count, approx: false, unreadable: false, x: 100, y: 200, size: 86, ...more,
});

describe("compactValue", () => {
  it("uses the largest chosen unit the value reaches one of", () => {
    expect(compactValue(48200, ["exalted", "divine"], rates)).toBe("241 div");
    expect(compactValue(150, ["exalted", "divine"], rates)).toBe("150 ex");
    expect(compactValue(150, ["exalted", "chaos", "divine"], rates)).toBe("7.5 c");
  });
  it("falls back to the smallest unit below one of each", () => {
    expect(compactValue(0.25, ["exalted", "divine"], rates)).toBe("0.25 ex");
    expect(compactValue(5, ["divine"], rates)).toBe("0.025 div");
  });
  it("says nothing without a value or a unit", () => {
    expect(compactValue(0, ["exalted"], rates)).toBe("");
    expect(compactValue(10, [], rates)).toBe("");
    expect(compactValue(10, ["chaos"], { exalted: 1 })).toBe("");
  });
});

describe("stashValue", () => {
  const values = { "Divine Orb": 200, "Exalted Orb": 1, "Orb of Chance": 0.5 };
  it("values each stack on its cell and adds them up", () => {
    const v = stashValue(
      [slot("0,0", "Divine Orb", 3, { x: 10, y: 20 }), slot("90,0", "Exalted Orb", 50, { x: 100, y: 20 }), slot("180,0", "Orb of Chance", 0, { x: 190, y: 20 })],
      values, ["exalted", "divine"], rates,
    );
    expect(v.labels.map((l) => [l.x, l.y, l.width, l.text])).toEqual([[10, 20, 86, "3 div"], [100, 20, 86, "50 ex"]]);
    expect(v.total).toBe(650);
    expect(v.approx).toBe(false);
  });
  it("keeps what it can't value out of the total, and counts it", () => {
    const v = stashValue(
      [
        slot("a", "Divine Orb", null, { unreadable: true }),
        slot("b", null, 7),
        slot("c", "Unknown Splinter", 4),
        slot("d", "Exalted Orb", null),
        slot("e", "Exalted Orb", 21600, { approx: true }),
      ],
      values, ["exalted", "divine"], rates,
    );
    expect(v.labels.map((l) => [l.text, l.muted])).toEqual([["? × 1 div", true], ["~108 div", false]]);
    expect(v.total).toBe(21600);
    expect(v.approx).toBe(true);
    expect([v.unreadable, v.unnamed, v.unpriced]).toEqual([1, 1, 1]);
    expect(v.unreadableRows).toEqual([{ name: "Divine Orb", price: 200 }]);
    expect(v.unpricedRows).toEqual([{ name: "Unknown Splinter", count: 4 }]);
    expect(v.unnamedCounts).toEqual([7]);
  });
  it("lists each priced item once, the most valuable first", () => {
    const v = stashValue(
      [slot("a", "Orb of Chance", 40), slot("b", "Divine Orb", 1), slot("c", "Exalted Orb", 5), slot("d", "Orb of Chance", 2, { approx: true })],
      values, ["exalted"], rates,
    );
    expect(v.rows).toEqual([
      { name: "Divine Orb", count: 1, price: 200, value: 200, approx: false },
      { name: "Orb of Chance", count: 42, price: 0.5, value: 21, approx: true },
      { name: "Exalted Orb", count: 5, price: 1, value: 5, approx: false },
    ]);
    expect(v.total).toBe(226);
  });
  it("makes the most valuable stack stand out when asked", () => {
    const slots = [slot("a", "Divine Orb", 1), slot("b", "Exalted Orb", 2)];
    expect(stashValue(slots, values, ["exalted"], rates, true).labels.map((l) => l.best)).toEqual([true, false]);
    expect(stashValue(slots, values, ["exalted"], rates).labels.every((l) => !l.best)).toBe(true);
    expect(stashValue([slots[0]], values, ["exalted"], rates, true).labels[0].best).toBe(false);
  });
});
