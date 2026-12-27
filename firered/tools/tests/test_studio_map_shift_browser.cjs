// Real HTTP/UI save roundtrip against a disposable text table, never project assets.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-map-shift-'));
 fs.mkdirSync(path.join(temp,'assets'));
 fs.symlinkSync(path.join(root,'crates'),path.join(temp,'crates'));
 for(const name of fs.readdirSync(path.join(root,'assets'))){
  const src=path.join(root,'assets',name),dst=path.join(temp,'assets',name);
  if(['text','scripts','editor','encounters.json','trainers.json','pokedex.json','move_anims.json','items.json','item_icons.json','growth.json','tmhm_learnsets.json','pokedex_entries.json','battle_fronts.json','battle_backs.json','dex_footprints.json','pokemon_icons.bin'].includes(name))fs.cpSync(src,dst,{recursive:true});else fs.symlinkSync(src,dst);
 }
 const python=`import sys\nfrom pathlib import Path\nfrom http.server import ThreadingHTTPServer\nimport firered_studio as studio\nimport studio_server as server\nstudio.ROOT=Path(sys.argv[1])\noriginal=studio.map_info\ninfo=dict(original('PalletTown'))\nevents=studio.ROOT/'assets/isolated-events.json'\nevents.write_bytes(info['events'].read_bytes())\ninfo['events']=events\nstudio.map_info=lambda name: info if name=='PalletTown' else original(name)\ns=ThreadingHTTPServer(('127.0.0.1',0),server.Handler)\nprint(s.server_port,flush=True)\ns.serve_forever()`;
 const proc=spawn('python3',['-u','-c',python,temp],{env:{...process.env,PYTHONPATH:tools},stdio:['ignore','pipe','pipe']});
 let stderr='';proc.stderr.on('data',d=>stderr+=d);
 let browser;
 try{
  const port=await new Promise((resolve,reject)=>{proc.stdout.once('data',d=>resolve(Number(String(d).trim())));proc.once('error',reject);proc.once('exit',c=>reject(Error('Server exited '+c+' '+stderr)));});
  browser=await chromium.launch();const page=await browser.newPage(),errors=[];page.on('pageerror',e=>{errors.push(e.message);console.error('pageerror:',e.message);});
  await page.goto(`http://127.0.0.1:${port}/studio/`);

  const name='Custom_ShiftBrowser';
  await page.evaluate(async name=>{
   const api=async(route,body)=>{const r=await fetch('/api/studio/'+route,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});const data=await r.json();if(!r.ok)throw Error(data.error);return data;};
   const op=(tool,target,args)=>({tool,target,args_json:JSON.stringify(args)});
   const operations=[op('map.create',name,{template:'PalletTown',width:8,height:8,fill:0x3001}),op('text.create','ShiftBrowserText',{value:'Shifted.$'}),op('script.dialogue','ShiftBrowserScript',{text:'ShiftBrowserText'}),op('npc.create',name,{local_id:'LOCALID_SHIFT_BROWSER',graphics_id:'OBJ_EVENT_GFX_BOY',x:6,y:6,script:'ShiftBrowserScript'}),op('record.patch','maps:'+name,{path:['blocks',10],value:0x6c01})];
   const p=await api('content-preview',{plan:{operations}});await api('content-save',{drafts:p.drafts});
  },name);
  await page.reload();await page.locator('#activities button[data-id="maps"]').click();await page.locator('#search').fill(name);await page.getByRole('button',{name,exact:true}).click();
  await page.getByRole('button',{name:'整图循环位移',exact:true}).click();const form=page.locator('#shift-map-dialog');await form.getByLabel('横向位移（格）',{exact:true}).fill('2');await form.getByLabel('纵向位移（格）',{exact:true}).fill('3');await form.getByRole('button',{name:'预览整图位移',exact:true}).click();
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
  const layouts=()=>JSON.parse(fs.readFileSync(path.join(temp,'assets/editor/map-layouts.json'))).maps[name];
  assert.equal(JSON.parse(layouts().events_json).objects[0].x,6);
  await page.locator('#ai-close').click();await page.getByRole('button',{name:'NPC (0, 1) · LOCALID_SHIFT_BROWSER',exact:true}).waitFor();
  const refused=page.waitForResponse(r=>r.url().includes('/api/studio/save-map')&&r.request().method()==='POST');await page.locator('#save').click();const refusal=await refused;assert.equal(refusal.status(),400);assert((await refusal.json()).error.includes('同时保存地图和事件'));
  assert.equal(JSON.parse(layouts().events_json).objects[0].x,6);
  await page.reload();await page.getByRole('button',{name:'保存这组当前草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('整组已保存'));
  const result=layouts(),events=JSON.parse(result.events_json);assert.equal(result.blocks[36],0x6c01);assert.deepEqual([events.objects[0].x,events.objects[0].y],[0,1]);assert(!('_studio_map_shift' in events));assert(!('_studio_map_shift' in result));
  assert.deepEqual(errors,[]);console.log('Map shift preview, shifted NPC display, single-save guard, refresh and group save passed.');
 }finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
