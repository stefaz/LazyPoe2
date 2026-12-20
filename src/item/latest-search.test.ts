import { expect, it } from "vitest";
import { latestSearch } from "./latest-search";
it("settles success, empty results and request errors, and permits retry", async () => {
  const run = latestSearch();
  let loading = false, error: unknown = "", result: unknown;
  const state = { loading: (v: boolean) => { loading = v; }, error: (v: unknown) => { error = v; } };
  await run(async () => [], async v => { result = v; }, state);
  expect(result).toEqual([]); expect(loading).toBe(false);
  await run(async () => { throw "HTTP 429"; }, async () => {}, state);
  expect(error).toBe("HTTP 429"); expect(loading).toBe(false);
  await run(async () => ["listing"], async v => { result = v; }, state);
  expect(error).toBe(""); expect(result).toEqual(["listing"]);
  await run(async () => [], async () => { throw "fetch failed"; }, state);
  expect(error).toBe("fetch failed"); expect(loading).toBe(false);
});
it("ignores obsolete errors while a newer search is pending", async () => {
  const run = latestSearch(); let resolve!: (v: string) => void; let reject!: (v: string) => void;
  let loading = false, result = "", error: unknown;
  const state = { loading: (v: boolean) => { loading = v; }, error: (v: unknown) => { error = v; } };
  const older = new Promise<string>((_, no) => { reject = no; });
  const newer = new Promise<string>(yes => { resolve = yes; });
  const first = run(() => older, async v => { result = v; }, state);
  const second = run(() => newer, async v => { result = v; }, state);
  reject("old failure"); await first;
  expect(loading).toBe(true); expect(error).toBe("");
  resolve("new listing"); await second;
  expect(result).toBe("new listing"); expect(loading).toBe(false);
});

it.each([false, true])("invalidates late completion after close (failure=%s)", async (failure) => {
  const run = latestSearch();
  let finish!: () => void;
  const gate = new Promise<void>(resolve => { finish = resolve; });
  const calls: unknown[] = [];
  const state = { loading: (v: boolean) => calls.push(v), error: (e: unknown) => calls.push(e) };
  const pending = run(async () => { await gate; if (failure) throw new Error("late"); return "old"; }, async v => { calls.push(v); }, state);
  run.invalidate();
  calls.length = 0;
  finish();
  await pending;
  expect(calls).toEqual([]);
});
