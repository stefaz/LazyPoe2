import fs from 'node:fs/promises';
const get=async url=>{const r=await fetch(url,{signal:AbortSignal.timeout(20000)});if(!r.ok)throw Error(`${r.status} ${url}`);return r;};
const version=(await(await get('https://repoe-fork.github.io/poe2/version.txt')).text()).trim();
const bases=Object.values(await(await get('https://repoe-fork.github.io/poe2/base_items.min.json')).json());
const byName=new Map(bases.map(b=>[b.name,b]));
const recipes=[],unsupported=[];
const sources=['Verisium','Exceptional_Verisium','Revered_Starlit_Ore','Venerable_Starlit_Ore','Veridical_Starlit_Ore','Warding_Starlit_Ore'];
const clean=s=>s.replace(/<[^>]*>/g,'').replace(/&amp;/g,'&').replace(/&#0?39;|&apos;/g,"'").replace(/\s+/g,' ').trim();
const seen=new Set();
for(const page of sources){
 const source=`https://poe2db.tw/us/${page}`;
 const html=await(await get(source)).text();
 for(const block of html.split('<div class="col">')){
  const at=block.indexOf('Runeforging:'); if(at<0)continue;
  const before=block.slice(0,at),after=block.slice(at+'Runeforging:'.length).split('</div>')[0];
  const output=clean(before.match(/<a[^>]*class="whiteitem[^>]*>(.*?)<\/a>/s)?.[1]??'');
  const input=clean(after.match(/<a[^>]*class="whiteitem[^>]*>(.*?)<\/a>/s)?.[1]??'');
  const outputUnique=clean(before.match(/<a[^>]*class="UniqueItems[^>]*>(.*?)<\/a>/s)?.[1]??'');
  const inputUnique=clean(after.match(/<a[^>]*class="UniqueItems[^>]*>(.*?)<\/a>/s)?.[1]??'');
  const oreInput=!input ? clean(after.match(/^\s*<a[^>]*>(.*?)<\/a>/s)?.[1]??'') : '';
  const materials=[...after.matchAll(/<a\b[^>]*class="item_currency[^\"]*"[^>]*href="([^"]+)"[^>]*>(.*?)<\/a> <span class="itemQuantity">([\d,]+)<\/span>/gs)].map(x=>({name:clean(x[2]),count:Number(x[3].replaceAll(',',''))}));
  if(oreInput && /Starlit Ore$/.test(oreInput) && !materials.length)materials.push({name:oreInput,count:1});
  const base=byName.get(output);
  if((!base && !(oreInput && outputUnique))||(!input&&!oreInput)||!materials.length||materials.some(x=>!Number.isSafeInteger(x.count)||x.count<=0)){unsupported.push({source,input,output,reason:'No complete verified base/material match'});continue;}
  const recipe={input:input||oreInput,inputUnique,output:output||outputUnique,outputUnique,itemClass:base?.item_class??'',materials,source,oreInput:!!oreInput};
  const key=JSON.stringify({...recipe,source:''});if(seen.has(key))continue;seen.add(key);recipes.push(recipe);
 }
}
if(recipes.length<400)throw Error(`Only ${recipes.length} verified base transformations; review layout`);
await fs.writeFile('src/data/runeforging.json',JSON.stringify({version,source:'https://poe2db.tw/us/Verisium',recipes,unsupported}));
console.log(JSON.stringify({version,recipes:recipes.length,unique:recipes.filter(r=>r.inputUnique).length,ore:recipes.filter(r=>r.oreInput).length,unsupported:unsupported.length}));
