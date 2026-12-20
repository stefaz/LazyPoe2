// Currency prices from poe.ninja (public PoE2 economy API), fetched by the backend.
// Refreshed at most once an hour per league; the last prices are kept between launches.
import { reactive } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { debugLog } from "./debug";
import type { Settings } from "./settings";

export interface PriceLeague {
  name: string;
  displayName: string;
  hardcore: boolean;
  indexed: boolean;
  /** The league in poe.ninja's page addresses ("conquerorsofwraeclast"). */
  url?: string;
}

export type PriceUnit = "exalted" | "chaos" | "divine";
export const PRICE_UNITS: { id: PriceUnit; name: string; short: string }[] = [
  { id: "exalted", name: "Exalted Orb", short: "ex" },
  { id: "chaos", name: "Chaos Orb", short: "c" },
  { id: "divine", name: "Divine Orb", short: "div" },
];

/** Overviews read: every category of poe.ninja's PoE2 economy (must match prices.rs). */
const CATEGORIES = ["Currency", "Fragments", "Abyss", "UncutGems", "LineageSupportGems", "Essences", "SoulCores", "Idols", "Runes", "Ritual", "Expedition", "Delirium", "Breach", "Verisium", "Forgemarks"];
/** Each category's part of poe.ninja's page addresses (Forgemarks: not known, no page). */
const CATEGORY_PAGES: Record<string, string> = {
  Currency: "currency", Fragments: "fragments", Abyss: "abyssal-bones", UncutGems: "uncut-gems",
  LineageSupportGems: "lineage-support-gems", Essences: "essences", SoulCores: "soul-cores", Idols: "idols",
  Runes: "runes", Ritual: "omens", Expedition: "expedition", Delirium: "liquid-emotions",
  Breach: "breach-catalyst", Verisium: "verisium",
};
const MAX_AGE = 60 * 60 * 1000;
const STORAGE_KEY = "lazypoe2-prices";

interface Overview {
  items?: { id: string; name: string; detailsId?: string }[];
  lines?: {
    id: string;
    primaryValue: number;
    volumePrimaryValue?: number;
    sparkline?: { totalChange?: number; data?: (number | null)[] };
  }[];
}
interface Snapshot {
  league: string;
  fetchedAt: number;
  /** Value of each item, by English name, in the league's primary currency. */
  values: Record<string, number>;
  /** Value of each price unit in that same currency. */
  units: Partial<Record<PriceUnit, number>>;
  /** How many categories it was fetched from: fewer than now, it is fetched again. */
  categories?: number;
  /** By name: the last 7 days (change in % each day, from the first known one) and the trade volume an hour. */
  trends?: Record<string, Trend>;
  /** The league in poe.ninja's page addresses. */
  leagueUrl?: string;
  /** By name: the item's page on poe.ninja, after the league ("currency/divine-orb"). */
  pages?: Record<string, string>;
}

export interface Trend {
  /** Change over the 7 days, in %. */
  change: number;
  /** Change each day, in % (null: no data that day). */
  days: (number | null)[];
  /** Traded an hour, in the league's primary currency. */
  volume?: number;
}

export const prices = reactive<{ snapshot: Snapshot | null; leagues: PriceLeague[]; error: string }>({
  snapshot: loadSnapshot(),
  leagues: [],
  error: "",
});

function loadSnapshot(): Snapshot | null {
  try {
    return JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "null");
  } catch {
    return null;
  }
}

/** Trade leagues, without the leftovers of the game's Early Access. */
// Prices fetched in another window (the options' refresh button): shown here too.
window.addEventListener("storage", (e) => {
  if (e.key === STORAGE_KEY) prices.snapshot = loadSnapshot();
});

/** Prices another window saved more recently than ours. */
function adoptNewer() {
  const stored = loadSnapshot();
  if (stored && (!prices.snapshot || stored.fetchedAt > prices.snapshot.fetchedAt)) prices.snapshot = stored;
}

export async function loadLeagues(): Promise<PriceLeague[]> {
  if (!prices.leagues.length) {
    const all = await invoke<PriceLeague[]>("price_leagues");
    prices.leagues = all.filter((l) => !/early access/i.test(l.name));
  }
  return prices.leagues;
}

/** The current softcore trade league: the first one poe.ninja actively follows. */
export function currentLeague(leagues: PriceLeague[]): string {
  return (leagues.find((l) => !l.hardcore && l.indexed) ?? leagues.find((l) => !l.hardcore) ?? { name: "Standard" }).name;
}

/** The league the settings point to; empty = the current softcore trade league. */
export async function resolveLeague(league: string): Promise<string> {
  return league || currentLeague(await loadLeagues());
}

