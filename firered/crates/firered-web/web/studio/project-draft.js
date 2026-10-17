// Keep small existing drafts compatible; large audio drafts use IndexedDB.
const KEY='firered.studio.draft.v1.project.content';
let chain=Promise.resolve(),pendingWrites=0;
globalThis.addEventListener?.('beforeunload',event=>{if(pendingWrites){event.preventDefault();event.returnValue='';}});
// Only loading an editable snapshot establishes its write baseline.
// Catalogs, exports and AI context reads must use observe:false.
const observed=new Map();
function locked(key,run){
 if(!globalThis.navigator?.locks?.request)return Promise.reject(Error('当前浏览器不支持草稿并发保护，请导出当前修改并使用支持 Web Locks 的浏览器'));
 return navigator.locks.request('firered-studio-draft:'+key,run);
}
function transaction(mode,operation){return new Promise((resolve,reject)=>{
 const request=indexedDB.open('firered-studio-drafts',1);
 request.onupgradeneeded=()=>request.result.createObjectStore('drafts');
 request.onerror=()=>reject(request.error);
 request.onsuccess=()=>{const db=request.result,tx=db.transaction('drafts',mode);let result;
  try{const req=operation(tx.objectStore('drafts'));req.onsuccess=()=>result=req.result;}catch(e){db.close();reject(e);return;}
  tx.oncomplete=()=>{db.close();resolve(result);};tx.onerror=tx.onabort=()=>{db.close();reject(tx.error||Error('草稿存储失败'));};
 };
});}
function writeDraft(key,value){
 const snapshot=structuredClone(value);pendingWrites++;
 const next=chain.then(()=>locked(key,async()=>{
  const current=localStorage.getItem(key);
  if(current!==(observed.get(key)??null))throw Error('另一个页面已修改此草稿；当前修改仍在本页，请先导出，再重新载入。未覆盖其他页面的草稿');
  const old=JSON.parse(current||'null'),oldPayload=old?.indexed?(old.storage_key||key):null;
  const cleanup=async()=>{if(oldPayload)try{await transaction('readwrite',s=>s.delete(oldPayload));}catch{/* An unreachable old payload may be reclaimed later. */}};
  if(!snapshot){localStorage.removeItem(key);observed.set(key,null);await cleanup();return;}
  const text=JSON.stringify(snapshot);
  if(current===text||(oldPayload&&JSON.stringify(await transaction('readonly',s=>s.get(oldPayload)))===text))return;
  if(text.length<1000000){try{localStorage.setItem(key,text);observed.set(key,text);await cleanup();return;}catch{}}
  // A unique marker also detects changes between two large IndexedDB drafts.
  const version=crypto.randomUUID(),payload=key+'.payload.'+version;
  const marker=JSON.stringify({indexed:true,version,storage_key:payload});
  await transaction('readwrite',s=>s.put(snapshot,payload));
  try{localStorage.setItem(key,marker);}catch(e){try{await transaction('readwrite',s=>s.delete(payload));}catch{}throw e;}
  observed.set(key,marker);await cleanup();
 }));
 const settled=next.finally(()=>pendingWrites--);chain=settled.catch(()=>{});return settled;
}
async function readDraft(key,{observe=true,checkVersion=false}={}){
 await chain;
 return locked(key,async()=>{
  const marker=localStorage.getItem(key);
  if(checkVersion&&observed.has(key)&&observed.get(key)!==marker)throw Error('另一个页面已修改此草稿，请先导出当前修改并重新载入');
  const stored=JSON.parse(marker||'null');
  const value=stored?.indexed?await transaction('readonly',s=>s.get(stored.storage_key||key)):stored;
  if(stored?.indexed&&value===undefined)throw Error('草稿索引对应的数据缺失；原索引已保留，请先备份浏览器数据');
  if(observe)observed.set(key,marker);return value;
 });
}

// History stays in browser storage; only value/revision belong in API requests.
export function projectHistory(draft){
 const valid=v=>v&&typeof v==='object'&&Array.isArray(v.operations);
 if(!valid(draft?.value))throw Error('创作草稿结构无效');
 if(!draft.history)return {undo:[],redo:[]}; // Legacy drafts remain readable.
 const {undo,redo}=draft.history;
 if(!Array.isArray(undo)||!Array.isArray(redo)||!undo.every(valid)||!redo.every(valid))throw Error('创作撤销历史结构无效');
 return structuredClone({undo:undo.slice(-60),redo:redo.slice(-60)});
}
export function projectDraftChange(previous,value,revision){
 const history=previous?projectHistory(previous):{undo:[],redo:[]};
 if(previous&&previous.revision!==revision)throw Error('项目草稿版本已变化');
 history.undo.push(structuredClone(previous?.value||{operations:[]}));
 history.undo=history.undo.slice(-60);history.redo=[];
 return {value:structuredClone(value),revision,history};
}

