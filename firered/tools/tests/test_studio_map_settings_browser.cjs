// Real HTTP/UI resize roundtrip against a disposable cave document, never project assets.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-map-settings-'));
 fs.mkdirSync(path.join(temp,'assets'));
 fs.symlinkSync(path.join(root,'crates'),path.join(temp,'crates'));
 for(const name of fs.readdirSync(path.join(root,'assets'))){
  const src=path.join(root,'assets',name),dst=path.join(temp,'assets',name);
  if(['text','scripts','editor','encounters.json','trainers.json','pokedex.json','move_anims.json','items.json','item_icons.json','growth.json','tmhm_learnsets.json','pokedex_entries.json','battle_fronts.json','battle_backs.json','dex_footprints.json','pokemon_icons.bin'].includes(name))fs.cpSync(src,dst,{recursive:true});else fs.symlinkSync(src,dst);
 }
 const python=`import sys\nfrom pathlib import Path\nfrom http.server import ThreadingHTTPServer\nimport firered_studio as studio\nimport studio_server as server\nstudio.ROOT=Path(sys.argv[1])\nstudio.create_map('Custom_TilesetBrowser','PalletTown',8,8,0x3001)\ns=ThreadingHTTPServer(('127.0.0.1',0),server.Handler)\nprint(s.server_port,flush=True)\ns.serve_forever()`;
 const proc=spawn('python3',['-u','-c',python,temp],{env:{...process.env,PYTHONPATH:tools},stdio:['ignore','pipe','pipe']});
 let stderr='';proc.stderr.on('data',d=>stderr+=d);
 let browser;
 try{
  const port=await new Promise((resolve,reject)=>{proc.stdout.once('data',d=>resolve(Number(String(d).trim())));proc.once('error',reject);proc.once('exit',c=>reject(Error('Server exited '+c+' '+stderr)));});
  browser=await chromium.launch();const page=await browser.newPage(),errors=[];page.on('pageerror',e=>{errors.push(e.message);console.error('pageerror:',e.message);});
  await page.goto(`http://127.0.0.1:${port}/studio/`);

  const name='Custom_TilesetBrowser';
  const open=async()=>{await page.locator('#activities button[data-id="maps"]').click();await page.locator('#search').fill(name);await page.getByRole('button',{name,exact:true}).click();await page.waitForFunction(()=>document.querySelector('#map')?.width===128);await page.locator('#edit-map-settings').click();};
  await open();
  const panel=page.locator('#context-records .related-editor').filter({has:page.locator('summary',{hasText:'地图属性'})});
  const source=()=>JSON.parse(fs.readFileSync(path.join(temp,'assets/editor/map-settings.json'))).maps;
  const before=source();
  await panel.getByRole('img',{name:'战斗背景：普通地面',exact:true}).waitFor();
  await panel.getByLabel('战斗背景',{exact:true}).selectOption('MAP_BATTLE_SCENE_GYM');
  await panel.getByRole('img',{name:'战斗背景：道馆',exact:true}).waitFor();
  await panel.getByLabel('背景音乐',{exact:true}).selectOption('MUS_ROUTE1');
  await panel.getByLabel('允许骑车',{exact:true}).uncheck();
  await panel.getByLabel('地图类型',{exact:true}).selectOption('MAP_TYPE_INDOOR');
  assert.deepEqual(source(),before);
  await panel.getByRole('button',{name:'撤销关联修改',exact:true}).click();assert.equal(await panel.getByLabel('地图类型',{exact:true}).inputValue(),'MAP_TYPE_TOWN');
  await panel.getByLabel('地图类型',{exact:true}).selectOption('MAP_TYPE_INDOOR');
  await page.reload();await open();assert.equal(await panel.getByLabel('背景音乐',{exact:true}).inputValue(),'MUS_ROUTE1');
  assert.equal(await panel.getByLabel('允许骑车',{exact:true}).isChecked(),false);
  assert.deepEqual(source(),before);
  if(process.env.STUDIO_SCREENSHOT)await page.screenshot({path:process.env.STUDIO_SCREENSHOT,fullPage:true});
  const saved=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await panel.getByRole('button',{name:'保存地图属性',exact:true}).click();assert.equal((await saved).status(),200);
  assert.equal(source()[name].music,'MUS_ROUTE1');assert.equal(source()[name].allow_cycling,false);
  await page.reload();await open();assert.equal(await panel.getByLabel('地图类型',{exact:true}).inputValue(),'MAP_TYPE_INDOOR');
  await page.locator('#activities button[data-id="map-settings"]').click();await page.locator('#search').fill(name);await page.getByRole('button',{name,exact:true}).click();
  assert.equal(await page.locator('#form').getByLabel('背景音乐',{exact:true}).inputValue(),'MUS_ROUTE1');
  await page.locator('#form').getByRole('img',{name:'战斗背景：道馆',exact:true}).waitFor();
  await page.locator('#form').getByLabel('战斗背景',{exact:true}).selectOption('MAP_BATTLE_SCENE_NORMAL');
  await page.locator('#form').getByRole('img',{name:'战斗背景：室内',exact:true}).waitFor();
  await page.getByLabel('地形背景参考',{exact:true}).selectOption('water');
  await page.getByRole('img',{name:'战斗背景：海面',exact:true}).waitFor();
  if(process.env.STUDIO_SCREENSHOT)await page.screenshot({path:process.env.STUDIO_SCREENSHOT,fullPage:true});
  assert.deepEqual(errors,[]);console.log('Map settings context editor, undo, persistent draft, save/reopen and dedicated table passed.');
 }catch(e){console.error(stderr);if(browser)console.error(await browser.contexts()[0].pages()[0].locator('body').innerText());throw e;}finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
