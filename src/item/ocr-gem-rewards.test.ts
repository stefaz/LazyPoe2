import {it,expect} from "vitest";
import {matchNames,unpricedRewards,inList,type ScreenLine} from "./screen-read";
// Visible game names from Runeshape Combinations, also public game data.
// These are text-level regression inputs, not a claim that Windows OCR was executed.
const names=["Support: Healing Runes","Skill: Skyfall","Skill: Triskelion Cascade","Skill: Runic Reprieve","Skill: Leylines","Skill: Animus Exchange"];
const lines:ScreenLine[]=names.map((text,i)=>({text,x:300,y:80+i*47,width:220,height:20}));
it("does not price Skill/Support names as a homonymous rune or incomplete gem variant",()=>{
 const priced=matchNames(lines,["Healing Runes","Skyfall","Animus Exchange (Level 16)","Rune of Healing"]);
 expect(priced).toEqual([]);
 expect(unpricedRewards(lines,priced)).toHaveLength(6);
 expect(inList(unpricedRewards(lines,priced))).toHaveLength(6);
});
it("can retain an all-unquoted gem list without requiring one priced currency row",()=>{
 expect(matchNames(lines,names).map(m=>m.name)).toEqual(names);
});
it("does not use a tooltip level to assign a price to a different reward row",()=>{
 const tooltip={text:"Level: 16",x:580,y:236,width:100,height:20};
 expect(matchNames([...lines,tooltip],["Animus Exchange (Level 16)"])).toEqual([]);
});
