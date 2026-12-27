const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),context=await browser.newContext(),a=await context.newPage(),b=await context.newPage();
try{
 for(const p of [a,b])await p.goto('http://127.0.0.1:8080/studio/');
 const id='refresh-journal-test',key='firered.studio.pixel.v1.'+id;
 const read=()=>a.evaluate(async id=>(await import('/studio/project-draft.js')).readPixelDraft(id),id);
 await read();
 await a.evaluate(async id=>{await(await import('/studio/project-draft.js')).writePixelDraft(id,{value:{id,name:'original'},history:{undo:[],redo:[]}});},id);
 async function interrupted(value,external){
  await b.evaluate(key=>{window.lockReady=false;window.hold=navigator.locks.request('firered-studio-draft:'+key,async()=>{window.lockReady=true;await new Promise(r=>window.releaseLock=r);});},key);
  await b.waitForFunction(()=>window.lockReady);
  await a.evaluate(async({id,value})=>{const s=await import('/studio/project-draft.js');window.pending=s.writePixelDraft(id,value).catch(()=>{});},{id,value});
  assert(await a.evaluate(id=>!!sessionStorage.getItem('firered.studio.pixel.pending.'+id),id));
  await a.reload();
  if(external)await b.evaluate(({key,external})=>localStorage.setItem(key,JSON.stringify(external)),{key,external});
  await b.evaluate(()=>releaseLock());
 }
 const latest={value:{id,name:'redone'},history:{undo:[{id,name:'original'}],redo:[]}};
 await interrupted(latest);assert.deepEqual(await read(),latest);
 assert.equal(await a.evaluate(id=>sessionStorage.getItem('firered.studio.pixel.pending.'+id),id),null);
 const conflict={value:{id,name:'unsaved tab A'},history:{undo:[],redo:[]}},other={value:{id,name:'newer tab B'}};
 await interrupted(conflict,other);assert.deepEqual(await read(),other);
 const backups=await a.evaluate(async()=>await(await import('/studio/project-draft.js')).pixelBackups());
 assert(backups.some(row=>row.draft.value.name==='unsaved tab A'),'conflicting refresh journal is retained in recoverable backups');
 console.log('Pending pixel write survives forced refresh; newer tab content preserved and conflicting draft archived.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
