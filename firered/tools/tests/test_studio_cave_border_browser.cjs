// Real HTTP/UI save roundtrip against a disposable text table, never project assets.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-cave-border-'));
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
  await page.getByRole('button',{name:'图外边界',exact:true}).click();const form=page.locator('#cave-border-dialog');
  await form.getByLabel('洞穴边界宽度',{exact:true}).fill('2');await form.getByLabel('洞穴边界高度',{exact:true}).fill('2');await form.getByLabel('洞穴边界高度',{exact:true}).press('Tab');
  const terrain=process.env.STUDIO_FLAT_BANK?['..','~~']:['HH','HH'];
  for(let y=0;y<2;y++){await form.getByLabel('边界材质',{exact:true}).selectOption(terrain[y][0]);for(let x=0;x<2;x++)await form.getByRole('button',{name:`边界格 ${x},${y} 暗色空白`,exact:true}).click();}
  await form.getByRole('button',{name:'预览自动接边',exact:true}).click();await page.waitForFunction(()=>!Array.from(document.querySelectorAll('#cave-border-dialog button')).find(b=>b.textContent==='应用洞穴边界').disabled);
  await form.getByRole('button',{name:'应用洞穴边界',exact:true}).click();assert.deepEqual(source(),before);
  const saved=page.waitForResponse(r=>r.url().includes('/api/studio/save-map')&&r.request().method()==='POST');await page.locator('#save').click();assert.equal((await saved).status(),200);
  assert.deepEqual(source().border,{width:2,height:2,terrain});assert.deepEqual(source().terrain,before.terrain);assert.deepEqual(source().upper,before.upper);
  assert.deepEqual(errors,[]);console.log('Cave border material grid, automatic preview and isolated source save passed.');
 }catch(e){console.error(stderr);if(browser)console.error(await browser.contexts()[0].pages()[0].locator('body').innerText());throw e;}finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
