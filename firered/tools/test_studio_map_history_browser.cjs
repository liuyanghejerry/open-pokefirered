const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];page.on('pageerror',e=>errors.push(e.message));let saves=0;
 await page.route('**/api/studio/save-map',r=>{saves++;return r.abort();});
 const key='firered.studio.draft.v1.maps.PalletTown';
 const read=()=>page.evaluate(async key=>(await import('/studio/project-draft.js')).readEditorDraft(key),key);
 const open=async()=>{await page.locator('[data-id="maps"]').click();await page.locator('#search').fill('PalletTown');await page.getByRole('button',{name:'PalletTown',exact:true}).click();await page.waitForFunction(()=>/内容已载入|已恢复未保存草稿/.test(document.querySelector('#status').textContent));await page.locator('#zoom').selectOption('1');};
 try{
  await page.goto('http://127.0.0.1:8080/studio/');await open();
  await page.getByText('调整地图大小',{exact:true}).click();await page.locator('#map-width').fill('128');await page.locator('#map-height').fill('128');await page.locator('#resize-map').click();await page.waitForFunction(()=>document.querySelector('#map').width===2048);await page.getByText('调整地图大小',{exact:true}).click();
  await page.locator('#tool').selectOption('paint');await page.locator('#layer').selectOption('collision');await page.locator('#collision').selectOption('1');
  for(let x=30;x<46;x++)await page.locator('#map').click({position:{x:x*16+8,y:25*16+8}});
  const painted=await read();assert.equal(painted.history.undo.length,17);
  assert.equal(await page.evaluate(k=>JSON.parse(localStorage.getItem(k)).indexed,key),true);
  await page.reload();await open();await page.locator('#undo').click();let d=await read();assert.notDeepEqual(d.value,painted.value);
  await page.reload();await open();await page.locator('#redo').click();d=await read();assert.deepEqual(d.value,painted.value);
  let proposal;
  await page.route('**/api/studio/assistant-start',async route=>{
   const {context}=route.request().postDataJSON();assert(context.drafts.every(d=>!('history' in d)));
   const response=await page.request.post('http://127.0.0.1:8080/api/studio/content-preview',{data:{context,plan:{summary:'Resize map',operations:[{tool:'map.resize',target:'PalletTown',args_json:JSON.stringify({width:127,height:128,fill:12289})}]}}});
   assert(response.ok(),await response.text());proposal=await response.json();await route.fulfill({json:{id:'map-history-ai'}});
  });
  await page.route('**/api/studio/assistant-job?*',r=>r.fulfill({json:{running:false,phase:'方案就绪',proposal}}));
  await page.keyboard.press('Control+j');await page.locator('#ai-prompt').fill('Resize map');await page.locator('#ai-send').click();await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
  assert.equal((await read()).value.width,127);await page.reload();await open();await page.locator('#undo').click();assert.deepEqual((await read()).value,painted.value);
  await page.screenshot({path:'/tmp/studio-map-history.png'});assert.equal(saves,0);assert.deepEqual(errors,[]);
  console.log('Map history: 128x128 resize and 16 real brush strokes, IndexedDB, refresh undo/redo, AI resize with real preview then refresh undo; mocked model, no saves.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
