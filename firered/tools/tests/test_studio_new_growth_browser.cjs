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

  const created=await page.request.post(`http://127.0.0.1:${port}/api/studio/content-preview`,{data:{plan:{operations:[{tool:'item.create',target:'CUSTOM_BROWSER_STONE',args_json:JSON.stringify({template:'THUNDER_STONE',changes:{display:'Browser Spark'}})}]}}});
  assert(created.ok());const proposal=await created.json();const stored=await page.request.post(`http://127.0.0.1:${port}/api/studio/content-save`,{data:{drafts:proposal.drafts}});assert(stored.ok());
  const name='CUSTOM_BROWSER_GROWTH';
  await page.locator('#activities button[data-id="species"]').click();
  await page.locator('#new-species').click();await page.locator('#new-species-id').fill(name);
  const template=await page.locator('#new-species-template option').evaluateAll(rows=>rows.find(o=>o.textContent==='PIKACHU').value);
  await page.locator('#new-species-template').selectOption(template);
  await page.locator('#new-species-form button[type="submit"]').click();
  const growth=page.locator('.related-editor').filter({has:page.locator('summary',{hasText:'成长、招式与进化'})});
  await growth.getByLabel('经验曲线',{exact:true}).selectOption('GROWTH_FAST');
  await page.getByLabel('HP',{exact:true}).fill('88');await page.getByLabel('HP',{exact:true}).press('Tab');
  await growth.getByLabel('学习招式 1',{exact:true}).selectOption('TACKLE');
  await growth.getByLabel('进化道具 1',{exact:true}).selectOption('ITEM_THUNDER_STONE');
  await growth.getByRole('button',{name:'查看进化道具 1',exact:true}).click();
  const icon=growth.getByRole('img',{name:'进化道具图标 THUNDERSTONE',exact:true});await icon.waitFor();assert(await icon.evaluate(i=>i.complete&&i.naturalWidth>0));
  await growth.getByLabel('进化条件 1',{exact:true}).selectOption('EVO_BEAUTY');assert.equal(await growth.getByLabel('进化参数 1',{exact:true}).getAttribute('max'),'255');
  await growth.getByRole('button',{name:'撤销成长修改',exact:true}).click();assert.equal(await growth.getByLabel('进化道具 1',{exact:true}).inputValue(),'ITEM_THUNDER_STONE');
  await growth.getByLabel('进化道具 1',{exact:true}).selectOption('ITEM_CUSTOM_BROWSER_STONE');
  await growth.getByRole('button',{name:'查看进化道具 1',exact:true}).click();await growth.getByRole('img',{name:'进化道具图标 Browser Spark',exact:true}).waitFor();
  if(process.env.STUDIO_EVOLUTION_SCREENSHOT)await growth.locator('fieldset').filter({has:page.locator('legend',{hasText:'进化分支'})}).screenshot({path:process.env.STUDIO_EVOLUTION_SCREENSHOT});
  assert(!JSON.parse(fs.readFileSync(path.join(temp,'assets/pokedex.json'))).species.some(s=>s.name===name));
  await page.reload();await page.locator('#activities button[data-id="species"]').click();await page.locator('#search').fill(name);await page.locator('#records button').filter({hasText:name}).click();
  assert.equal(await growth.getByLabel('经验曲线',{exact:true}).inputValue(),'GROWTH_FAST');
  assert.equal(await page.getByLabel('HP',{exact:true}).inputValue(),'88');
  assert.equal(await growth.getByLabel('进化道具 1',{exact:true}).inputValue(),'ITEM_CUSTOM_BROWSER_STONE');
  const saved=page.waitForResponse(r=>r.url().includes('/api/studio/content-save')&&r.request().method()==='POST');
  if(process.env.STUDIO_GROWTH_HEADER_SAVE)await page.locator('#save').click();else await growth.getByRole('button',{name:'保存宝可梦及成长数据',exact:true}).click();assert.equal((await saved).status(),200);
  await growth.getByRole('button',{name:'保存成长数据',exact:true}).waitFor();
  const dex=JSON.parse(fs.readFileSync(path.join(temp,'assets/pokedex.json'))),data=JSON.parse(fs.readFileSync(path.join(temp,'assets/growth.json')));
  assert.equal(data.evolutions[name][0].param,'ITEM_CUSTOM_BROWSER_STONE');
  assert.equal(dex.species.find(s=>s.name===name).base_hp,88);assert.equal(data.growth_rate[name],'GROWTH_FAST');assert.equal(data.learnsets[name][0][1],'TACKLE');
  assert.equal(await page.evaluate(name=>localStorage.getItem('firered.studio.draft.v1.growth.'+name),name),null);
  if(process.env.STUDIO_GROWTH_SCREENSHOT){await growth.getByLabel('经验曲线',{exact:true}).scrollIntoViewIfNeeded();await page.screenshot({path:process.env.STUDIO_GROWTH_SCREENSHOT});}
  assert.deepEqual(errors,[]);console.log('New species manual growth: edit before first save, preserve base stats, refresh recovery, atomic combined save and saved growth panel passed.');
 }catch(e){console.error(stderr);if(browser)console.error(await browser.contexts()[0].pages()[0].locator('body').innerText());throw e;}finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
