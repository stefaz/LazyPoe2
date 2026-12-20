import { describe, expect, it } from "vitest";
import { OverlayLifetime } from "./overlay-lifetime";

describe("overlay lifetime", () => {
  it("rejects layout and tooltip callbacks after close, including after reopening", async () => {
    const life = new OverlayLifetime();
    const ticket = life.open();
    const pending = Promise.resolve().then(() => life.current(ticket));
    life.close();
    expect(await pending).toBe(false);
    life.open();
    expect(life.current(ticket)).toBe(false);
    expect(life.current(life.ticket())).toBe(true);
  });
  it("starts hidden and invalidates every pending operation on destruction", () => {
    const life = new OverlayLifetime();
    expect(life.current(life.ticket())).toBe(false);
    life.open();
    const resize = life.ticket();
    life.close();
    life.close();
    expect(life.current(resize)).toBe(false);
  });
});
