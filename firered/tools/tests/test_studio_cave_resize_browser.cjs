// Real HTTP/UI resize roundtrip against a disposable cave document, never project assets.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-cave-resize-'));
 fs.mkdirSync(path.join(temp,'assets'));
 fs.symlinkSync(path.join(root,'crates'),path.join(temp,'crates'));
 for(const name of fs.readdirSync(path.join(root,'assets'))){
  const src=path.join(root,'assets',name),dst=path.join(temp,'assets',name);
  if(['text','scripts','editor','encounters.json','trainers.json','pokedex.json','move_anims.json','items.json','item_icons.json','growth.json','tmhm_learnsets.json','pokedex_entries.json','battle_fronts.json','battle_backs.json','dex_footprints.json','pokemon_icons.bin'].includes(name))fs.cpSync(src,dst,{recursive:true});else fs.symlinkSync(src,dst);
 }
 const python=`import sys\nfrom pathlib import Path\nfrom http.server import ThreadingHTTPServer\nimport firered_studio as studio\nimport studio_server as server\nstudio.ROOT=Path(sys.argv[1])\nimport studio_cave_model as model\nimport json\ndoc,_=model.read_document('slowpoke-well')\nsource=studio.ROOT/'isolated-cave.json'\nsource.write_text(json.dumps(doc))\nmodel.project_path=lambda project: source\noriginal=studio.map_info\ninfo=dict(original('PalletTown'))\nevents=studio.ROOT/'assets/isolated-events.json'\nevents.write_bytes(info['events'].read_bytes())\ninfo['events']=events\nstudio.map_info=lambda name: info if name=='PalletTown' else original(name)\ns=ThreadingHTTPServer(('127.0.0.1',0),server.Handler)\nprint(s.server_port,flush=True)\ns.serve_forever()`;
 const proc=spawn('python3',['-u','-c',python,temp],{env:{...process.env,PYTHONPATH:tools},stdio:['ignore','pipe','pipe']});
 let stderr='';proc.stderr.on('data',d=>stderr+=d);
 let browser;
 try{
  const port=await new Promise((resolve,reject)=>{proc.stdout.once('data',d=>resolve(Number(String(d).trim())));proc.once('error',reject);proc.once('exit',c=>reject(Error('Server exited '+c+' '+stderr)));});
  browser=await chromium.launch();const page=await browser.newPage(),errors=[];page.on('pageerror',e=>{errors.push(e.message);console.error('pageerror:',e.message);});
  await page.goto(`http://127.0.0.1:${port}/studio/`);

  const name='Johto_Azalea_SlowpokeWell_B1F';
  await page.locator('#activities button[data-id="maps"]').click();await page.locator('#search').fill(name);await page.getByRole('button',{name,exact:true}).click();
  const source=()=>JSON.parse(fs.readFileSync(path.join(temp,'isolated-cave.json')));const before=source();
  await page.getByText('调整地图大小',{exact:true}).click();
  assert.equal(await page.locator('#resize-map').isEnabled(),true);
  await page.locator('#map-width').fill('22');await page.locator('#map-height').fill('20');
  const resize=page.waitForResponse(r=>r.url().includes('/api/studio/resize-cave'));
  await page.locator('#resize-map').click();assert.equal((await resize).status(),200);
  await page.waitForFunction(()=>document.querySelector('#map-width').value==='22'&&!document.querySelector('#undo').disabled);
  assert.deepEqual(source(),before);
  await page.locator('#undo').click();await page.waitForFunction(()=>document.querySelector('#map-width').value==='20');
  await page.locator('#redo').click();await page.waitForFunction(()=>document.querySelector('#map-width').value==='22');
  await page.reload();
  await page.locator('#activities button[data-id="maps"]').click();await page.locator('#search').fill(name);await page.getByRole('button',{name,exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#map-width').value==='22');
  assert.deepEqual(source(),before);
  const saved=page.waitForResponse(r=>r.url().includes('/api/studio/save-map')&&r.request().method()==='POST');await page.locator('#save').click();assert.equal((await saved).status(),200);
  assert.equal(source().width,22);assert.equal(source().height,20);
  assert.deepEqual(source().terrain.slice(0,18).map(r=>r.slice(0,20)),before.terrain);
  assert.equal(source().terrain[15][17],'L');
  await page.waitForFunction(()=>!document.querySelector('#cave-issues').textContent.includes('正在重算'));
  if(process.env.STUDIO_SCREENSHOT){await page.screenshot({path:process.env.STUDIO_SCREENSHOT,fullPage:true});}
  await page.getByText('调整地图大小',{exact:true}).click();await page.locator('#map-width').fill('17');
  const invalid=page.waitForResponse(r=>r.url().includes('/api/studio/resize-cave'));
  await page.locator('#resize-map').click();assert.notEqual((await invalid).status(),200);assert.equal(source().width,22);
  assert.deepEqual(errors,[]);console.log('Cave resize, undo/redo, draft recovery, save and anchor protection passed.');
 }catch(e){console.error(stderr);if(browser)console.error(await browser.contexts()[0].pages()[0].locator('body').innerText());throw e;}finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
