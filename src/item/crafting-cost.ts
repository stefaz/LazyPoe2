/** Sum a complete material recipe in one common price basis; unknown is never zero. */
export function materialsValue(materials:{name:string;count:number}[],values:Record<string,number>|undefined):number|undefined{
 if(!values||!materials.length)return;
 let total=0;
 for(const m of materials){
  const value=values[m.name];
  if(!Number.isSafeInteger(m.count)||m.count<=0||value===undefined||!Number.isFinite(value)||value<=0)return;
  total+=m.count*value;
 }
 return Number.isFinite(total)?total:undefined;
}
