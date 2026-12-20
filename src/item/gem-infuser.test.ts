import { expect,it } from "vitest";
import { parseItem } from "./parser";
import { utilityPreview } from "./utility-crafting";
import gloves from "./fixtures/rare-gloves.txt?raw";
// Public copy format: https://github.com/Kvan7/Exiled-Exchange-2/issues/836
const copy=`Item Class: Skill Gems\nRarity: Gem\nCast on Critical\n--------\nLevel: 19\nQuality: +18% (augmented)\n--------\nSockets: G G\n--------\nPlace one or more Skill Gems into this Meta Gem's sockets in the Skills Panel.`;
it("models Skill Gem level, quality and support sockets independently of equipment sockets",()=>{
  const gem=parseItem(copy)!;
  expect(gem.gem).toEqual({kind:"skill",level:19,supportSockets:2});
  expect(gem.augmentSockets).toBeUndefined();
  expect(parseItem(copy.replace("Item Class: Skill Gems\n",""))!.gem?.supportSockets).toBe(2);
  expect(utilityPreview(gem,undefined,"Perfect Jeweller's Orb").nextSockets).toBe(5);
  expect(utilityPreview(gem,undefined,"Greater Jeweller's Orb").nextSockets).toBe(4);
  expect(utilityPreview(gem,undefined,"Lesser Jeweller's Orb").nextSockets).toBe(3);
  expect(utilityPreview({...gem,gem:{kind:"skill",supportSockets:3}},undefined,"Lesser Jeweller's Orb").eligible).toBe(false);
});
it("Prism adds five quality clamped to twenty, rejecting supports and corruption",()=>{
  const gem=parseItem(copy)!;
  expect(utilityPreview(gem,undefined,"Gemcutter's Prism").nextQuality).toBe(20);
  expect(utilityPreview({...gem,quality:0},undefined,"Gemcutter's Prism").nextQuality).toBe(5);
  expect(utilityPreview({...gem,quality:20},undefined,"Gemcutter's Prism").eligible).toBe(false);
  expect(utilityPreview({...gem,corrupted:true},undefined,"Perfect Jeweller's Orb").eligible).toBe(false);
  expect(utilityPreview({...gem,gem:{kind:"support"}},undefined,"Gemcutter's Prism").eligible).toBe(false);
  expect(utilityPreview({...gem,gem:undefined},undefined,"Gemcutter's Prism").eligible).toBe(false);
});
it("Infusers enforce class, maximum starting quality and the extra-ten ceiling without weights",()=>{
  const item=parseItem(gloves)!;
  expect(utilityPreview({...item,quality:19},"Gloves","Vaal Armourer's Infuser").eligible).toBe(false);
  const result=utilityPreview(item,"Gloves","Vaal Armourer's Infuser");
  expect(result.qualityRange).toEqual([21,30]);
  expect(result.mayCorrupt).toBe(true);
  expect(result.limit).toContain("probabilities are not asserted");
  expect(utilityPreview({...item,quality:30},"Gloves","Vaal Armourer's Infuser").eligible).toBe(false);
  expect(utilityPreview({...item,corrupted:true},"Gloves","Vaal Armourer's Infuser").eligible).toBe(false);
  expect(utilityPreview(item,"Wand","Vaal Armourer's Infuser").eligible).toBe(false);
  expect(utilityPreview(item,"Wand","Vaal Arcanist's Infuser").eligible).toBe(true);
  expect(utilityPreview(item,"Bow","Vaal Blacksmith's Infuser").eligible).toBe(true);
  expect(utilityPreview(item,"Ring","Vaal Catalysing Infuser").eligible).toBe(true);
  expect(utilityPreview({...item,mods:[{...item.mods[0],lines:["+20% to Maximum Quality"]}]},"Ring","Vaal Catalysing Infuser").eligible).toBe(false);
});
