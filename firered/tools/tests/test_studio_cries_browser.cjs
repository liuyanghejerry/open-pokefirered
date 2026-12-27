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

  const open=async()=>{
   await page.locator('#activities button[data-id="species"]').click();
   await page.locator('#search').fill('PIKACHU');
   await page.locator('#records button').filter({hasText:'PIKACHU'}).first().click();
   await page.getByRole('tab',{name:'图片与声音',exact:true}).click();await page.getByLabel('叫声资源',{exact:true}).waitFor();
  };
  await open();
  const cry=page.getByLabel('叫声资源',{exact:true});
  assert.equal(await cry.inputValue(),'PIKACHU');
  await page.getByRole('button',{name:'选择或导入叫声…',exact:true}).click();
  const picker=page.getByRole('dialog',{name:'选择音频资源',exact:true});
  await picker.getByLabel('音频资源',{exact:true}).locator('option').first().waitFor({state:'attached'});
  const options=await picker.getByLabel('音频资源',{exact:true}).locator('option').evaluateAll(rows=>rows.map(r=>r.value));
  assert(options.every(name=>name.startsWith('SE_STUDIO_')));
  await picker.getByRole('button',{name:'取消',exact:true}).click();assert.equal(await cry.inputValue(),'PIKACHU');
  await page.getByRole('button',{name:'选择或导入叫声…',exact:true}).click();
  await picker.getByText('导入新的 WAV 音频',{exact:true}).click();
  await picker.getByLabel('新音频标识',{exact:true}).fill('SE_STUDIO_NEW_CRY');
  await picker.getByLabel('PCM WAV 文件',{exact:true}).setInputFiles(path.join(temp,'assets/editor/audio/SE_STUDIO_BROWSER_CRY.wav'));
  const imported=page.waitForResponse(r=>r.url().includes('/api/studio/content-save')&&r.request().method()==='POST');
  await picker.getByRole('button',{name:'保存新音频到项目',exact:true}).click();assert.equal((await imported).status(),200);
  await page.waitForFunction(()=>document.querySelector('.audio-picker select')?.value==='SE_STUDIO_NEW_CRY');
  await picker.getByRole('button',{name:'使用所选音频',exact:true}).click();
  const audio=page.locator('#species-panel-resources audio');
  await page.waitForFunction(()=>document.querySelector('#species-panel-resources audio')?.src.includes('SE_STUDIO_NEW_CRY'));
  const handle=await audio.elementHandle();await handle.evaluate(a=>a.play());
  await page.waitForFunction(a=>a.ended&&a.duration>0,handle);
  assert(Math.abs(await handle.evaluate(a=>a.duration)-.1)<.001);
  await page.locator('#undo').click();assert.equal(await cry.inputValue(),'PIKACHU');
  await page.locator('#redo').click();assert.equal(await cry.inputValue(),'SE_STUDIO_NEW_CRY');
  await page.reload();await open();assert.equal(await cry.inputValue(),'SE_STUDIO_NEW_CRY');
  const saved=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');
  await page.locator('#save').click();assert.equal((await saved).status(),200);
  await page.reload();await open();assert.equal(await cry.inputValue(),'SE_STUDIO_NEW_CRY');
  const record=JSON.parse(fs.readFileSync(path.join(temp,'assets/pokedex.json'))).species.find(s=>s.name==='PIKACHU');
  assert.equal(record.cry,'SE_STUDIO_NEW_CRY');
  const bad=await page.request.post(`http://127.0.0.1:${port}/api/studio/species-preview`,{data:{id:'PIKACHU',value:{...record,cry:'MISSING_CRY'}}});assert.equal(bad.status(),400);
  const output=process.env.STUDIO_CRY_SCREENSHOT;if(output){await cry.scrollIntoViewIfNeeded();await page.screenshot({path:output,fullPage:true});}
  assert.deepEqual(errors,[]);console.log('Native species direct cry picker: cancel, valid resource filtering, WAV upload and selection, real browser WAV playback, switching, undo/redo, draft recovery, save and reload passed.');
 }catch(e){console.error(stderr);if(browser)console.error(await browser.contexts()[0].pages()[0].locator('body').innerText());throw e;}finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
