// Content comes from JSON snapshots. Object key order is not an edit; arrays,
// missing fields, null, and primitive types remain significant conflict guards.
export function sameContent(a,b){
 if(a===b)return true;
 if(a===null||b===null||typeof a!=='object'||typeof b!=='object')return false;
 if(Array.isArray(a)!==Array.isArray(b))return false;
 const keys=Object.keys(a);
 return keys.length===Object.keys(b).length&&keys.every(k=>Object.hasOwn(b,k)&&sameContent(a[k],b[k]));
}
