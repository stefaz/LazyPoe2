import {expect,it} from "vitest";
import {parseItem} from "./parser";
import {canPriceCheck,gemQuery} from "./gem-trade";
import {tradeSearch} from "./trade";
import {marketName} from "./market";
import data from "../data/mod-data.json";
import type {ModData} from "./possible-mods";
const gem=parseItem("Item Class: Skill Gems\nRarity: Gem\nRepulsion\n--------\nLevel: 13\nQuality: +5%\n--------\nSockets: G G G")!;
it("enables named gems and uses real gem filters instead of equipment rarity filters",()=>{
 expect(canPriceCheck(gem)).toBe(true);
 const query=gemQuery(gem) as any;
 expect(query.query.type).toBe("Repulsion");
 expect(query.query.filters.misc_filters.filters.gem_level).toEqual({min:13,max:13});
 expect(query.query.filters.misc_filters.filters.gem_sockets).toEqual({min:3});
 expect(query.query.filters.type_filters.filters.rarity).toBeUndefined();
 expect(query.query.filters.type_filters.filters.quality).toEqual({min:5});
 expect(tradeSearch(gem,data as unknown as ModData).query).toEqual(query);
});
it("routes Support Gems to item trade even if an economy name exists",()=>{
 const support={...gem,baseType:"Concussive Runes",gem:{kind:"support" as const,level:1}};
 expect(canPriceCheck(support)).toBe(true);
 expect(marketName(support,data as unknown as ModData,{"Concussive Runes":1})).toBeUndefined();
 expect((gemQuery(support) as any).query.type).toBe("Concussive Runes");
});
