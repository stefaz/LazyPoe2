import type { ParsedItem } from "./parser";
/** Official trade2 filter IDs were read from /api/trade2/data/filters. */
export function gemQuery(item:ParsedItem,status:string="securable"):object{
 const misc:Record<string,unknown>={corrupted:{option:item.corrupted?"true":"false"}};
 if(item.gem?.level!==undefined)misc.gem_level={min:item.gem.level,max:item.gem.level};
 if(item.gem?.supportSockets!==undefined)misc.gem_sockets={min:item.gem.supportSockets};
 return {query:{status:{option:status},type:item.baseType,stats:[{type:"and",filters:[]}],filters:{
  type_filters:{filters:{category:{option:"gem"},quality:{min:item.quality??0}}},misc_filters:{filters:misc},
 }},sort:{price:"asc"}};
}
export function canPriceCheck(item:ParsedItem):boolean{
 return !item.unidentified && (!!item.gem || ["Normal","Magic","Rare","Unique"].includes(item.rarity));
}
