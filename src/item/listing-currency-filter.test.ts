import {it,expect} from "vitest";
import {withPriceCurrency,filterListingCurrencies,fetchBoundedBatches,hasListingPrice} from "./listing-currency-filter";
it("does not present missing or invalid listing prices as zero",()=>{
 for(const row of [{},{listing:{}},{listing:{price:{amount:0,currency:"chaos"}}},{listing:{price:{amount:NaN,currency:"chaos"}}}])expect(hasListingPrice(row)).toBe(false);
 expect(hasListingPrice({listing:{price:{amount:1,currency:"chaos"}}})).toBe(true);
});
it("uses the verified server price option without removing stats or other filters",()=>{
 const q={query:{stats:[{type:"and",filters:[]}],filters:{misc_filters:{filters:{corrupted:{option:"false"}}}}},sort:{price:"asc"}};
 const result=withPriceCurrency(q,"exalted_divine") as any;
 expect(result.query.filters.trade_filters.filters.price.option).toBe("exalted_divine");
 expect(result.query.filters.misc_filters).toEqual(q.query.filters.misc_filters);
 expect((q.query.filters as any).trade_filters).toBeUndefined();
 expect(withPriceCurrency(q,"chance")).toBe(q); // Not advertised by the public server price filter.
});
it("excludes the requested payment currency, counts hidden listings and preserves server order",()=>{
 const rows=[{id:1,currency:"chance"},{id:2,currency:"divine"},{id:3,currency:"exalted"},{id:4,currency:"chance"}];
 const result=filterListingCurrencies(rows,["chance"],x=>x.currency);
 expect(result.kept.map(x=>x.id)).toEqual([2,3]);
 expect(result.hidden).toBe(2);
 expect(rows).toHaveLength(4);
});
it("stops after three sequential batches even when every listing is excluded",async()=>{
 let calls=0,kept=0,hidden=0;
 await fetchBoundedBatches(()=>kept<10,async()=>{
  calls++;
  const r=filterListingCurrencies(Array.from({length:10},()=>({currency:"chance"})),["chance"],x=>x.currency);
  kept+=r.kept.length;hidden+=r.hidden;
 });
 expect(calls).toBe(3);expect(kept).toBe(0);expect(hidden).toBe(30);
});
it("does not fetch after a newer item cancels the result set or when enough results exist",async()=>{
 let current=true,calls=0;
 await fetchBoundedBatches(()=>current,async()=>{calls++;current=false;});
 expect(calls).toBe(1);
 expect(await fetchBoundedBatches(()=>false,async()=>{throw Error("must not fetch");})).toBe(0);
});
