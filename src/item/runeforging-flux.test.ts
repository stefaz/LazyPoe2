import {it,expect} from "vitest";
import {parseItem} from "./parser";
import {utilityPreview} from "./utility-crafting";
import {materialsValue} from "./crafting-cost";
import gloves from "./fixtures/rare-gloves.txt?raw";
const item=parseItem(gloves)!;
it("parses granted skill levels and projects Perfect Flux without changing the copy",()=>{
 const copy=gloves.replace("Item Level: 71","Item Level: 71\n--------\nGrants Skill: Level 17 Fireball");
 const target=parseItem(copy)!;
 expect(target.grantedSkillLevels).toEqual([{name:"Fireball",level:17}]);
 expect(utilityPreview(target,"Wand","Perfect Flux").nextGrantedSkills).toEqual([{name:"Fireball",level:20}]);
 expect(target.grantedSkillLevels![0].level).toBe(17);
 expect(utilityPreview({...target,corrupted:true},"Wand","Perfect Flux").eligible).toBe(false);
 expect(utilityPreview({...target,grantedSkillLevels:[{name:"Fireball",level:20}]},"Wand","Perfect Flux").eligible).toBe(false);
 expect(utilityPreview({...target,gem:{kind:"skill"}},undefined,"Perfect Flux").eligible).toBe(false);
});
it("quotes a verified base recipe and distinguishes bench assumption from observed item state",()=>{
 const target={...item,baseType:"Rusted Cuirass"};
 const preview=utilityPreview(target,"Body Armour","Verisium Runeforging");
 expect(preview.outputBase).toBe("Runeforged Rusted Cuirass");
 expect(preview.materials).toEqual([{name:"Verisium",count:20}]);
 expect(preview.eligible).toBeNull();
 expect(utilityPreview(target,"Body Armour","Verisium Runeforging",{benchUnlocked:true}).eligible).toBe(true);
 expect(utilityPreview(target,"Ring","Verisium Runeforging",{benchUnlocked:true}).eligible).toBe(false);
 expect(utilityPreview({...target,corrupted:true},"Body Armour","Verisium Runeforging").eligible).toBe(false);
 expect(utilityPreview({...target,rarity:"Unique"},"Body Armour","Verisium Runeforging").eligible).toBeNull();
 expect(utilityPreview(item,"Gloves","Verisium Runeforging",{},"Unknown base").eligible).toBeNull();
});
it("matches Unique identity and quotes all recipe materials, never treating a missing price as zero",()=>{
 const unique={...item,name:"Agnar",baseType:"Vampiric Longsword",rarity:"Unique"};
 const out=utilityPreview(unique,"Two Hand Sword","Verisium Runeforging",{benchUnlocked:true});
 expect(out.outputBase).toBe("Runemastered Vampiric Longsword");
 expect(out.materials).toEqual([{name:"Verisium",count:4000},{name:"Exceptional Verisium",count:30},{name:"Olroth's Crest of the Sun",count:1}]);
 expect(materialsValue(out.materials!,{Verisium:1,"Exceptional Verisium":10,"Olroth's Crest of the Sun":100})).toBe(4400);
 expect(materialsValue(out.materials!,{Verisium:1})).toBeUndefined();
 for(const invalid of [0,-1,NaN,Infinity]) expect(materialsValue([{name:"Verisium",count:1}],{Verisium:invalid})).toBeUndefined();
 for(const count of [0,-1,1.5,Infinity]) expect(materialsValue([{name:"Verisium",count}],{Verisium:1})).toBeUndefined();
 const ore=utilityPreview({...item,baseType:"Revered Starlit Ore"},undefined,"Verisium Runeforging",{benchUnlocked:true});
 expect(ore.outputBase).toBe("The Unleashed");
 expect(ore.materials).toEqual([{name:"Revered Starlit Ore",count:1}]);
});
it("identifies Kalguuran gems from extracted tags and upgrades only eligible levels",()=>{
 const gem=parseItem("Item Class: Skill Gems\nRarity: Gem\nRepulsion\n--------\nLevel: 12\nQuality: +5%\n--------\nSockets: G G")!;
 expect(gem.gem?.kalguuran).toBe(true);
 expect(utilityPreview(gem,undefined,"Thaumaturgic Flux (Level 13)").nextGrantedSkills).toEqual([{name:"Repulsion",level:13}]);
 expect(utilityPreview(gem,undefined,"Thaumaturgic Flux (Level 12)").eligible).toBe(false);
 expect(utilityPreview({...gem,corrupted:true},undefined,"Thaumaturgic Flux (Level 13)").eligible).toBe(false);
 expect(utilityPreview({...gem,gem:{kind:"skill",level:12}},undefined,"Thaumaturgic Flux (Level 13)").eligible).toBe(false);
});
