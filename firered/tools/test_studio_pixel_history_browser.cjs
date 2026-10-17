const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch(),context=await browser.newContext({viewport:{width:1500,height:1100}}),page=await context.newPage(),errors=[];
 page.on('pageerror',e=>errors.push(e.message));let saves=0;
 await page.route('**/api/studio/save-asset',r=>{saves++;return r.abort();});
 const open=async()=>{await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.waitForFunction(()=>!document.querySelector('#pixel-editor').inert);};
 const read=()=>page.evaluate(async()=>{const s=await import('/studio/project-draft.js');return s.readPixelDraft(document.querySelector('#px-bundles').value);});
 try{
  await page.goto('http://127.0.0.1:8080/studio/');await open();
  const value=await page.evaluate(()=>{const b=StudioPixels.blank('Large animation history');b.sprites=[{id:'large',name:'Large',width:64,height:64,fps:6,frames:Array.from({length:64},()=>Array(4096).fill(0))}];return b;});
  await page.locator('#px-json-file').setInputFiles({name:'large.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(value))});
  await page.waitForFunction(()=>document.querySelector('#px-bundle-name').value==='Large animation history');
  await page.locator('#px-kind').selectOption('sprites');await page.locator('#px-frame').selectOption('63');await page.locator('#px-zoom').selectOption('4');
  await page.locator('#px-palette button').nth(4).click();
  await page.locator('#px-canvas').click({position:{x:2,y:2}});
  let d=await read();assert.equal(d.value.sprites[0].frames[63][0],4);assert.equal(d.history.undo.length,1);
  assert.equal(await page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value)).indexed),true);
  await page.reload();await open();assert.equal(await page.locator('#px-frame').inputValue(),'63');assert.equal(await page.locator('#px-zoom').inputValue(),'4');
  await page.locator('#px-undo').click();d=await read();assert.equal(d.value.sprites[0].frames[63][0],0);
  await page.reload();await open();await page.locator('#px-redo').click();d=await read();assert.equal(d.value.sprites[0].frames[63][0],4);
  await page.locator('#px-undo').click();await page.locator('#px-palette button').nth(5).click();await page.locator('#px-canvas').click({position:{x:6,y:2}});
  d=await read();assert.equal(d.history.redo.length,0);assert.equal(d.value.sprites[0].frames[63][0],0);assert.equal(d.value.sprites[0].frames[63][1],5);
  let proposal;
  await page.route('**/api/studio/assistant-start',async route=>{
   const {context}=route.request().postDataJSON();assert.equal(context.table,'assets');assert(context.drafts.every(d=>!('history' in d)&&!('view' in d)));
   const next=structuredClone(context.value);next.sprites[0].frames[63][2]=6;
   const response=await page.request.post('http://127.0.0.1:8080/api/studio/content-preview',{data:{context,plan:{summary:'Pixel AI draft',operations:[{tool:'assets.replace',target:next.id,args_json:JSON.stringify({value:next})}]}}});
   assert(response.ok(),await response.text());proposal=await response.json();await route.fulfill({json:{id:'pixel-history-ai'}});
  });
  await page.route('**/api/studio/assistant-job?*',route=>route.fulfill({json:{running:false,phase:'方案就绪',proposal}}));
  await page.keyboard.press('Control+j');await page.locator('#ai-prompt').fill('Edit one pixel');await page.locator('#ai-send').click();
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
  d=await read();assert.equal(d.value.sprites[0].frames[63][2],6);
  await page.reload();await open();await page.locator('#px-undo').click();d=await read();assert.equal(d.value.sprites[0].frames[63][2],0);assert.equal(d.value.sprites[0].frames[63][1],5);
  await page.locator('#px-redo').click();d=await read();assert.equal(d.value.sprites[0].frames[63][2],6);
  await page.screenshot({path:'/tmp/studio-pixel-history-large.png'});
  // The visible editor remains stale while another tab updates its storage.
  const activeId=await page.locator('#px-bundles').inputValue();
  const other=await page.context().newPage();await other.goto('http://127.0.0.1:8080/studio/');
  await page.keyboard.press('Control+j');await page.locator('#ai-prompt').fill('Edit one pixel again');await page.locator('#ai-send').click();
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).waitFor();
  await other.evaluate(async id=>{const s=await import('/studio/project-draft.js');const d=await s.readPixelDraft(id);d.value.name='Other page kept';await s.writePixelDraft(id,d);},activeId);
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('另一个页面'));
  assert.equal(await page.locator('#px-bundle-name').inputValue(),'Large animation history');
  const kept=await other.evaluate(async id=>(await(await import('/studio/project-draft.js')).readPixelDraft(id)).value.name,activeId);assert.equal(kept,'Other page kept');
  await other.close();
  assert.equal(saves,0);assert.deepEqual(errors,[]);
  console.log('Large pixel history: actual import/paint, IndexedDB, frame/zoom recovery, undo/reload/redo, branch reset, AI asset apply then reload/undo/redo; real proposal validation, mocked provider, no saves.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
