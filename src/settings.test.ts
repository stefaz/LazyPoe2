import { describe, expect, it } from "vitest";
import { applyChanges, changesBetween } from "./settings";

describe("settings changes", () => {
  const before = { language: "en", overlay: { scale: 1, position: { x: 1, y: 2 } as { x: number; y: number } | null }, hidden: ["a", "b"], gear: { Gloves: "g", Helmets: "h" } as Record<string, string> };

  it("merges objects, replaces lists, and null removes a key", () => {
    const after = applyChanges(before, { overlay: { scale: 2 }, hidden: ["c"], gear: { Gloves: null, Boots: "b" } });
    expect(after).toEqual({ ...before, overlay: { scale: 2, position: { x: 1, y: 2 } }, hidden: ["c"], gear: { Helmets: "h", Boots: "b" } });
    expect(before.gear.Gloves).toBe("g");
  });
  it("gives only what changed, and applying it gives the same result", () => {
    const after = { ...before, overlay: { ...before.overlay, scale: 2 }, hidden: [], gear: { Helmets: "h" } };
    const changes = changesBetween(before, after);
    expect(changes).toEqual({ overlay: { scale: 2 }, hidden: [], gear: { Gloves: null } });
    expect(applyChanges(before, changes)).toEqual(after);
    expect(changesBetween(before, { ...before })).toEqual({});
  });
  it("keeps the changes waiting to be saved together", () => {
    const pending = applyChanges<object>({ overlay: { scale: 2 } }, { overlay: { opacity: 0.5 }, textColors: { canRoll: "#fff" } });
    expect(pending).toEqual({ overlay: { scale: 2, opacity: 0.5 }, textColors: { canRoll: "#fff" } });
  });
});
