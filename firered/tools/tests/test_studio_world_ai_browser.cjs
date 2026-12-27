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
  await page.getByLabel('区域名称',{exact:true}).fill('Manual Region');await page.getByLabel('区域名称',{exact:true}).press('Tab');
  let captured,proposal;
  await page.route('**/api/studio/assistant-start',async route=>{
   captured=route.request().postDataJSON().context;
   assert.equal(captured.table,'world-maps');assert.equal(captured.id,'overview');
   assert(captured.drafts.some(d=>d.table==='world-maps'));
   const value=structuredClone(captured.value);value.regions[0].name='AI Region';value.regions[0].cells[0]=4;
   const response=await page.request.post(`http://127.0.0.1:${port}/api/studio/content-preview`,{data:{plan:{operations:[{tool:'world.replace',target:'overview',args_json:JSON.stringify({value})}]},context:captured}});
   assert.equal(response.status(),200);proposal=await response.json();
   await route.fulfill({json:{id:'world-ai-test'}});
  });
  await page.route('**/api/studio/assistant-job?id=world-ai-test',route=>route.fulfill({json:{running:false,phase:'方案已生成',proposal}}));
  await page.locator('#assistant-open').click();await page.locator('#ai-prompt').fill('调整地区大地图');await page.locator('#ai-send').click();
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('[aria-label="区域名称"]').value==='AI Region');
  await page.getByRole('button',{name:'撤销整组应用',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('[aria-label="区域名称"]').value==='Manual Region');
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('[aria-label="区域名称"]').value==='AI Region');
  await page.getByRole('button',{name:'打开 overview',exact:true}).click();
  assert.equal(await page.getByRole('tab',{name:'玩家地区大地图',exact:true}).getAttribute('aria-selected'),'true');
  await page.getByRole('button',{name:'保存这组当前草稿',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('整组已保存'));
  const saved=JSON.parse(fs.readFileSync(path.join(temp,'assets/editor/world-maps.json')));
  assert.equal(saved.regions[0].name,'AI Region');assert.equal(saved.regions[0].cells[0],4);
  assert.equal(await page.evaluate(()=>localStorage.getItem('firered.studio.region-draft.v1.world-maps')),null);
  await page.locator('#ai-close').click();
  if(process.env.STUDIO_WORLD_SCREENSHOT)await page.screenshot({path:process.env.STUDIO_WORLD_SCREENSHOT});
  assert.deepEqual(errors,[]);console.log('World-map AI UI passed: current unsaved region context, real proposal validation, apply, open correct tab, atomic save and draft cleanup; assistant generation mocked.');
 }catch(e){console.error(stderr);if(browser)console.error(await browser.contexts()[0].pages()[0].locator('body').innerText());throw e;}finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
