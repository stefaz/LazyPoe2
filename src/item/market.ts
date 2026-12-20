// Currency, essences, fragments, soul cores, runes…: items bought and sold by name, priced on
// poe.ninja and traded on the trade site's exchange (the item search doesn't list them).
import type { ParsedItem } from "./parser";
import type { ModData } from "./possible-mods";

const EXCHANGE_SITE = "https://www.pathofexile.com/trade2/exchange/poe2";

/**
 * The name the item is traded by, when it is one of those (no modifiers, a name poe.ninja
 * or the exchange knows); undefined for equipment and anything else.
 */
export function marketName(item: ParsedItem, data: ModData, prices: Record<string, number> = {}): string | undefined {
  if(item.gem)return undefined; // Named gems use level/quality item searches, not currency exchange.
  if (item.mods.length || ["Magic", "Rare", "Unique"].includes(item.rarity)) return undefined;
  const names = [item.name, item.baseType].filter((n): n is string => !!n);
  return names.find((n) => n in prices || !!data.exchange?.[n]);
}

/** The exchange's sellers: Instant Buyout ones when the price check is set to it, else anyone online. */
const status = (saleType?: string) => (saleType === "securable" ? "securable" : "online");
/** What a buyer pays with on the exchange. */
const HAVE = ["exalted", "divine", "chaos"];

/** The trade site's exchange for an item, in a league, or undefined when it has no exchange id. */
export function exchangeUrl(name: string, data: ModData, league: string, saleType?: string): string | undefined {
  const id = data.exchange?.[name];
  if (!id) return undefined;
  const q = { exchange: { status: { option: status(saleType) }, have: HAVE, want: [id] } };
  return `${EXCHANGE_SITE}/${encodeURIComponent(league)}?q=${encodeURIComponent(JSON.stringify(q))}`;
}

/** The exchange request for an item's sellers, cheapest first (sent by the backend). */
export function exchangeQuery(id: string, saleType?: string): object {
  return { query: { status: { option: status(saleType) }, have: HAVE, want: [id] }, sort: { have: "asc" }, engine: "new" };
}

/** One seller's offer: `pay` of a currency for `get` of the item, `stock` of it in store. */
export interface Offer {
  id: string;
  /** For one item, in `currency`. */
  price: number;
  currency: string;
  pay: number;
  get: number;
  stock: number;
  seller: string;
  account: string;
  indexed: string;
  /** Only with the user's login: the ticket of the trade site's Travel to Hideout button. */
  hideoutToken?: string;
}

/** Sort the returned offers by unit cost in one common currency. Unknown rates stay last. */
export function sortOffers(offers: Offer[], rates: Record<string, number | undefined>): Offer[] {
  const cost = (o: Offer) => {
    const rate = rates[o.currency];
    return rate !== undefined && Number.isFinite(rate) && rate > 0 && Number.isFinite(o.price) && o.price > 0 ? o.price * rate : Infinity;
  };
  return [...offers].sort((a, b) => {
    const left = cost(a), right = cost(b);
    if (left !== right) return left < right ? -1 : 1;
    if (a.currency === b.currency && Number.isFinite(a.price) && a.price > 0 && Number.isFinite(b.price) && b.price > 0 && a.price !== b.price) return a.price < b.price ? -1 : 1;
    // Binary string comparison is independent of the machine's locale and API object order.
    const key = (o: Offer) => `${o.currency}\u0000${o.id}`;
    return key(a) < key(b) ? -1 : key(a) > key(b) ? 1 : 0;
  });
}

/** The offers of an exchange answer, in its order (cheapest first). */
export function exchangeOffers(answer: { result?: Record<string, any> | any[] }): Offer[] {
  const listings = Object.values(answer.result ?? {});
  return listings.flatMap((x: any) =>
    (x?.listing?.offers ?? []).map((o: any, i: number) => {
      const pay = Number(o?.exchange?.amount) || 0;
      const get = Number(o?.item?.amount) || 1;
      return {
        id: `${x.id}-${i}`,
        price: pay / get,
        currency: o?.exchange?.currency ?? "",
        pay,
        get,
        stock: Number(o?.item?.stock) || 0,
        seller: (x.listing?.account?.lastCharacterName ?? x.listing?.account?.name ?? "").replace(/#\d+$/, ""),
        account: x.listing?.account?.name ?? "",
        indexed: x.listing?.indexed ?? "",
        hideoutToken: x.listing?.hideout_token ?? o?.item?.hideout_token,
      } satisfies Offer;
    }),
  );
}
