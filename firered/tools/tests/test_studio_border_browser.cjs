// Real HTTP/UI save roundtrip against a disposable text table, never project assets.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-border-'));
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

  const name='Custom_BorderBrowser';
  await page.evaluate(async name=>{
   const api=async(route,body)=>{const r=await fetch('/api/studio/'+route,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});const data=await r.json();if(!r.ok)throw Error(data.error);return data;};
   const p=await api('content-preview',{plan:{operations:[{tool:'map.create',target:name,args_json:JSON.stringify({template:'PalletTown',width:8,height:8,fill:0x3001})}]}});await api('content-save',{drafts:p.drafts});
  },name);
  await page.reload();await page.locator('#activities button[data-id="maps"]').click();await page.locator('#search').fill(name);await page.getByRole('button',{name,exact:true}).click();
  const layouts=()=>JSON.parse(fs.readFileSync(path.join(temp,'assets/editor/map-layouts.json'))).maps[name];
  const before=layouts().blocks;
  await page.getByRole('button',{name:'图外边界',exact:true}).click();const form=page.locator('#border-dialog');
  await form.getByLabel('边界宽度',{exact:true}).fill('2');await form.getByLabel('边界高度',{exact:true}).fill('2');await form.getByLabel('边界高度',{exact:true}).press('Tab');
  await form.getByRole('button',{name:'应用边界图案',exact:true}).click();
  assert.equal(layouts().border_pattern,null);
  await page.locator('#undo').click();await page.getByRole('button',{name:'图外边界',exact:true}).click();assert.equal(await page.getByLabel('边界宽度',{exact:true}).inputValue(),'1');await page.getByRole('button',{name:'取消',exact:true}).click();
  await page.locator('#redo').click();await page.reload();await page.locator('#activities button[data-id="maps"]').click();await page.locator('#search').fill(name);await page.getByRole('button',{name,exact:true}).click();
  await page.getByRole('button',{name:'图外边界',exact:true}).click();assert.equal(await page.getByLabel('边界宽度',{exact:true}).inputValue(),'2');await page.getByRole('button',{name:'取消',exact:true}).click();
  const saved=page.waitForResponse(r=>r.url().includes('/api/studio/save-map')&&r.request().method()==='POST');await page.locator('#save').click();assert.equal((await saved).status(),200);
  assert.deepEqual(layouts().border_pattern,{width:2,height:2,blocks:[0x3001,0x3001,0x3001,0x3001]});assert.deepEqual(layouts().blocks,before);
  assert.deepEqual(errors,[]);console.log('Border UI preview, undo/redo, refresh recovery and HTTP save passed.');
 }catch(e){console.error(stderr);if(browser)console.error(await browser.contexts()[0].pages()[0].locator('body').innerText());throw e;}finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
