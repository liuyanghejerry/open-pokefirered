// Array-backed records retain numeric runtime IDs, while authoring uses stable names.
export function recordIdentity(table,value,fallback){
 const field=table==='trainers'?'id':['species','moves','items'].includes(table)?'name':null;
 return field&&typeof value?.[field]==='string'?value[field]:fallback;
}
