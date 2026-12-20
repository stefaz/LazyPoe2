import type { ParsedItem } from "./parser";
export const SPECIALISED_CURRENCIES=["Blazing Flux","Chilling Flux","Crackling Flux","Void Flux","Architect's Orb","Crystallised Corruption","Core Destabiliser","Vaal Cultivation Orb","Vaal Siphoner","Yaomac's Orb of Sacrifice","Kopec's Orb of Sacrifice","Kamasa's Orb of Sacrifice","Yugul's Orb of Sacrifice","Mirror of Kalandra","Hinekora's Lock","Orb of Extraction"];
export interface SpecialResult { eligible:boolean|null;effect:string;limit:string;mayDestroy?:boolean;nextMirrored?:boolean;pendingKills?:boolean;foreseen?:boolean;removesOneModifier?:boolean;destroysInput?:boolean }
const armour=["Body Armour","Helmet","Gloves","Boots","TowerShield","Targe","CrestShield","Buckler","Focus"];
const weapons=["One Hand Sword","Two Hand Sword","One Hand Axe","Two Hand Axe","One Hand Mace","Two Hand Mace","Claw","Dagger","Spear","Flail","Warstaff","Talisman","Bow","Crossbow","TrapTool","Wand","Staff","Sceptre"];
const equipment=[...armour,...weapons,"Ring","Amulet","Belt","Quiver","LifeFlask","ManaFlask","UtilityFlask"];
export function specialisedPreview(item:ParsedItem,cls:string|undefined,name:string):SpecialResult|undefined{
 if(!SPECIALISED_CURRENCIES.includes(name))return;
 const no=(limit:string):SpecialResult=>({eligible:false,effect:"",limit});
 const limit="One selected currency per use. Random result, tier changes and weights are not predicted. Preview only; the copied item is not changed.";
 if(item.mirrored||item.sanctified)return no("This preview does not permit modifying a Mirrored or Sanctified item.");
 if(["Blazing Flux","Chilling Flux","Crackling Flux","Void Flux"].includes(name)){
  if(item.corrupted||!["Magic","Rare"].includes(item.rarity))return no("Resistance Flux requires an uncorrupted Magic or Rare item.");
  const target=name==="Blazing Flux"?"Fire":name==="Chilling Flux"?"Cold":name==="Crackling Flux"?"Lightning":"Chaos";
  const branches=item.mods.flatMap((mod,index)=>{
   if(!["prefix","suffix"].includes(mod.kind)||mod.qualifier?.includes("Fractured")||mod.lines.length!==1)return [];
   const found=/^\+\d+(?:\([^)]*\))?% to (Fire|Cold|Lightning) Resistance$/.exec(mod.lines[0]);
   return found && found[1]!==target ? [`Modifier ${index+1}: ${found[1]} Resistance → equivalent ${target} Resistance`] : [];
  });
  if(!branches.length)return {eligible:null,effect:`Transforms an eligible resistance modifier to ${target} Resistance.`,limit:"No simple eligible explicit elemental-resistance modifier was recognised. Hybrid, translated and special modifiers are not inferred from matching words."};
  return {eligible:null,effect:branches.join("\n"),limit:"One Flux per use. One eligible modifier is selected randomly. Exact equivalence, duplicate-group eligibility, output range and weights remain unestablished; numeric rolls are not copied blindly (Chaos can have different ranges)."};
 }
 if(name==="Architect's Orb"||name==="Crystallised Corruption"){
  if(!item.corrupted)return no("Requires a Corrupted target.");
  if(name==="Crystallised Corruption"?item.gem?.kind!=="skill":!cls||![...equipment,"Jewel"].includes(cls))return no("Wrong target: corrupted Skill Gem versus corrupted equipment/jewel.");
  return {eligible:true,mayDestroy:true,effect:"Possible branches: the target is modified unpredictably, or it is destroyed.",limit};
 }
 if(name==="Vaal Cultivation Orb"){
  if(item.rarity!=="Unique"||!cls||![...equipment,"Jewel"].includes(cls))return no("Requires a Unique equipment item or jewel.");
  return {eligible:null,effect:"A Corrupted Vaal Unique can replace up to two modifiers; other Uniques become a Corrupted Unique of the same item class.",limit:`${limit} Vaal-Unique culture identity is not present in the clipboard model; the applicable branch cannot be established.`};
 }
 if(name==="Vaal Siphoner"){
  if(!item.corrupted||item.rarity!=="Rare"||!cls||!["Ring","Amulet","Belt"].includes(cls))return no("Requires Corrupted Rare Jewellery.");
  return {eligible:null,pendingKills:true,effect:"Adds a kill-threshold stage. On completion a random modifier is downgraded and other numeric modifier values improve.",limit:`${limit} Existing Siphoner/kill progress is not established; no immediate removal or numeric upgrade is asserted.`};
 }
 if(name.endsWith("Orb of Sacrifice")){
  const targets=name.startsWith("Yaomac")?[...weapons,"Quiver"]:name.startsWith("Kopec")?armour:name.startsWith("Kamasa")?["Ring","Amulet","Belt"]:["Jewel"];
  if(!item.corrupted||item.rarity!=="Rare"||!cls||!targets.includes(cls))return no("Requires a Corrupted Rare item of this sacrifice currency's target class.");
  return {eligible:null,removesOneModifier:true,effect:"Upgrades an eligible Corruption Enchantment and removes one random modifier.",limit:`${limit} Enchantment identity, upgrade ceiling and removable-mod eligibility are not established; this is not an assertion that the copied item can use it.`};
 }
 if(name==="Mirror of Kalandra"){
  if(item.corrupted||item.rarity==="Unique"||!cls||!equipment.includes(cls))return no("Requires non-Unique, uncorrupted equipment.");
  return {eligible:true,nextMirrored:true,effect:"Creates a separate Mirrored copy; the original stays unchanged. The copy cannot use ordinary modification currencies.",limit:"One Mirror. Installed non-Socket-Bound augments are not copied. Copied socket markers do not establish retained Socket-Bound identities; a complete output item is not fabricated."};
 }
 if(name==="Hinekora's Lock"){
  if(item.corrupted)return no("An unmodifiable Corrupted item is not a supported Lock target.");
  return {eligible:null,foreseen:true,effect:"Enables an in-game preview of the next currency result; any modification removes that ability.",limit:"One Lock. The game-only future random result and existing Lock state are unavailable from this copy, so this app cannot reveal or calculate that result."};
 }
 if(name==="Orb of Extraction"){
  if(!cls||!equipment.includes(cls))return no("Requires equipment containing augments.");
  if(item.augmentSockets===0)return no("No Augment Socket on this item.");
  return {eligible:null,destroysInput:true,effect:"Destroys the equipment and returns only non-Socket-Bound installed augments.",limit:"One Extraction Orb. Installed identities/Socket-Bound state are not in the copied S markers, so no recoverable list or value is guessed."};
 }
 const base=item.name??item.baseType;
 if(!/^Soul Core of /.test(base))return no("Requires an identified Soul Core; other Augment types are not inferred to be Soul Cores.");
 return {eligible:true,mayDestroy:true,effect:"Possible branches: the Soul Core changes unpredictably, or is destroyed.",limit};
}
