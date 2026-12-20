// Read-only inventory comparison. Input snapshots are public poe.ninja overviews, never settings.
import fs from "node:fs";
import path from "node:path";
const dir = process.env.CEZ_ARTIFACTS_DIR;
if (!dir) throw new Error("CEZ_ARTIFACTS_DIR is required");
const data = JSON.parse(fs.readFileSync("src/data/mod-data.json", "utf8"));
const read = file => JSON.parse(fs.readFileSync(file, "utf8").replace(/^\uFEFF/, ""));
const rows = ["# Public crafting inventory comparison", "", "Snapshot: 2026-12-19, Conquerors of Wraeclast. Presence here proves catalogue/price coverage, not current drops or complete crafting simulation.", "", "| Category | Item | Exchange name known | Guaranteed modifier rules |", "|---|---|---|---|"];
let count = 0;
for (const file of fs.readdirSync(dir).filter(f => /^catalog-.*\.json$/.test(f)).sort()) {
  const category = file.slice(8, -5);
  for (const item of read(path.join(dir, file)).items ?? []) {
    count++;
    rows.push(`| ${category} | ${item.name} | ${data.exchange?.[item.name] ? "yes" : "no"} | ${data.essences.some(e => e.name === item.name) ? "yes" : "—"} |`);
  }
}
rows.push("", `Total catalogue entries: ${count}.`);
fs.writeFileSync(path.join(dir, "crafting-inventory.md"), rows.join("\n"));
const currentOmens = new Set(read(path.join(dir, "catalog-Ritual.json")).items.map(i => i.name));
const omenRows = ["# Omen inventory", "", "Economy presence is not proof of drop availability. Legacy definitions are deliberately retained.", "", "| Omen | In current economy catalogue | Effect in bundled data |", "|---|---|---|"];
for (const [name, effect] of Object.entries(data.omens).sort(([a], [b]) => a < b ? -1 : 1)) omenRows.push(`| ${name} | ${currentOmens.has(name) ? "yes" : "no — not evidence of removal"} | ${effect || "No effect supplied"} |`);
fs.writeFileSync(path.join(dir, "omen-inventory.md"), omenRows.join("\n"));
const i18n = fs.readFileSync("src/i18n.ts", "utf8");
const start = i18n.indexOf("const FR:");
const dictionary = i18n.slice(start, i18n.indexOf("\n};", start));
const keys = [...dictionary.matchAll(/^\s*(?:"((?:[^"\\]|\\.)*)"|([A-Za-z][\w]*)):\s*"/gm)].map(m => m[1] || m[2]);
console.log(JSON.stringify({ catalogueEntries: count, uiKeys: keys.length, englishCharacters: keys.join("\n").length, englishWords: keys.join(" ").split(/\s+/).length }));
