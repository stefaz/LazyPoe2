// Parser for the text Path of Exile 2 puts on the clipboard, in English or French.
// Supports the advanced copy (Ctrl+Alt+C), which annotates each modifier
// with its affix type, name, tier and tags. A French item keeps its French texts
// for display; french.ts then finds its English base and mod names.

import { parseWeaponStats, type WeaponStats } from "./weapon";
import kalguuran from "../data/kalguuran-skills.json";

export type ModKind = "prefix" | "suffix" | "implicit" | "unique" | "other";

export interface ParsedMod {
  kind: ModKind;
  /** Extra words before "Prefix/Suffix Modifier", e.g. "Desecrated". */
  qualifier?: string;
  /** Affix name, e.g. "Minstrel's". */
  name?: string;
  tier?: number;
  tags: string[];
  /** Stat lines, as shown in game (a hybrid mod has several). */
  lines: string[];
}

export type GameLanguage = "en" | "fr";

export interface Defences {
  armour?: number;
  evasion?: number;
  energyShield?: number;
}

/** Defence lines of the properties section, English or French. */
const DEFENCE_LINES: [keyof Defences, RegExp][] = [
  ["armour", /^(?:Armour|Armure) ?: (\d+)/],
  ["evasion", /^(?:Evasion Rating|Score d['’][ée]vasion|[ÉE]vasion) ?: (\d+)/],
  ["energyShield", /^(?:Energy Shield|Bouclier d['’][ée]nergie) ?: (\d+)/],
];

export interface ParsedItem {
  /** Language of the game client that copied the item. */
  language?: GameLanguage;
  /** Item class as shown in game (in the game's language). */
  itemClassLabel?: string;
  /** Base name as shown in game, for French items. */
  baseLabel?: string;
  itemClass: string;
  rarity: string;
  /** Rare/unique name. Undefined for normal and magic items. */
  name?: string;
  /** Base type for normal/rare/unique items; full name line for magic items. */
  baseType: string;
  itemLevel?: number;
  /** "Requires: Level 61": the character level needed to use it. */
  requiredLevel?: number;
  quality?: number;
  /** Catalyst category as copied, distinct from ordinary equipment quality. */
  qualityType?: string;
  /** Socket count only; clipboard S markers do not identify the installed augments. */
  augmentSockets?: number;
  gem?: { kind: "skill" | "support"; level?: number; supportSockets?: number; kalguuran?:boolean; augmentedLevel?:boolean };
  corrupted: boolean;
  /** Sanctified (Omen of Sanctification) or Mirrored: can't be modified any more. */
  sanctified?: boolean;
  mirrored?: boolean;
  unidentified: boolean;
  /** Tier shown on some unidentified items, e.g. "Unidentified (Tier 2)"; gone once identified. */
  unidentifiedTier?: number;
  /** True when the text comes from the advanced copy (Ctrl+Alt+C). */
  isAdvancedCopy: boolean;
  runes: string[];
  enchants: string[];
  /** "Grants Skill: Level 17 Withering Presence" lines (some uniques), outside the modifiers. */
  grantedSkills?: string[];
  grantedSkillLevels?: { name: string; level: number }[];
  /** Allocated notables outside the modifiers (Distorted Amulet). Anointed ones are in `enchants`. */
  allocations?: string[];
  mods: ParsedMod[];
  /** Damage and attack speed, for weapons. */
  weapon?: WeaponStats;
  /** Armour, evasion and energy shield as shown (quality and the item's mods included). */
  defences?: Defences;
  /** The properties section's lines as shown ("Monster Pack Size: +17% (augmented)"…). */
  properties?: string[];
  /** Stackable items (currency, essences…): how many are in the stack. */
  stackSize?: number;
}

export const SECTION_SEPARATOR = "--------";

const MOD_HEADER =
  /^\{ (?:(.+?) )?(Prefix|Suffix|Implicit|Unique) Modifier(?: "([^"]*)")?(?: \((?:Tier|Rank): (\d+)\))?(?: [—–-] (.+?))? \}$/;

/** Words of the copied text, per game language. */
interface Labels {
  itemClass: RegExp;
  rarity: RegExp;
  itemLevel: RegExp;
  quality: RegExp;
  corrupted: string;
  sanctified: string;
  mirrored: string;
  unidentified: string;
  rarities: Record<string, string>;
}

const LABELS: Record<GameLanguage, Labels> = {
  en: {
    itemClass: /^Item Class: (.+)$/,
    rarity: /^Rarity: (.+)$/,
    itemLevel: /^Item Level: (\d+)/,
    quality: /^Quality: \+(\d+)%/,
    corrupted: "Corrupted",
    sanctified: "Sanctified",
    mirrored: "Mirrored",
    unidentified: "Unidentified",
    rarities: {},
  },
  fr: {
    itemClass: /^Classe d['’]objet ?: (.+)$/,
    rarity: /^Raret[ée] ?: (.+)$/,
    itemLevel: /^Niveau de l['’]objet ?: (\d+)/,
    quality: /^Qualit[ée] ?: \+(\d+)%/,
    corrupted: "Corrompu",
    sanctified: "Sanctifié",
    mirrored: "Reflété",
    unidentified: "Non identifié",
    rarities: { Normal: "Normal", Magique: "Magic", Rare: "Rare", Unique: "Unique" },
  },
};

/**
 * French modifier header, e.g. { Préfixe : « Name » (Palier : 7) — Vie }. Read loosely
 * (words in any order), since the exact layout varies with the qualifiers.
 */
function frenchModHeader(line: string): RegExpExecArray | null {
  const outer = /^\{ (.+) \}$/.exec(line);
  if (!outer) return null;
  const [body, tags] = outer[1].split(" — ");
  const kind = /pr[ée]fixe/i.test(body)
    ? "Prefix"
    : /suffixe/i.test(body)
      ? "Suffix"
      : /implicite/i.test(body)
        ? "Implicit"
        : /unique/i.test(body)
          ? "Unique"
          : undefined;
  if (!kind) return null;
  const qualifiers = [
    /fissur[ée]/i.test(body) ? "Fractured" : "",
    /profan[ée]/i.test(body) ? "Desecrated" : "",
    /artisanat/i.test(body) ? "Crafted" : "",
  ].filter(Boolean);
  const name = /[«"]\s*([^»"]+?)\s*[»"]/.exec(body)?.[1];
  const tier = /(?:Palier|Rang) ?: ?(\d+)/.exec(body)?.[1];
  const match = [line, qualifiers.join(" ") || undefined, kind, name, tier, tags] as unknown as RegExpExecArray;
  return match;
}

export function parseItem(text: string): ParsedItem | null {
  const lines = text.replace(/\r/g, "").split("\n").map((l) => l.trimEnd());
  const sections: string[][] = [];
  let current: string[] = [];
  for (const line of lines) {
    if (line === SECTION_SEPARATOR) {
      sections.push(current);
      current = [];
    } else if (line !== "") {
      current.push(line);
    }
  }
  sections.push(current);

  const header = sections[0] ?? [];
  const language = (Object.keys(LABELS) as GameLanguage[]).find((lang) => header.some((l) => LABELS[lang].itemClass.test(l))) ??
    (header.includes("Rarity: Gem") && sections.some(s=>s.some(l=>l.startsWith("Place one or more Skill Gems into this Meta Gem"))) ? "en" : undefined);
  if (!language) return null;
  const labels = LABELS[language];
  const find = (re: RegExp) => header.map((l) => re.exec(l)?.[1]).find(Boolean)?.trim();
  const itemClass = find(labels.itemClass) ?? (header.includes("Rarity: Gem") ? "Skill Gems" : undefined);
  const rarityText = find(labels.rarity);
  if (!itemClass || !rarityText) return null;
  const rarity = labels.rarities[rarityText] ?? rarityText;

  const nameLines = header.filter((l) => !labels.itemClass.test(l) && !labels.rarity.test(l));
  const item: ParsedItem = {
    language,
    itemClassLabel: itemClass,
    itemClass,
    rarity,
    name: nameLines.length >= 2 ? nameLines[0] : undefined,
    baseType: nameLines[nameLines.length - 1] ?? "",
    corrupted: false,
    unidentified: false,
    isAdvancedCopy: false,
    runes: [],
    enchants: [],
    mods: [],
  };
  if(["Skill Gems","Support Gems"].includes(itemClass)) item.gem={kind:itemClass==="Support Gems"?"support":"skill"};
  if(item.gem?.kind==="skill" && kalguuran.skills.includes(item.baseType)) item.gem.kalguuran=true;

  for (const section of sections.slice(1)) {
    parseSection(section, item, labels);
  }
  // The properties section comes first, before any modifier.
  if (sections[1] && !sections[1].some((l) => /^\{ /.test(l))) item.properties = [...sections[1]];
  item.weapon = sections[1] ? parseWeaponStats(sections[1]) : undefined;
  for (const line of sections[1] ?? []) {
    for (const [key, re] of DEFENCE_LINES) {
      const m = re.exec(line.trim());
      if (m) (item.defences ??= {})[key] = Number(m[1]);
    }
  }
  return item;
}

function parseSection(section: string[], item: ParsedItem, labels: Labels): void {
  if (section.length === 0) return;

  for (const line of section) {
    if(item.gem){
      const level=/^(?:Level|Niveau)\s*:\s*(\d+)/.exec(line);
      if(level) { item.gem.level=Number(level[1]); if(/\(augmented\)/.test(line))item.gem.augmentedLevel=true; }
      const support=/^(?:Sockets|Ch[âa]sses)\s*:\s*((?:G\s*)+)$/.exec(line);
      if(support) item.gem.supportSockets=(support[1].match(/G/g)??[]).length;
    }
    const itemLevel = labels.itemLevel.exec(line);
    if (itemLevel) item.itemLevel = Number(itemLevel[1]);
    // "Requires: Level 61, 42 Dex" (French: "Nécessite : Niveau 61"), or a "Requirements:"
    // section with a "Level: 61" line.
    const required =
      /^(?:Requires|Requirements|N[ée]cessite|Requiert|Pr[ée]requis)\s*:?\s*(?:Level|Niveau)\s*:?\s*(\d+)/i.exec(line) ??
      (/^(?:Requirements|Pr[ée]requis|N[ée]cessite)/i.test(section[0]) ? /^(?:Level|Niveau)\s*:\s*(\d+)/i.exec(line) : null);
    if (required) item.requiredLevel = Number(required[1]);
    const stack = /^(?:Stack Size|Taille de la pile|Taille de pile)\s*:\s*([\d\s.,\u00a0]+)\//.exec(line);
    if (stack) item.stackSize = Number(stack[1].replace(/[\s.,\u00a0]/g, ""));
    const quality = labels.quality.exec(line);
    if (quality) item.quality = Number(quality[1]);
    const catalyst = /^(?:Quality|Qualit[ée])\s*\(([^)]+)\)\s*:\s*\+(\d+)%/.exec(line);
    if (catalyst) { item.qualityType = catalyst[1]; item.quality = Number(catalyst[2]); }
    const sockets = /^(?:Sockets|Ch[âa]sses)\s*:\s*(.*?)\s*$/.exec(line);
    if (sockets && /^(?:S\s*)*$/.test(sockets[1])) item.augmentSockets = (sockets[1].match(/S/g) ?? []).length;
    if (line === labels.corrupted) item.corrupted = true;
    if (line === labels.sanctified) item.sanctified = true;
    if (line === labels.mirrored) item.mirrored = true;
    if (line === labels.unidentified || line.startsWith(`${labels.unidentified} (`)) {
      item.unidentified = true;
      const tier = /\((?:Tier|Palier|Rang) ?:? ?(\d+)\)$/.exec(line);
      if (tier) item.unidentifiedTier = Number(tier[1]);
    }
  }

  const headerOf = (l: string) => (item.language === "fr" ? frenchModHeader(l) : MOD_HEADER.exec(l));
  // Lines under a modifier header belong to that modifier: only the ones before it are read here.
  const firstHeader = section.findIndex((l) => headerOf(l));
  const loose = (firstHeader < 0 ? section : section.slice(0, firstHeader)).filter((l) => /^Allocates .+/.test(l));
  const anointed = loose.filter((l) => l.endsWith(" (enchant)"));
  item.enchants.push(...anointed.map((l) => stripSuffix(l, " (enchant)")));
  const allocations = loose.filter((l) => !anointed.includes(l));
  if (allocations.length) item.allocations = [...new Set([...(item.allocations ?? []), ...allocations])];

  if (section.some((l) => headerOf(l))) {
    item.isAdvancedCopy = true;
    parseAdvancedMods(section, item, headerOf);
    return;
  }

  // Sections without modifier headers: granted skills, runes, enchants, or plain (simple copy) mods.
  const skills = section.filter((l) => /^(?:Grants Skill|Confère la compétence)\s*:/.test(l));
  if (skills.length) item.grantedSkills = [...(item.grantedSkills ?? []), ...skills];
  for(const line of skills){
    const skill=/^(?:Grants Skill|Confère la compétence)\s*:\s*(?:Level|Niveau)\s+(\d+)\s+(.+)$/.exec(line);
    if(skill) (item.grantedSkillLevels??=[]).push({name:skill[2],level:Number(skill[1])});
  }
  if (section.every((l) => l.endsWith(" (rune)"))) {
    item.runes.push(...section.map((l) => stripSuffix(l, " (rune)")));
  } else if (section.every((l) => l.endsWith(" (enchant)"))) {
    item.enchants.push(...section.filter((l) => !anointed.includes(l)).map((l) => stripSuffix(l, " (enchant)")));
  }
}

function parseAdvancedMods(section: string[], item: ParsedItem, headerOf: (l: string) => RegExpExecArray | null): void {
  let mod: ParsedMod | undefined;
  for (const line of section) {
    const header = headerOf(line);
    if (header) {
      const [, qualifier, kind, name, tier, tags] = header;
      mod = {
        kind: kind.toLowerCase() as ModKind,
        qualifier: qualifier || undefined,
        name: name || undefined,
        tier: tier ? Number(tier) : undefined,
        tags: tags ? tags.split(", ") : [],
        lines: [],
      };
      item.mods.push(mod);
    } else if (mod) {
      mod.lines.push(line);
    }
  }
}

function stripSuffix(line: string, suffix: string): string {
  return line.slice(0, -suffix.length);
}

/**
 * Copied with Ctrl+C instead of Ctrl+Alt+C: affix types and tiers are missing. The advanced
 * copy is recognised by its modifier headers, so a Normal item (no modifiers, hence no
 * headers) is never flagged.
 */
export function isSimpleCopy(item: ParsedItem): boolean {
  // An unidentified item has no modifier to read: that isn't a simple copy.
  return !item.isAdvancedCopy && !item.unidentified && item.rarity !== "Normal";
}

export interface AffixSlots {
  prefixes: { used: number; max: number };
  suffixes: { used: number; max: number };
}

/** True for a Desecrated modifier, revealed or not. */
export const isDesecrated = (mod: ParsedMod) =>
  !!mod.qualifier?.includes("Desecrated") || mod.lines.some((l) => /Unrevealed|Desecrated|Profan|non révél/i.test(l));

/**
 * Flasks and charms are Normal or Magic only. Tablets too: only an Atlas passive
 * ("Your Tablets may be upgraded to Rare") can make one Rare, no currency can.
 */
export function canBeRare(item: ParsedItem): boolean {
  return !/\b(Flasks?|Charms?|Tablets?)$/.test(item.itemClass);
}

/** Maximum number of prefixes/suffixes for an item, per crafting rules. */
export function maxAffixes(item: ParsedItem): number {
  switch (item.rarity) {
    case "Magic":
      return 1;
    case "Rare":
      return item.itemClass.endsWith("Jewel") || item.itemClass === "Jewels" ? 2 : 3;
    default:
      return 0;
  }
}

export function affixSlots(item: ParsedItem): AffixSlots {
  const max = maxAffixes(item);
  const count = (kind: ModKind) => item.mods.filter((m) => m.kind === kind).length;
  return {
    prefixes: { used: count("prefix"), max },
    suffixes: { used: count("suffix"), max },
  };
}
