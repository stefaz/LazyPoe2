// Each window may only do what its file in src-tauri/capabilities allows. This follows the code from
// each window's view and compares what it calls with what it is allowed: nothing missing (the call
// would fail), nothing more than needed.

import { describe, expect, it } from "vitest";
import buildRs from "../src-tauri/build.rs?raw";
import libRs from "../src-tauri/src/lib.rs?raw";
import mainCap from "../src-tauri/capabilities/main.json";
import overlayCap from "../src-tauri/capabilities/overlay.json";
import labelsCap from "../src-tauri/capabilities/labels.json";

const FILES = import.meta.glob<string>(["./**/*.vue", "./**/*.ts", "!./**/*.test.ts"], { query: "?raw", import: "default", eager: true });

/** What each function of Tauri's packages needs. A new one must be added here. */
const API: Record<string, string[]> = {
  invoke: [],
  getCurrentWindow: [],
  LogicalSize: [],
  PhysicalSize: [],
  PhysicalPosition: [],
  listen: ["core:event:allow-listen", "core:event:allow-unlisten"],
  emit: ["core:event:allow-emit"],
  getVersion: ["core:app:allow-version"],
  openUrl: ["opener:allow-open-url"],
  check: ["updater:allow-check"],
  relaunch: ["process:allow-restart"],
  enable: ["autostart:allow-enable"],
  disable: ["autostart:allow-disable"],
  isEnabled: ["autostart:allow-is-enabled"],
};
const kebab = (name: string) => name.replace(/_/g, "-").replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`);

interface Part { name: string; code: string }
/** A component is one part; a module, one per top-level declaration (only those used count). */
function partsOf(file: string): Part[] {
  const code = FILES[file].replace(/^\s*\/\/.*$/gm, "");
  if (file.endsWith(".vue") || file === "./main.ts") return [{ name: "", code }];
  // Without its imports: importing a name isn't using it.
  return code.replace(/^import [^;]*;/gm, "").split(/^(?=(?:export )?(?:async )?(?:function|const|let|class) |[a-zA-Z.]+\()/m).map((code) => ({
    name: /^(?:export )?(?:async )?(?:function|const|let|class) (\w+)/.exec(code)?.[1] ?? "",
    code,
  }));
}

function importsOf(file: string): { name: string; local: string; from: string }[] {
  return [...FILES[file].matchAll(/^import (?!type )([^;]*?) from "([^"]+)"/gm)].flatMap(([, what, from]) => {
    const list = /\{([\s\S]*)\}/.exec(what)?.[1].split(",").map((n) => n.trim()).filter((n) => n && !n.startsWith("type ")) ?? [];
    const named = list.map((n) => n.split(" as ")).map(([name, local]) => ({ name, local: local ?? name, from }));
    const main = /^\w+/.exec(what)?.[0];
    return main ? [{ name: "", local: main, from }, ...named] : named;
  });
}

function resolve(from: string, path: string): string | undefined {
  const url = new URL(path, `file:///src/${from.slice(2)}`).pathname.replace(/^\/src\//, "./");
  return [url, `${url}.ts`].find((f) => f in FILES);
}

/** The permissions the code reached from these files needs. */
function needed(start: string[]): string[] {
  const out = new Set<string>();
  const seen = new Set<string>();
  const todo = start.map((file) => ({ file, name: "" }));
  for (let next = todo.pop(); next; next = todo.pop()) {
    const { file, name } = next;
    if (seen.has(`${file}#${name}`)) continue;
    seen.add(`${file}#${name}`);
    for (const { code } of partsOf(file).filter((p) => p.name === name)) {
      const uses = (word: string) => new RegExp(`\\b${word}\\b`).test(code);
      for (const [, command] of code.matchAll(/\binvoke(?:<[^(]*>)?\(\s*"(\w+)"/g)) out.add(`allow-${kebab(command)}`);
      for (const [, method] of code.matchAll(/(?:getCurrentWindow\(\)|\bwin\(\))\.(\w+)\(/g)) out.add(`core:window:allow-${kebab(method)}`);
      if (/\bwindow = getCurrentWindow\(\)/.test(code)) for (const [, method] of code.matchAll(/await window\.(\w+)\(/g)) out.add(`core:window:allow-${kebab(method)}`);
      if (code.includes("data-tauri-drag-region")) ["start-dragging", "internal-toggle-maximize"].forEach((p) => out.add(`core:window:allow-${p}`));
      if (code.includes(".downloadAndInstall(")) out.add("updater:allow-download-and-install");
      for (const i of importsOf(file)) {
        const body = file.endsWith(".vue") || file === "./main.ts" ? true : uses(i.local);
        if (!body) continue;
        if (i.from.startsWith("@tauri-apps/")) {
          if (!API[i.name]) throw new Error(`${file}: say what ${i.name} needs in API`);
          API[i.name].forEach((p) => out.add(p));
        } else if (i.from.startsWith(".") && file !== "./main.ts") {
          const target = resolve(file, i.from);
          // The statements run when the module loads, then the part used.
          if (target) todo.push({ file: target, name: "" }, { file: target, name: i.name });
        }
      }
      if (name || !file.endsWith(".vue")) for (const p of partsOf(file)) if (p.name && uses(p.name)) todo.push({ file, name: p.name });
    }
  }
  return [...out].sort();
}

const allowed = (cap: { permissions: (string | { identifier: string })[] }) => cap.permissions.map((p) => (typeof p === "string" ? p : p.identifier)).sort();
const names = (code: string) => code.split(",").map((c) => c.trim().replace(/^.*::/, "").replace(/"/g, "")).filter(Boolean).sort();

describe("window permissions", () => {
  // main.ts and the tooltips run in every window.
  const every = ["./main.ts", "./components/AppTooltip.vue"];
  it.each([
    ["main", "./views/MainView.vue", mainCap],
    ["overlay", "./views/OverlayView.vue", overlayCap],
    ["labels", "./views/LabelsView.vue", labelsCap],
  ])("%s: exactly what its code calls", (_, view, cap) => {
    expect(allowed(cap)).toEqual(needed([...every, view]));
  });

  it("every command is declared, so that it can be refused", () => {
    expect(names(/COMMANDS: &\[&str\] = &\[([^\]]*)\]/.exec(buildRs)![1])).toEqual(names(/generate_handler!\[([^\]]*)\]/.exec(libRs)![1]));
  });

  it("only the main window has the sensitive ones", () => {
    const sensitive = /export|import|trade-login-(?:set|clear)|unlock|updater|process|autostart/;
    expect([...allowed(overlayCap), ...allowed(labelsCap)].filter((p) => sensitive.test(p))).toEqual([]);
  });
});
