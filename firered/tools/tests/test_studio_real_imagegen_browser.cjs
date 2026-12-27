// Real HTTP/UI save roundtrip against a disposable text table, never project assets.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn,execFileSync}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-text-browser-'));
 fs.mkdirSync(path.join(temp,'assets'));
 fs.symlinkSync(path.join(root,'crates'),path.join(temp,'crates'));
 for(const name of fs.readdirSync(path.join(root,'assets'))){
  const src=path.join(root,'assets',name),dst=path.join(temp,'assets',name);
  if(['text','scripts','editor','encounters.json','trainers.json','pokedex.json','move_anims.json','items.json','item_icons.json','growth.json','tmhm_learnsets.json','pokedex_entries.json','battle_fronts.json','battle_backs.json','dex_footprints.json','pokemon_icons.bin'].includes(name))fs.cpSync(src,dst,{recursive:true});else fs.symlinkSync(src,dst);
 }
 fs.rmSync(path.join(temp,'assets/editor/image-drafts'),{recursive:true,force:true});
 const setup=`import sys,json\nfrom pathlib import Path\nimport studio_images\nroot=Path(sys.argv[1]);source=Path(sys.argv[2])\nrequest=json.loads((source.parent/'request.json').read_text())\nd=studio_images.import_draft(root,source.read_bytes(),request,provider='codex-imagegen')\nprint(d['id'])`;
 const draftId=execFileSync('python3',['-c',setup,temp,path.join(root,'examples/studio-imagegen-ow/botanist-draft.png')],{env:{...process.env,PYTHONPATH:tools}}).toString().trim();
 const original=fs.readFileSync(path.join(temp,'assets/editor/image-drafts',draftId+'.png'));
 const python=`import sys\nfrom pathlib import Path\nfrom http.server import ThreadingHTTPServer\nimport firered_studio as studio\nimport studio_server as server\nstudio.ROOT=Path(sys.argv[1])\nserver.ROOT=studio.ROOT\noriginal=studio.map_info\ninfo=dict(original('PalletTown'))\nevents=studio.ROOT/'assets/isolated-events.json'\nevents.write_bytes(info['events'].read_bytes())\ninfo['events']=events\nstudio.map_info=lambda name: info if name=='PalletTown' else original(name)\ns=ThreadingHTTPServer(('127.0.0.1',0),server.Handler)\nprint(s.server_port,flush=True)\ns.serve_forever()`;
 const proc=spawn('python3',['-u','-c',python,temp],{env:{...process.env,PYTHONPATH:tools,OPENAI_API_KEY:''},stdio:['ignore','pipe','pipe']});
 let stderr='';proc.stderr.on('data',d=>stderr+=d);
 let browser;
 try{
  const port=await new Promise((resolve,reject)=>{proc.stdout.once('data',d=>resolve(Number(String(d).trim())));proc.once('error',reject);proc.once('exit',c=>reject(Error('Server exited '+c+' '+stderr)));});
  browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1440,height:1100}}),errors=[];page.on('pageerror',e=>{errors.push(e.message);console.error('pageerror:',e.message);});
  await page.goto(`http://127.0.0.1:${port}/studio/`);
  await page.keyboard.press('Control+j');
  await page.waitForFunction(()=>document.querySelector('#ai-ready').textContent.includes('未配置 API 密钥'));
  await page.locator('#ai-gallery').click();
  await page.getByRole('button',{name:'进入像素编辑器精修',exact:true}).click();
  await page.locator('#px-import-dialog').waitFor();
  assert.equal(await page.locator('#px-import-palette').inputValue(),'extract');
  assert.equal(await page.locator('#px-import-cols').inputValue(),'3');
  await page.locator('#px-import-fit').check();
  await page.locator('#px-confirm-import').click();
  const draft=()=>page.evaluate(id=>Object.keys(localStorage).filter(k=>k.startsWith('firered.studio.pixel.v1.')).map(k=>JSON.parse(localStorage.getItem(k)).value).find(v=>v.source_draft===id),draftId);
  let refined=await draft();assert.equal(refined.sprites[0].frames.length,9);
  for(const frame of refined.sprites[0].frames){
   const points=frame.map((color,index)=>color?index:-1).filter(i=>i>=0);assert(points.length>60);
   const ys=points.map(i=>Math.floor(i/16)),xs=points.map(i=>i%16);
   assert(Math.max(...ys)>=29&&Math.max(...ys)<=30);assert(Math.max(...xs)-Math.min(...xs)>=7);
  }
  await page.locator('#px-undo').click();assert.equal((await draft()).sprites[0].frames.length,1);
  await page.locator('#px-redo').click();assert.equal((await draft()).sprites[0].frames.length,9);
  const gridFrames=(await draft()).sprites[0].frames;
  await page.locator('#px-png-file').setInputFiles({name:'ow-source.png',mimeType:'image/png',buffer:original});
  await page.locator('#px-import-dialog').waitFor();await page.locator('#px-import-fit').check();
  await page.locator('#px-import-order').selectOption('ow-rows');await page.locator('#px-import-palette').selectOption('extract');
  await page.locator('#px-confirm-import').click();
  const ordered=[0,3,6,1,2,4,5,7,8].map(i=>gridFrames[i]);
  assert.deepEqual((await draft()).sprites[0].frames,ordered);
  await page.locator('#px-frame').selectOption('1');await page.locator('#px-frame-prev').click();
  assert.deepEqual((await draft()).sprites[0].frames[0],ordered[1]);assert.equal(await page.locator('#px-frame').inputValue(),'0');
  await page.locator('#px-frame-next').click();assert.deepEqual((await draft()).sprites[0].frames,ordered);
  await page.locator('#px-undo').click();assert.deepEqual((await draft()).sprites[0].frames[0],ordered[1]);
  await page.locator('#px-redo').click();assert.deepEqual((await draft()).sprites[0].frames,ordered);
  await page.locator('#px-frame').selectOption('0');
  await page.locator('#px-palette button').nth(15).click();
  await page.locator('#px-canvas').scrollIntoViewIfNeeded();const bounds=await page.locator('#px-canvas').boundingBox();await page.mouse.click(bounds.x+2.5*bounds.width/16,bounds.y+2.5*bounds.height/32);
  assert.equal((await draft()).sprites[0].frames[0][34],15);
  refined=await draft();await page.locator('#px-save').click();await page.waitForFunction(()=>document.querySelector('#px-dirty').textContent==='已保存');
  const saved=JSON.parse(fs.readFileSync(path.join(temp,'assets/editor/tilesets.json'))).tilesets.find(b=>b.id===refined.id);
  assert.deepEqual(saved,refined);assert.deepEqual(fs.readFileSync(path.join(temp,'assets/editor/image-drafts',draftId+'.png')),original);
  await page.reload();await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.locator('#px-bundles').selectOption(refined.id);await page.locator('#px-kind').selectOption('sprites');
  await page.waitForFunction(()=>document.querySelector('#px-frame').options.length===9);
  await page.screenshot({path:path.join(root,'target/studio-real-imagegen-refinement.png'),fullPage:true});
  assert.deepEqual(errors,[]);console.log('Image refinement browser passed: real draft library, extracted shared palette, transparency, nine frames, OW frame conversion, manual reordering, undo/redo, manual pixel edit, save/reload and unchanged original PNG. Generated source comes from actual built-in ImageGen; this test verifies import/refinement without requesting another generation.');
 }finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
