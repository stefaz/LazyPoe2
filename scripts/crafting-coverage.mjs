// Reproducible coverage of the preserved public economy snapshot, not a live-drop list.
import fs from "node:fs";
import path from "node:path";
const dir = process.env.CEZ_ARTIFACTS_DIR;
if (!dir) throw new Error("CEZ_ARTIFACTS_DIR required");
const read = file => JSON.parse(fs.readFileSync(file, "utf8").replace(/^\uFEFF/, ""));
const data = read("src/data/mod-data.json");
const utility = read("src/data/utility-crafting.json");
const currency = fs.readFileSync("src/item/currency.ts", "utf8");
const omenBlock = currency.split("const OMENS_BY_CURRENCY:")[1].split("};")[0];
const selectorOmens = new Set([...omenBlock.matchAll(/"([^"]+)"/g)].map(m => `Omen of ${m[1]}`));
const legacyBlock = currency.split("const LEGACY_OMENS = new Set([")[1].split("]")[0];
const legacy = new Set([...legacyBlock.matchAll(/"([^"]+)"/g)].map(m => m[1]));
const guaranteed = new Set(data.essences.map(x => x.name));
const catalysts = new Set(utility.catalysts.map(x => x.name));
const augments = new Set(utility.augments.map(x => x.name));
function coverage(category, name) {
  if (legacy.has(name)) return ["Legacy masqué", "Retrait documenté GGG ; définitions historiques conservées, pas de nouveau craft."];
  if (name.startsWith("Omen of ")) {
    if (/Chance|the Ancients/.test(name)) return ["Non pris en charge", "Orb of Chance désactivé : pool et poids de résultats uniques non établis."];
    if (selectorOmens.has(name)) return ["Conditionnel", "Effet appliqué au craft associé ; restrictions de cible, niveaux connus et probabilités disponibles seulement."];
    if (/Chaotic /.test(name)) return ["Non pris en charge", "Waystones hors modèle équipement ; retrait 1.0 rapporté par source communautaire, texte officiel direct non vérifié."];
    return ["Hors simulation équipement", "Effet de jeu/rencontre/marchand ; description catalogue seule, aucune opération simulée."];
  }
  if (guaranteed.has(name)) return ["Conditionnel", "Modificateur garanti et cibles extraits ; sélection/remplacement simulés, pas de poids inventés ; Crafted existant peut bloquer."];
  if (catalysts.has(name)) return ["Conditionnel", "Type qualité/cible/plafond ; gain numérique par usage et recalcul des affixes non simulés."];
  if (augments.has(name)) return ["Conditionnel", "Insertion/cibles/effets selon hypothèses explicites de sockets et limites ; pas de recalcul final ni identité des augments installés."];
  if (/Thaumaturgic Flux/.test(name)) return ["Simulé borné", "Gemme Kalguuran reconnue, niveau cible exact ; origine/niveau/corruption contrôlés, pas de statistiques recalculées."];
  if (name === "Perfect Flux") return ["Simulé borné", "Compétences accordées reconnues sous niveau 20 projetées à 20 ; niveaux augmentés ambigus refusés."];
  if (/Flux$/.test(name)) return ["Conditionnel", "Branches de conversion de résistance seulement ; équivalence numérique et poids non établis."];
  if (/Verisium|Starlit Ore|Crest of/.test(name)) return ["Conditionnel", "760 recettes extraites, quantités/prix composés ; identité/bench requis, résultat base seulement, pas de rolls finaux."];
  if (/Jeweller's Orb|Gemcutter's Prism/.test(name)) return ["Simulé borné", "Gemme skill : sockets 3/4/5 ou qualité +5 plafonnée 20 ; restrictions gemme/corruption et état inconnu explicites."];
  if (/Vaal .*Infuser/.test(name)) return ["Conditionnel", "Seuil et plage de qualité/corruption ; aucun poids ni résultat aléatoire exact."];
  if (/Whetstone|Armourer's Scrap|Arcanist's Etcher|Glassblower's Bauble/.test(name)) return ["Conditionnel", "Classe/plafond 20 et immutabilité ; gain par usage et statistiques non recalculés."];
  if (name === "Artificer's Orb") return ["Conditionnel", "Socket supplémentaire sous plafond explicitement supposé, pas de capacité cachée devinée."];
  if (name === "Ancient Infuser") return ["Conditionnel", "Corruption tablette ; pas une création de socket, résultat exact inconnu."];
  if (/Architect's Orb|Crystallised Corruption|Core Destabiliser|Vaal Cultivation Orb|Vaal Siphoner|Orb of Sacrifice|Hinekora's Lock|Mirror of Kalandra|Orb of Extraction/.test(name)) return ["Conditionnel", "Garde de cible et branches/étapes/risques explicites ; extraction/enchantement/futur RNG et résultat numérique complets indisponibles."];
  if (name === "Orb of Chance") return ["Non pris en charge", "Pool actuel d'uniques éligibles et probabilités non établis ; sélecteur désactivé."];
  if (/Shard|Scroll of Wisdom|Cryptic Key/.test(name)) return ["Hors simulation équipement", "Agrégation/identification/accès ; pas un craft d'affixes sur objet identifié copié."];
  if (category === "Currency") return ["Simulé borné", "Modèle d'affixes/de branches existant ; cible, grade et données disponibles, pas de prédiction du tirage réel."];
  if (category === "Abyss" && /bone|Rib|Cranium/.test(name)) return ["Conditionnel", "Desecration : candidats/mods dévoilables et omens ; choix réel non prédit."];
  if (category === "Forgemarks") return ["Conditionnel", "Modèle de reforge par slot/grade et matériaux ; pas de résultat réel garanti."];
  if (["Fragments", "UncutGems", "LineageSupportGems"].includes(category) || /Breachstone|Splinter|Logbook|Saga/.test(name)) return ["Hors simulation équipement", "Accès/progression/gemme ou recette hors workflow ; prix/échange ne signifient pas simulation de crafting."];
  return ["Non pris en charge", "Aucune transformation testée pour cette entrée ; présence catalogue et prix ne suffisent pas."];
}
const rows = [];
for (const file of fs.readdirSync(dir).filter(f => /^catalog-.*\.json$/.test(f)).sort()) {
  const category = file.slice(8, -5);
  const overview = read(path.join(dir, file));
  const quotes = new Map((overview.lines ?? []).map(x => [x.id, x.primaryValue]));
  for (const item of overview.items ?? []) {
    const [status, limit] = coverage(category, item.name);
    const value = quotes.get(item.id);
    rows.push({ category, name: item.name, status, limit, quote: Number.isFinite(value) && value > 0, exchange: !!data.exchange?.[item.name] });
  }
}
const counts = {};
for (const row of rows) counts[row.status] = (counts[row.status] ?? 0) + 1;
const lines = ["# Matrice consolidée de couverture crafting", "", "Instantané public poe.ninja : 19 décembre 2026, Conquerors of Wraeclast ; données RePoE 1.0.0.5.3. Exhaustif pour les 684 entrées de ces 15 catalogues, pas une garantie de tous les drops actuels. Une cote absente ne prouve ni retrait ni impossibilité de trade.", "", "Simulé borné = transition/candidats modélisés et testés, jamais promesse du résultat RNG du jeu. Conditionnel = effet partiel ou état/hypothèse requis ; une description seule n'est pas une simulation complète. Les règles détaillées et limites sont dans les rapports de lots.", "", `Répartition : ${JSON.stringify(counts)}.`, "", "| Catégorie | Entrée | Couverture | Limite | Cote instantané | Nom échange |", "|---|---|---|---|---|---|"];
for (const r of rows) lines.push(`| ${r.category} | ${r.name} | ${r.status} | ${r.limit} | ${r.quote ? "oui" : "absente"} | ${r.exchange ? "oui" : "non"} |`);
lines.push("", "## Omens supplémentaires / legacy hors catalogue", "", "| Omen | Couverture | Limite |", "|---|---|---|");
for (const name of Object.keys(data.omens).sort()) if (!rows.some(r => r.name === name)) {
  const [status, limit] = coverage("Ritual", name);
  lines.push(`| ${name} | ${status} | ${limit} |`);
}
fs.writeFileSync(path.join(dir, "crafting-coverage.md"), lines.join("\n") + "\n");
fs.writeFileSync(path.join(dir, "crafting-coverage.json"), JSON.stringify({ snapshot: "2026-12-19", counts, entries: rows }, null, 2));
console.log(JSON.stringify({ entries: rows.length, counts }));
