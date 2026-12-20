/** Values read from trade2/data/filters trade_filters.price, not currency-price display units. */
export const SEARCH_PRICE_CURRENCIES=["exalted_divine","exalted","chaos","divine","regal","vaal","alch","aug","transmute","annul","mirror"];
export const FETCH_BATCH_LIMIT=3;
export function hasListingPrice(value:any):boolean{
 const price=value?.listing?.price;
 return typeof price?.amount==="number" && Number.isFinite(price.amount) && price.amount>0 && typeof price.currency==="string" && !!price.currency.trim();
}
/** Sequential refill only, retaining the existing request ceiling and cancellation predicate. */
export async function fetchBoundedBatches(canContinue:()=>boolean,fetchBatch:()=>Promise<void>):Promise<number>{
 let count=0;
 while(count<FETCH_BATCH_LIMIT && canContinue()){await fetchBatch();count++;}
 return count;
}
export function withPriceCurrency(query:any,currency:string):object{
 if(!SEARCH_PRICE_CURRENCIES.includes(currency))return query;
 const filters=query.query?.filters??{};
 return {...query,query:{...query.query,filters:{...filters,trade_filters:{...filters.trade_filters,filters:{...filters.trade_filters?.filters,price:{option:currency}}}}}};
}
export function filterListingCurrencies<T>(listings:T[],excluded:readonly string[],currency:(listing:T)=>string):{kept:T[];hidden:number}{
 const deny=new Set(excluded);
 const kept=listings.filter(l=>!deny.has(currency(l)));
 return {kept,hidden:listings.length-kept.length};
}
