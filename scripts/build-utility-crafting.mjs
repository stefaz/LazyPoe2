// Public data only. No account, game process or settings access.
import fs from "node:fs/promises";
const baseUrl = "https://repoe-fork.github.io/poe2";
const get = async url => { const r = await fetch(url, { signal: AbortSignal.timeout(20000) }); if (!r.ok) throw Error(`${r.status} ${url}`); return r; };
const version = await (await get(`${baseUrl}/version.txt`)).text();
const bases = await (await get(`${baseUrl}/base_items.min.json`)).json();
const clean = s => s.replace(/\[(?:[^\]|]*\|)?([^\]]*)\]/g, "$1").replace(/<[^>]*>/g, "").replace(/&amp;/g, "&").replace(/&#0?39;|&apos;/g, "'").replace(/&nbsp;?/g," ").replace(/\s+/g," ").trim();
const catalysts = Object.values(bases).filter(b => b.release_state === "released" && /Catalyst$/.test(b.name ?? "") && b.properties?.description).map(b => ({name:b.name, effect:clean(b.properties.description), refined:b.tags.includes("jewel_catalyst"), tag:b.tags.find(t=>t.endsWith("_catalyst") && t!=="jewel_catalyst")?.replace(/_catalyst$/,"")}));
if(catalysts.length!==26 || catalysts.some(c=>!c.tag)) throw Error("Catalyst schema/count changed; review current data");
const names = new Map(Object.values(bases).filter(b=>b.release_state==="released" && b.item_class==="SoulCore").map(b=>[b.name,b]));
const augments=[];
const queue=[...names.values()];
async function worker(){
  while(queue.length){
    const b=queue.shift(); const source=`https://poe2db.tw/us/${b.name.replaceAll(" ","_").replaceAll("'","")}`;
    try{
      const html=await (await get(source)).text();
      const effects=[...html.matchAll(/<div class="(implicitMod|bondedMod)">(.*?)<\/div>/gs)].map(m=>({bonded:m[1]==="bondedMod",text:clean(m[2])})).filter(x=>x.text.includes(": "));
      augments.push({name:b.name, directions:clean(b.properties?.description??""), effects, source, limitation:effects.length?undefined:"No target-specific effect parsed; preview unavailable."});
    }catch(e){augments.push({name:b.name,effects:[],source,limitation:String(e)});}
  }
}
await Promise.all([worker(),worker(),worker()]);
augments.sort((a,b)=>a.name<b.name?-1:1);
const data={version:version.trim(),source:baseUrl,generatedAt:new Date().toISOString(),catalysts,augments};
await fs.writeFile("src/data/utility-crafting.json",JSON.stringify(data));
console.log(JSON.stringify({version:data.version,catalysts:catalysts.length,augments:augments.length,withoutEffects:augments.filter(a=>!a.effects.length).map(a=>a.name)}));
