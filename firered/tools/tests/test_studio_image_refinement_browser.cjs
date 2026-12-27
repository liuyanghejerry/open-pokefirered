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
 const setup=`import sys,io\nfrom pathlib import Path\nfrom PIL import Image\nimport studio_images\nroot=Path(sys.argv[1])\nim=Image.new('RGBA',(16,16))\ncolors=[(255,0,128,255),(0,255,255,255),(255,255,0,255),(100,20,240,255)]\nfor n,color in enumerate(colors):\n for y in range(8):\n  for x in range(8):im.putpixel((n%2*8+x,n//2*8+y),color if x or y else (0,0,0,0))\nb=io.BytesIO();im.save(b,format='PNG')\nd=studio_images.import_draft(root,b.getvalue(),dict(name='Color Draft',prompt='Synthetic color-preservation fixture',columns=2,rows=2,frame_width=8,frame_height=8),provider='manual')\nprint(d['id'])`;
 const draftId=execFileSync('python3',['-c',setup,temp],{env:{...process.env,PYTHONPATH:tools}}).toString().trim();
 const original=fs.readFileSync(path.join(temp,'assets/editor/image-drafts',draftId+'.png'));
 const python=`import sys\nfrom pathlib import Path\nfrom http.server import ThreadingHTTPServer\nimport firered_studio as studio\nimport studio_server as server\nstudio.ROOT=Path(sys.argv[1])\nserver.ROOT=studio.ROOT\noriginal=studio.map_info\ninfo=dict(original('PalletTown'))\nevents=studio.ROOT/'assets/isolated-events.json'\nevents.write_bytes(info['events'].read_bytes())\ninfo['events']=events\nstudio.map_info=lambda name: info if name=='PalletTown' else original(name)\ns=ThreadingHTTPServer(('127.0.0.1',0),server.Handler)\nprint(s.server_port,flush=True)\ns.serve_forever()`;
 const proc=spawn('python3',['-u','-c',python,temp],{env:{...process.env,PYTHONPATH:tools,OPENAI_API_KEY:''},stdio:['ignore','pipe','pipe']});
 let stderr='';proc.stderr.on('data',d=>stderr+=d);
 let browser;
 try{
  const port=await new Promise((resolve,reject)=>{proc.stdout.once('data',d=>resolve(Number(String(d).trim())));proc.once('error',reject);proc.once('exit',c=>reject(Error('Server exited '+c+' '+stderr)));});
  browser=await chromium.launch();const page=await browser.newPage(),errors=[];page.on('pageerror',e=>{errors.push(e.message);console.error('pageerror:',e.message);});
  await page.goto(`http://127.0.0.1:${port}/studio/`);
  await page.keyboard.press('Control+j');
  await page.waitForFunction(()=>document.querySelector('#ai-ready').textContent.includes('Images API 未配置'));
  await page.locator('#ai-gallery').click();
  await page.locator('.ai-image').filter({has:page.getByRole('heading',{name:'Color Draft · 草稿',exact:true})}).getByRole('button',{name:'进入像素编辑器精修',exact:true}).click();
  await page.locator('#px-import-dialog').waitFor();
  assert.equal(await page.locator('#px-import-palette').inputValue(),'extract');
  assert.equal(await page.locator('#px-import-cols').inputValue(),'2');
  await page.locator('#px-import-order').selectOption('ow-rows');
  await page.locator('#px-confirm-import').click();
  assert(await page.locator('#px-import-dialog').isVisible());
  await page.getByText('OW 朝向分行转换需要 3×3 精灵帧',{exact:true}).waitFor();
  await page.locator('#px-import-order').selectOption('grid');
  await page.locator('#px-confirm-import').click();
  const draft=()=>page.evaluate(id=>Object.keys(localStorage).filter(k=>k.startsWith('firered.studio.pixel.v1.')).map(k=>JSON.parse(localStorage.getItem(k)).value).find(v=>v.source_draft===id),draftId);
  let refined=await draft();assert.equal(refined.sprites[0].frames.length,4);
  for(const [i,color] of ['#ff0080','#00ffff','#ffff00','#6414f0'].entries()){
   assert.equal(refined.sprites[0].frames[i][0],0);
   assert.equal(refined.palette[refined.sprites[0].frames[i][1]],color);
  }
  await page.locator('#px-undo').click();assert.equal((await draft()).sprites[0].frames.length,1);
  await page.locator('#px-redo').click();assert.equal((await draft()).sprites[0].frames.length,4);
  await page.locator('#px-palette button').nth(15).click();
  const bounds=await page.locator('#px-canvas').boundingBox();await page.mouse.click(bounds.x+2.5*16,bounds.y+2.5*16);
  assert.equal((await draft()).sprites[0].frames[0][18],15);
  refined=await draft();await page.locator('#px-save').click();await page.waitForFunction(()=>document.querySelector('#px-dirty').textContent==='已保存');
  const saved=JSON.parse(fs.readFileSync(path.join(temp,'assets/editor/tilesets.json'))).tilesets.find(b=>b.id===refined.id);
  assert.deepEqual(saved,refined);assert.deepEqual(fs.readFileSync(path.join(temp,'assets/editor/image-drafts',draftId+'.png')),original);
  await page.reload();await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.locator('#px-bundles').selectOption(refined.id);await page.locator('#px-kind').selectOption('sprites');
  await page.waitForFunction(()=>document.querySelector('#px-frame').options.length===4);
  // Reopen the persisted source without replacing any hand-refined pixels.
  await page.locator('#px-open-draft').click();await page.locator('#px-draft-panel').waitFor();
  assert.match(await page.locator('#px-draft-description').textContent(),/2×2 帧/);
  assert.equal(await page.locator('#px-draft-canvas').evaluate(c=>c.width),16);
  await page.locator('#px-draft-grid').uncheck();
  assert.deepEqual(await page.locator('#px-draft-canvas').evaluate(c=>[...c.getContext('2d').getImageData(1,0,1,1).data]),[255,0,128,255]);
  const downloading=page.waitForEvent('download');await page.locator('#px-download-draft').click();const downloaded=await downloading;
  assert.deepEqual(fs.readFileSync(await downloaded.path()),original);
  assert.equal(await page.locator('#px-dirty').textContent(),'已保存');
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(temp,'assets/editor/tilesets.json'))).tilesets.find(b=>b.id===refined.id),refined);
  if(process.env.STUDIO_SCREENSHOT)await page.screenshot({path:process.env.STUDIO_SCREENSHOT,fullPage:true});
  await page.locator('#px-close-draft').click();assert.equal(await page.locator('#px-draft-panel').isVisible(),false);
  await page.locator('#px-png-file').setInputFiles({name:'manual.png',mimeType:'image/png',buffer:original});
  await page.locator('#px-import-dialog').waitFor();assert.equal(await page.locator('#px-import-palette').inputValue(),'current');
  await page.locator('#px-confirm-import').click();assert.deepEqual((await draft()).palette,refined.palette);
  assert.deepEqual(errors,[]);console.log('Image refinement browser passed: real draft library, extracted shared palette, transparency, four frames, undo/redo, manual pixel edit, save/reload and unchanged original PNG. Provider generation not invoked.');
 }finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
