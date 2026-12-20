import { expect, it } from "vitest";
import { parseItem } from "./parser";
import gloves from "./fixtures/rare-gloves.txt?raw";
import { utilityData, utilityPreview, maximumQuality } from "./utility-crafting";
const item=parseItem(gloves)!;
it("covers both catalyst families with current explicit target rules",()=>{
  expect(utilityData.catalysts).toHaveLength(26);
  expect(utilityData.catalysts.filter(c=>c.refined)).toHaveLength(13);
  expect(utilityPreview(item,"Ring","Flesh Catalyst").eligible).toBe(true);
  expect(utilityPreview(item,"Jewel","Flesh Catalyst").eligible).toBe(false);
  expect(utilityPreview(item,"Jewel","Refined Flesh Catalyst").eligible).toBe(true);
  expect(utilityPreview(item,"Ring","Refined Flesh Catalyst").eligible).toBe(false);
});
it("replaces catalyst types instead of stacking them and respects explicit maximum quality",()=>{
  const ring={...item,quality:20,qualityType:"Attack Modifiers"};
  const change=utilityPreview(ring,"Ring","Flesh Catalyst");
  expect(change.replacesQuality).toBe(true);
  expect(change.qualityType).toBe("life");
  expect(utilityPreview({...item,quality:20,qualityType:"Life Modifiers"},"Ring","Flesh Catalyst").eligible).toBe(false);
  const breach={...item,quality:20,qualityType:"Life Modifiers",mods:[{...item.mods[0],lines:["+20% to Maximum Quality"]}]};
  expect(maximumQuality(breach)).toBe(40);
  expect(utilityPreview(breach,"Ring","Flesh Catalyst").eligible).toBe(true);
  expect(utilityPreview({...breach,corrupted:true},"Ring","Flesh Catalyst").eligible).toBe(false);
});
it("Ancient Infuser corrupts tablets and never pretends to add equipment sockets",()=>{
  expect(utilityPreview(item,"Gloves","Ancient Infuser").eligible).toBe(false);
  expect(utilityPreview(item,"TowerAugmentation","Ancient Infuser").effect).toContain("Corrupts");
  expect(utilityPreview({...item,corrupted:true},"TowerAugmentation","Ancient Infuser").eligible).toBe(false);
});
it("does not guess socket capacity or installed contents from clipboard S markers",()=>{
  const socket=utilityPreview(item,"Gloves","Artificer's Orb");
  expect(socket.eligible).toBeNull();
  expect(socket.nextSockets).toBeUndefined();
  expect(utilityPreview(item,"Ring","Artificer's Orb").eligible).toBe(false);
  expect(utilityPreview({...item,corrupted:true},"Gloves","Artificer's Orb").eligible).toBe(false);
});
it("shows target-specific augment effects without silently activating Bonded effects",()=>{
  const iron=utilityPreview(item,"Bow","Iron Rune");
  expect(iron.effect).toContain("Physical");
  expect(iron.effect).not.toContain("Socketed");
  expect(iron.eligible).toBeNull();
  expect(utilityPreview(item,"Wand","Iron Rune").effect).toContain("40% increased Spell Damage");
  expect(utilityPreview(item,"Staff","Iron Rune").effect).toContain("40% increased Spell Damage");
  expect(utilityPreview({...item,augmentSockets:0},"Bow","Iron Rune").eligible).toBe(false);
  expect(utilityPreview(item,"Ring","Iron Rune").eligible).toBe(false);
});
it("projects socket addition and insertion from explicit simulation state without changing the input",()=>{
  const original=JSON.stringify(item);
  expect(utilityPreview(item,"Gloves","Artificer's Orb",{socketLimit:2}).nextSockets).toBe(2);
  expect(utilityPreview(item,"Gloves","Artificer's Orb",{socketLimit:1}).eligible).toBe(false);
  const inserted=utilityPreview(item,"Bow","Iron Rune",{emptySockets:1,augmentRestrictionsChecked:true});
  expect(inserted.eligible).toBe(true);
  expect(inserted.consumedEmptySocket).toBe(true);
  expect(utilityPreview(item,"Bow","Iron Rune",{emptySockets:0,augmentRestrictionsChecked:true}).eligible).toBe(false);
  expect(utilityPreview(item,"Bow","Iron Rune",{emptySockets:2,augmentRestrictionsChecked:true}).eligible).toBe(false);
  expect(JSON.stringify(item)).toBe(original);
});
it("All Equipment never accepts unknown or non-equipment classes",()=>{
  const augment=utilityData.augments.find(a=>a.effects.some(e=>!e.bonded && e.text.startsWith("All Equipment: ")))!;
  expect(augment).toBeDefined();
  for(const cls of [undefined,"Unknown","Map","TowerAugmentation","Jewel","Skill Gem"]){
    expect(utilityPreview(item,cls,augment.name,{emptySockets:1,augmentRestrictionsChecked:true}).eligible).toBe(false);
  }
});
it("validates empty sockets even when the copied socket count is unknown",()=>{
  const unknown={...item,augmentSockets:undefined};
  for(const emptySockets of [NaN,Infinity,-Infinity,0,-1,0.5]){
    expect(utilityPreview(unknown,"Bow","Iron Rune",{emptySockets,augmentRestrictionsChecked:true}).eligible).toBe(false);
  }
  expect(utilityPreview(unknown,"Bow","Iron Rune",{emptySockets:1,augmentRestrictionsChecked:true}).eligible).toBe(true);
});
it("permits augment insertion on otherwise immutable equipment, without permitting ordinary currency",()=>{
  for(const state of [{corrupted:true},{mirrored:true},{sanctified:true}]){
    const target={...item,...state};
    expect(utilityPreview(target,"Bow","Iron Rune",{emptySockets:1,augmentRestrictionsChecked:true}).eligible).toBe(true);
    expect(utilityPreview(target,"Bow","Artificer's Orb",{socketLimit:2}).eligible).toBe(false);
  }
});
