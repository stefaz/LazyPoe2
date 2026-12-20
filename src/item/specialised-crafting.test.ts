import {it,expect} from "vitest";
import {parseItem} from "./parser";
import gloves from "./fixtures/rare-gloves.txt?raw";
import {specialisedPreview} from "./specialised-crafting";
const item=parseItem(gloves)!;
it("models Flux resistance-type branches without assuming Chaos keeps the same numeric roll",()=>{
 const preview=specialisedPreview(item,"Gloves","Void Flux")!;
 expect(preview.effect).toContain("Fire Resistance → equivalent Chaos Resistance");
 expect(preview.effect).not.toContain("24% to Chaos");
 expect(preview.eligible).toBeNull();
 expect(specialisedPreview(item,"Gloves","Blazing Flux")!.effect).not.toContain("Fire Resistance → equivalent Fire");
 expect(specialisedPreview({...item,corrupted:true},"Gloves","Void Flux")!.eligible).toBe(false);
 expect(specialisedPreview({...item,rarity:"Unique"},"Gloves","Void Flux")!.eligible).toBe(false);
});
it("branches corrupted item and gem corruption with explicit destruction risk",()=>{
 expect(specialisedPreview(item,"Gloves","Architect's Orb")!.eligible).toBe(false);
 const original=JSON.stringify(item);
 expect(specialisedPreview({...item,corrupted:true},"Gloves","Architect's Orb")!.mayDestroy).toBe(true);
 expect(specialisedPreview({...item,corrupted:true},"Map","Architect's Orb")!.eligible).toBe(false);
 expect(specialisedPreview({...item,corrupted:true,gem:{kind:"skill"}},undefined,"Crystallised Corruption")!.mayDestroy).toBe(true);
 expect(specialisedPreview({...item,corrupted:true,gem:{kind:"support"}},undefined,"Crystallised Corruption")!.eligible).toBe(false);
 expect(JSON.stringify(item)).toBe(original);
});
it("models Mirror flags and immutable/corrupted/unique restrictions without copying unknown augments",()=>{
 expect(specialisedPreview(item,"Gloves","Mirror of Kalandra")!.nextMirrored).toBe(true);
 for(const state of [{corrupted:true},{mirrored:true},{sanctified:true},{rarity:"Unique"}])expect(specialisedPreview({...item,...state},"Gloves","Mirror of Kalandra")!.eligible).toBe(false);
});
it("keeps Siphoner kill completion separate from immediate modifier changes",()=>{
 const result=specialisedPreview({...item,corrupted:true},"Ring","Vaal Siphoner")!;
 expect(result.pendingKills).toBe(true);
 expect(result.eligible).toBeNull();
 expect(result.removesOneModifier).toBeUndefined();
 expect(specialisedPreview(item,"Ring","Vaal Siphoner")!.eligible).toBe(false);
});
it("checks sacrifice target and corruption without asserting a missing enchantment",()=>{
 expect(specialisedPreview({...item,corrupted:true},"Gloves","Kopec's Orb of Sacrifice")!.removesOneModifier).toBe(true);
 expect(specialisedPreview({...item,corrupted:true},"Gloves","Kopec's Orb of Sacrifice")!.eligible).toBeNull();
 expect(specialisedPreview({...item,corrupted:true},"Ring","Kopec's Orb of Sacrifice")!.eligible).toBe(false);
});
it("represents extraction destruction but never invents the recovered augment inventory",()=>{
 expect(specialisedPreview(item,"Gloves","Orb of Extraction")!.destroysInput).toBe(true);
 expect(specialisedPreview(item,"Gloves","Orb of Extraction")!.eligible).toBeNull();
 expect(specialisedPreview({...item,augmentSockets:0},"Gloves","Orb of Extraction")!.eligible).toBe(false);
 expect(specialisedPreview(item,"Map","Orb of Extraction")!.eligible).toBe(false);
});
it("keeps Lock prediction unavailable and refuses to treat a Rune as a Soul Core",()=>{
 expect(specialisedPreview(item,"Gloves","Hinekora's Lock")!.foreseen).toBe(true);
 expect(specialisedPreview({...item,name:undefined,baseType:"Iron Rune"},"SoulCore","Core Destabiliser")!.eligible).toBe(false);
 expect(specialisedPreview({...item,name:undefined,baseType:"Soul Core of Opiloti"},"SoulCore","Core Destabiliser")!.mayDestroy).toBe(true);
});
