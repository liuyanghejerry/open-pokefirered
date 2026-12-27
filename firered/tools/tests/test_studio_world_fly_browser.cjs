// Real browser decoding/playback, lazy loading, ranges and map music drafts.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-audio-'));
 fs.mkdirSync(path.join(temp,'assets'));
 fs.symlinkSync(path.join(root,'crates'),path.join(temp,'crates'));
 for(const name of fs.readdirSync(path.join(root,'assets'))){
  const src=path.join(root,'assets',name),dst=path.join(temp,'assets',name);
  if(['text','scripts','editor','encounters.json','trainers.json','pokedex.json','move_anims.json','items.json','item_icons.json','growth.json','tmhm_learnsets.json','pokedex_entries.json','battle_fronts.json','battle_backs.json','dex_footprints.json','pokemon_icons.bin'].includes(name))fs.cpSync(src,dst,{recursive:true});else fs.symlinkSync(src,dst);
 }
 const python=`import sys\nfrom pathlib import Path\nfrom http.server import ThreadingHTTPServer\nimport firered_studio as studio\nimport studio_server as server\nstudio.ROOT=Path(sys.argv[1])\nimport studio_content_tools as content\nfrom test_studio_audio_import import op,args\ncontent.save_batch(content.preview(dict(operations=[op('audio.import','SE_STUDIO_BROWSER_CRY',**args('sfx'))]))['drafts'])\ns=ThreadingHTTPServer(('127.0.0.1',0),server.Handler)\nprint(s.server_port,flush=True)\ns.serve_forever()`;
 const proc=spawn('python3',['-u','-c',python,temp],{env:{...process.env,PYTHONPATH:tools},stdio:['ignore','pipe','pipe']});
 let stderr='';proc.stderr.on('data',d=>stderr+=d);
 let browser;
 try{
  const port=await new Promise((resolve,reject)=>{proc.stdout.once('data',d=>resolve(Number(String(d).trim())));proc.once('error',reject);proc.once('exit',c=>reject(Error('Server exited '+c+' '+stderr)));});
  browser=await chromium.launch();const page=await browser.newPage(),errors=[];page.on('pageerror',e=>{errors.push(e.message);console.error('pageerror:',e.message);});
  await page.goto(`http://127.0.0.1:${port}/studio/`);

  await page.locator('#activities button[data-id="regions"]').click();
  await page.getByRole('tab',{name:'玩家地区大地图',exact:true}).click();
  await page.waitForLoadState('networkidle');
  const worldData=await(await page.request.get(`http://127.0.0.1:${port}/api/studio/world-maps`)).json(),regionData=await(await page.request.get(`http://127.0.0.1:${port}/api/studio/regions`)).json();
  const bound=new Set(worldData.value.regions.flatMap(r=>r.locations.flatMap(l=>l.maps)));const map=regionData.nodes.find(n=>!bound.has(n.id)).id;
  await page.locator('#world-add-location').click();
  await page.locator('.region-inspector select').filter({has:page.locator('option[value="'+map+'"]')}).selectOption(map);
  await page.getByRole('button',{name:'绑定地图',exact:true}).click();
  const response=await page.request.get(`http://127.0.0.1:${port}/api/studio/map?id=${map}`);const data=await response.json();const tile=data.blocks.findIndex(v=>(v&0xC00)===0),x=tile%data.width,y=Math.floor(tile/data.width);assert(tile>=0);
  await page.getByLabel('自定义飞行落点',{exact:true}).check();
  await page.getByLabel('降落 X',{exact:true}).fill(String(x));await page.getByLabel('降落 X',{exact:true}).press('Tab');
  await page.getByLabel('降落 Y',{exact:true}).fill(String(y));await page.getByLabel('降落 Y',{exact:true}).press('Tab');
  const save=page.waitForResponse(r=>r.url().endsWith('/api/studio/save-world-maps')&&r.request().method()==='POST');
  await page.locator('#save').click();assert.equal((await save).status(),200);
  const saved=JSON.parse(fs.readFileSync(path.join(temp,'assets/editor/world-maps.json'))),place=saved.regions.flatMap(r=>r.locations).find(l=>l.id==='PLACE_1');assert.deepEqual(place.fly,{map,x,y});
  if(process.env.STUDIO_WORLD_SCREENSHOT)await page.screenshot({path:process.env.STUDIO_WORLD_SCREENSHOT});
  await page.reload();await page.locator('#activities button[data-id="regions"]').click();await page.getByRole('tab',{name:'玩家地区大地图',exact:true}).click();
assert.deepEqual(errors,[]);console.log('Fly landing authored and saved through actual UI and HTTP; bound map and coordinates preserved.');
 }catch(e){console.error(stderr);if(browser)console.error(await browser.contexts()[0].pages()[0].locator('body').innerText());throw e;}finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
