import {it,expect} from "vitest";
import {instantBuyoutFromSearch} from "./listing-sale-type";
it("marks every result of an Instant Buyout search regardless of whisper availability",()=>{
 const query=JSON.stringify({query:{status:{option:"securable"}}});
 expect(instantBuyoutFromSearch(query)).toBe(true);
});
it("does not turn missing whispers or missing search context into an Instant claim",()=>{
 expect(instantBuyoutFromSearch(JSON.stringify({query:{status:{option:"online"}}}))).toBeUndefined();
 expect(instantBuyoutFromSearch(JSON.stringify({query:{status:{option:"any"}}}))).toBeUndefined();
 expect(instantBuyoutFromSearch("{}")).toBeUndefined();
 expect(instantBuyoutFromSearch("bad json")).toBeUndefined();
});
