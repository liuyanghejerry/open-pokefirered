const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{
 const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];page.on('pageerror',e=>errors.push(e.message));let saves=0;
 await page.route('**/api/studio/save-asset',r=>{saves++;return r.abort();});
 const open=async()=>{await page.locator('[data-id="assets"]').click();await page.waitForFunction(()=>!document.querySelector('#pixel-editor').inert);};
 const read=()=>page.evaluate(async()=>{const s=await import('/studio/project-draft.js');return s.readPixelDraft(document.querySelector('#px-bundles').value);});
 try{
  await page.goto('http://127.0.0.1:8080/studio/');await open();
  const value=await page.evaluate(()=>{const b=StudioPixels.blank('Frame editing');b.sprites=[{id:'poses',name:'Three poses',width:16,height:32,fps:6,frames:[4,5,6].map((ink,n)=>{const a=Array(512).fill(0);a[n]=ink;return a;})}];return b;});
  await page.locator('#px-json-file').setInputFiles({name:'frames.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(value))});
  await page.waitForFunction(()=>document.querySelector('#px-bundle-name').value==='Frame editing');await page.locator('#px-kind').selectOption('sprites');await page.locator('#px-frame').selectOption('1');
  const rgba=()=>page.locator('#px-canvas').evaluate(c=>Array.from(c.getContext('2d').getImageData(0,0,3,1).data));
  const raw=await rgba();assert.equal(raw[3],0);assert.equal(raw[7],255);assert.equal(raw[11],0);
  await page.locator('#px-onion').check();const onion=await rgba();assert(onion[0]>onion[2]);assert(onion[10]>onion[8]);assert(onion[3]>0&&onion[3]<255);assert.deepEqual(onion.slice(4,8),raw.slice(4,8));
  assert.deepEqual((await read()).value.sprites[0].frames,value.sprites[0].frames);
  const download=page.waitForEvent('download');await page.locator('#px-png').click();const png=fs.readFileSync(await(await download).path()).toString('base64');
  const exported=await page.evaluate(async png=>{const im=new Image();im.src='data:image/png;base64,'+png;await im.decode();const c=document.createElement('canvas');c.width=im.width;c.height=im.height;const ctx=c.getContext('2d');ctx.drawImage(im,0,0);return {width:im.width,pixels:Array.from(ctx.getImageData(16,0,3,1).data)};},png);
  assert.equal(exported.width,48);assert.deepEqual(exported.pixels,raw);
  await page.locator('#px-frame-left').click();let d=await read();assert.deepEqual(d.value.sprites[0].frames,[value.sprites[0].frames[1],value.sprites[0].frames[0],value.sprites[0].frames[2]]);assert.equal(await page.locator('#px-frame').inputValue(),'0');
  await page.locator('#px-undo').click();await page.locator('#px-frame').selectOption('1');await page.locator('#px-delete-frame').click();assert.equal((await read()).value.sprites[0].frames.length,2);
  await page.reload();await open();assert(await page.locator('#px-onion').isChecked());await page.locator('#px-undo').click();assert.equal((await read()).value.sprites[0].frames.length,3);
  await page.locator('#px-npc-id').fill('OBJ_EVENT_GFX_STUDIO_FRAME_TEST');await page.locator('#px-register-npc').click();const bound=(await read()).value;
  await page.locator('#px-delete-frame').click();assert.match(await page.locator('#status').innerText(),/取消外观注册/);assert.deepEqual((await read()).value,bound);
  await page.locator('#px-add-frame').click();assert.deepEqual((await read()).value,bound);
  await page.locator('#px-unregister-npc').click();await page.locator('#px-delete-frame').click();await page.locator('#px-delete-frame').click();assert.equal((await read()).value.sprites[0].frames.length,1);assert(await page.locator('#px-delete-frame').isDisabled());
  await page.locator('#px-undo').click();await page.locator('#px-frame').selectOption('0');await page.locator('#px-frame-right').click();assert.equal(await page.locator('#px-frame').inputValue(),'1');
  await page.locator('#px-width').fill('32');await page.locator('#px-height').fill('32');await page.locator('#px-resize').click();await page.locator('#px-resource-kind').selectOption('species_icon');await page.locator('#px-resource-target').fill('PIDGEY');await page.locator('#px-register-resource').click();
  const icon=(await read()).value;await page.locator('#px-add-frame').click();assert.match(await page.locator('#status').innerText(),/取消图片绑定/);assert.deepEqual((await read()).value,icon);
  await page.locator('#px-delete-frame').click();assert.equal((await read()).value.sprites[0].frames.length,1);assert.equal((await read()).value.sprites[0].resource.kind,'species_icon');
  await page.locator('#px-ow').click();assert.equal((await read()).value.sprites[0].frames.length,1);
  await page.screenshot({path:'/tmp/studio-pixel-frames.png'});assert.equal(saves,0);assert.deepEqual(errors,[]);
  console.log('Pixel frames: colored previous/next onion, exact PNG export without onion, reorder/delete, refresh undo, registration frame guards and last-frame protection; no saves.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