let loading: Promise<void> | null = null;
let loadingKey: string | null = null;
let generation = 0;
/** Fetches the prices if they are missing, older than an hour or for another league (or now: force). */
export function refreshPrices(settings: Settings["prices"] | undefined, force = false): Promise<void> {
  if (!settings?.enabled) return Promise.resolve();
  const key = settings.league ?? "";
  if (loading && loadingKey === key) return loading;
  const mine = ++generation;
  loadingKey = key;
  loading = (async () => {
    try {
      adoptNewer();
      const league = await resolveLeague(settings.league ?? "");
      if (mine !== generation) return;
      const s = prices.snapshot;
      // Never show quotes from the previous league while this league is loading.
      if (s && s.league !== league) {
        prices.snapshot = null;
        localStorage.removeItem(STORAGE_KEY);
      }
      if (!force && s && s.league === league && s.categories === CATEGORIES.length && s.trends && s.pages && Date.now() - s.fetchedAt < MAX_AGE) return;
      const failures: string[] = [];
      const overviews = await Promise.all(
        CATEGORIES.map((category, index) =>
          invoke<Overview>("price_overview", { league, category }).catch((e) => {
            debugLog(`prices: ${category} of ${league} failed: ${e}`);
            failures.push(category);
            return {} as Overview;
          }).then((o) => ({ ...o, page: CATEGORY_PAGES[CATEGORIES[index]] })),
        ),
      );
      // Keep the last same-league snapshot, including its original age. With none (first start,
      // another league), the categories that came are better than no price at all: counted as
      // incomplete, so the next check fetches them again.
      if (failures.length && (prices.snapshot?.league === league || failures.length === CATEGORIES.length)) throw new Error(`Incomplete prices for ${league}: ${failures.sort().join(", ")}`);
      const pages: Record<string, string> = {};
      const values: Record<string, number> = {};
      const trends: Record<string, Trend> = {};
      const byId: Record<string, number> = {};
      for (const o of overviews) {
        const names = new Map((o.items ?? []).map((i) => [i.id, i.name]));
        for (const i of o.items ?? []) if (o.page && i.detailsId) pages[i.name] ??= `${o.page}/${i.detailsId}`;
        for (const line of o.lines ?? []) {
          if (!Number.isFinite(line.primaryValue) || line.primaryValue <= 0) continue;
          byId[line.id] ??= line.primaryValue;
          const name = names.get(line.id);
          if (name) values[name] = line.primaryValue;
          if (name && line.sparkline)
            trends[name] = { change: line.sparkline.totalChange ?? 0, days: line.sparkline.data ?? [], volume: line.volumePrimaryValue };
        }
      }
      if (!Object.keys(values).length) throw new Error("no prices for this league");
      const units: Snapshot["units"] = {};
      for (const u of PRICE_UNITS) if (byId[u.id]) units[u.id] = byId[u.id];
      const leagueUrl = (await loadLeagues().catch(() => [] as PriceLeague[])).find((l) => l.name === league)?.url;
      if (mine !== generation) return;
      prices.snapshot = { league, fetchedAt: Date.now(), values, units, categories: CATEGORIES.length - failures.length, trends, leagueUrl, pages };
      prices.error = failures.length ? `Incomplete prices for ${league}: ${failures.sort().join(", ")}` : "";
      localStorage.setItem(STORAGE_KEY, JSON.stringify(prices.snapshot));
      debugLog(`prices: ${Object.keys(values).length} prices of ${league} fetched (1 div = ${units.divine ? (units.divine / (units.exalted ?? 1)).toFixed(1) : "?"} ex)`);
    } catch (e) {
      if (mine !== generation) return;
      prices.error = String(e);
      debugLog(`prices: failed: ${e}`);
    } finally {
      if (mine === generation) {
        loading = null;
        loadingKey = null;
      }
    }
  })();
  return loading;
}

/** The item's page on poe.ninja, in the prices' league (undefined: no known page). */
export function ninjaUrl(name: string): string | undefined {
  const s = prices.snapshot;
  const page = s?.pages?.[name];
  return s?.leagueUrl && page ? `https://poe.ninja/poe2/economy/${s.leagueUrl}/${page}` : undefined;
}

/** "0.17 ex · 0.03 div": the price of an item (English name) in the chosen units, or "" (count: a stack). */
export function priceLabel(name: string, units: string[], count = 1): string {
  const s = prices.snapshot;
  const value = s?.values[name];
  if (!s || value === undefined || !Number.isFinite(value) || value <= 0 || !Number.isSafeInteger(count) || count <= 0) return "";
  return PRICE_UNITS.filter((u) => units.includes(u.id) && Number.isFinite(s.units[u.id]) && s.units[u.id]! > 0)
    .map((u) => `${formatPrice((value * count) / s.units[u.id]!)} ${u.short}`)
    .join(" · ");
}

export function formatPrice(v: number): string {
  if (v >= 100) return String(Math.round(v));
  if (v >= 10) return v.toFixed(1).replace(/\.0$/, "");
  if (v >= 1) return v.toFixed(2).replace(/\.?0+$/, "");
  return v.toPrecision(2).replace(/\.?0+$/, "");
}

/** "722 ex": an amount of the league's primary currency, in the first of the chosen units. */
export function valueLabel(value: number, units: string[]): string {
  const s = prices.snapshot;
  if (!Number.isFinite(value) || value <= 0) return "";
  const u = PRICE_UNITS.find((x) => units.includes(x.id) && Number.isFinite(s?.units[x.id]) && s!.units[x.id]! > 0);
  return s && u ? `${formatPrice(value / s.units[u.id]!)} ${u.short}` : "";
}