export const writeProjectDraft=value=>writeDraft(KEY,value);
export const readProjectDraft=options=>readDraft(KEY,options);
const PIXEL_KEY='firered.studio.pixel.v1.';
// A tab-local journal survives refresh while Web Locks / IndexedDB writes wait.
// Its base marker is checked on recovery, so another tab is never overwritten.
const PIXEL_JOURNAL='firered.studio.pixel.pending.';
export function writePixelDraft(id,value){
 const key=PIXEL_KEY+id,journal=PIXEL_JOURNAL+id,token=crypto.randomUUID();
 const previous=JSON.parse(sessionStorage.getItem(journal)||'null');
 const entry={token,base:previous?.base??observed.get(key)??null,value:structuredClone(value)};
 try{sessionStorage.setItem(journal,JSON.stringify(entry));}catch{
  // Large histories still use IndexedDB; pendingWrites guards page departure.
  sessionStorage.removeItem(journal);return writeDraft(key,value);
 }
 return writeDraft(key,value).then(()=>{
  const latest=JSON.parse(sessionStorage.getItem(journal)||'null');
  if(latest?.token===token)sessionStorage.removeItem(journal);
  else if(latest){latest.base=observed.get(key)??null;sessionStorage.setItem(journal,JSON.stringify(latest));}
 });
}
async function recoverPixelDraft(id){
 await chain;
 const journal=PIXEL_JOURNAL+id,raw=sessionStorage.getItem(journal);if(!raw)return;
 const entry=JSON.parse(raw),key=PIXEL_KEY+id,current=localStorage.getItem(key);
 if(current!==entry.base){
  if(entry.value){const backup=key+'.conflict.'+Date.now()+'-'+crypto.randomUUID();await writeDraft(backup,{...entry.value,archived_at:new Date().toISOString(),recovery_reason:'刷新前修改与另一页面的新版本冲突'});}
  if(sessionStorage.getItem(journal)===raw)sessionStorage.removeItem(journal);return;
 }
 observed.set(key,current);
 await writeDraft(key,entry.value);
 if(sessionStorage.getItem(journal)===raw)sessionStorage.removeItem(journal);
}
export async function readPixelDraft(id,options){await recoverPixelDraft(id);return readDraft(PIXEL_KEY+id,options);}
export async function pixelDrafts(){
 await chain;
 const ids=new Set(Object.keys(localStorage).filter(k=>k.startsWith(PIXEL_KEY)&&!k.slice(PIXEL_KEY.length).includes('.conflict')).map(k=>k.slice(PIXEL_KEY.length)));
 for(const key of Object.keys(sessionStorage))if(key.startsWith(PIXEL_JOURNAL)&&!key.slice(PIXEL_JOURNAL.length).includes('.conflict'))ids.add(key.slice(PIXEL_JOURNAL.length));
 const values=[];for(const id of ids)values.push(await readPixelDraft(id,{observe:false}));return values.filter(Boolean);
}
export async function pixelBackups(){
 await chain;
 const keys=Object.keys(localStorage).filter(k=>k.startsWith(PIXEL_KEY)&&k.slice(PIXEL_KEY.length).includes('.conflict'));
 return (await Promise.all(keys.map(async key=>({id:key.slice(PIXEL_KEY.length),draft:await readDraft(key,{observe:false})})))).filter(row=>row.draft);
}
export async function archivePixelDraft(id,draft){
 const key=id+'.conflict.'+Date.now()+'-'+crypto.randomUUID();
 await writePixelDraft(key,{...draft,archived_at:new Date().toISOString()});return key;
}
export function pixelHistory(draft){
 const valid=v=>v&&v.id===draft.value.id&&['tiles','metatiles','prefabs','sprites','palette'].every(k=>Array.isArray(v[k]));
 if(!valid(draft.value))throw Error('像素草稿结构无效');
 const h=draft.history||{undo:[],redo:[]};
 if(!Array.isArray(h.undo)||!Array.isArray(h.redo)||!h.undo.every(valid)||!h.redo.every(valid))throw Error('像素撤销历史结构无效');
 return structuredClone({undo:h.undo.slice(-80),redo:h.redo.slice(-80)});
}
export function pixelDraftChange(previous,before,value,revision){
 const history=previous?pixelHistory(previous):{undo:[],redo:[]};
 if(previous&&previous.revision!==revision)throw Error('素材草稿版本已变化');
 history.undo.push(structuredClone(before));history.undo=history.undo.slice(-80);history.redo=[];
 return {value:structuredClone(value),revision,history,view:previous?.view};
}

export const readEditorDraft=(key,options)=>readDraft(key,options);
export const writeEditorDraft=(key,value)=>writeDraft(key,value);
export function recordHistory(draft){
 const h=draft.history||{undo:[],redo:[]};
 if(!Array.isArray(h.undo)||!Array.isArray(h.redo)||[...h.undo,...h.redo].some(v=>v===undefined||v===null))throw Error('编辑撤销历史结构无效');
 return structuredClone({undo:h.undo.slice(-60),redo:h.redo.slice(-60)});
}
export function recordDraftChange(previous,before,value,revision){
 const history=previous?recordHistory(previous):{undo:[],redo:[]};
 if(previous&&previous.revision!==revision)throw Error('编辑草稿版本已变化');
 history.undo.push(structuredClone(before));history.undo=history.undo.slice(-60);history.redo=[];
 return {value:structuredClone(value),revision,history};
}

// Roll back only writes that succeeded, and let storage's version guard reject
// rollback if another page has since edited that draft.
export async function persistDraftBatch(entries,write,operation='应用'){
 const applied=[];
 try{
  for(const entry of entries){await write(entry.target,entry.value);applied.push(entry);}
 }catch(error){
  const failed=[];
  for(const entry of applied.reverse()){
   try{await write(entry.target,entry.previous);}catch(e){failed.push(`${entry.target.id}: ${e.message}`);}
  }
  if(failed.length)throw Error(`整组${operation}失败：${error.message}。部分草稿无法恢复，已保留当前存储，请导出并重新载入：${failed.join('；')}`);
  throw Error(`整组${operation}失败，已撤回本次成功写入的草稿：${error.message}`);
 }
}
