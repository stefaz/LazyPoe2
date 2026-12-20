/** A securable-only search establishes the result mode. A whisper is not a sale-type flag. */
export function instantBuyoutFromSearch(serialisedQuery:string):true|undefined{
 try{
  const query=JSON.parse(serialisedQuery);
  return query?.query?.status?.option==="securable" ? true : undefined;
 }catch{return undefined;}
}
