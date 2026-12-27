// Real HTTP/UI save roundtrip against a disposable event table, never project assets.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-npc-removal-'));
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

  const eventsPath=path.join(temp,'assets/isolated-events.json'),doc=JSON.parse(fs.readFileSync(eventsPath));
  doc.objects=[{...doc.objects[0],local_id:'LOCALID_DELETE_BROWSER',x:1,y:1,script:''},{...doc.objects[0],local_id:'LOCALID_KEEP_BROWSER',x:2,y:1,script:''}];
  fs.writeFileSync(eventsPath,JSON.stringify(doc));
  const mount=(index=0)=>page.evaluate(async(index)=>{
   const {relatedEditor}=await import('/studio/related.js');
   const api=async(route,body)=>{const r=await fetch('/api/studio/'+route,body?{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)}:{});const value=await r.json();if(!r.ok)throw Error(value.error);return value;};
   const record=await api('record?table=events&id=PalletTown');
   Object.assign(record,{table:'events',id:'PalletTown',label:'事件属性',path:['objects',index]});
   const host=document.createElement('div');host.id='removal-test';document.body.prepend(host);host.append(relatedEditor(record,api));
  },index);
  await mount();
  const host=page.locator('#removal-test');
  await host.getByRole('button',{name:'删除此 NPC',exact:true}).click();
  await host.getByText('此事件已从草稿移除。保存后生效；可以撤销。关联脚本和对话保留。',{exact:true}).waitFor();
  assert.equal(JSON.parse(fs.readFileSync(eventsPath)).objects.length,2);
  await host.getByRole('button',{name:'撤销关联修改'}).click();
  assert.equal(await host.getByLabel('X 坐标',{exact:true}).inputValue(),'1');
  await host.getByRole('button',{name:'删除此 NPC',exact:true}).click();
  await host.getByText('此事件已从草稿移除。保存后生效；可以撤销。关联脚本和对话保留。',{exact:true}).waitFor();
  // Selecting another event must resolve its shifted draft index, not show it deleted.
  await page.locator('#removal-test').evaluate(e=>e.remove());await mount(1);
  assert.equal(await host.getByLabel('X 坐标',{exact:true}).inputValue(),'2');
  await page.reload();await mount();
  await host.getByText('此事件已从草稿移除。保存后生效；可以撤销。关联脚本和对话保留。',{exact:true}).waitFor();
  const saved=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');
  await host.getByRole('button',{name:'保存事件属性',exact:true}).click();assert.equal((await saved).status(),200);
  const result=JSON.parse(fs.readFileSync(eventsPath));assert.deepEqual(result.objects,[{...doc.objects[1],object_id:2}]);assert.deepEqual(result.retired_objects,[{local_id:'LOCALID_DELETE_BROWSER',object_id:1}]);assert.deepEqual(result.bg_events,doc.bg_events);assert.deepEqual(result.warps,doc.warps);
  assert.deepEqual(errors,[]);console.log('NPC removal, stable IDs, undo, shifted context, reload and HTTP save passed.');
 }finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
