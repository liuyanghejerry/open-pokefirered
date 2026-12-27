const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch();try{for(const mode of ['edit','switch','other','normal','reject']){
 const context=await browser.newContext({viewport:{width:1500,height:1100}}),page=await context.newPage();await page.goto('http://127.0.0.1:8080/studio/');
 await page.locator('[data-id="maps"]').click();await page.locator('#search').fill('PalletTown');await page.getByRole('button',{name:'PalletTown',exact:true}).click();await page.waitForFunction(()=>/内容已载入|已恢复未保存草稿/.test(document.querySelector('#status').textContent));await page.locator('#zoom').selectOption('1');
 await page.getByText('调整地图大小',{exact:true}).click();await page.locator('#map-width').fill('25');await page.locator('#resize-map').click();await page.waitForFunction(()=>document.querySelector('#map').width===400);
 const key='firered.studio.draft.v1.maps.PalletTown';const read=()=>page.evaluate(async k=>(await import('/studio/project-draft.js')).readEditorDraft(k,{observe:false}),key);const before=await read();assert(before);
 const other=mode==='other'?await context.newPage():null;if(other)await other.goto('http://127.0.0.1:8080/studio/');let sent;
 await page.route('**/api/studio/save-map',async route=>{
  sent=route.request().postDataJSON();if(mode==='reject')return route.fulfill({status:409,json:{error:'test map conflict'}});
  if(mode==='edit'){await page.locator('#map-width').fill('26');await page.locator('#resize-map').click();await page.waitForFunction(()=>document.querySelector('#map').width===416);}
  if(mode==='switch')await page.locator('[data-id="assets"]').click();
  if(other)await other.evaluate(async k=>{const s=await import('/studio/project-draft.js');const d=await s.readEditorDraft(k);d.testMarker='other page';await s.writeEditorDraft(k,d);},key);
  await route.fulfill({json:{revision:'saved-map-fixture'}});
 });
 await page.locator('#save').click();await page.waitForFunction(()=>/提交的版本已保存|已保存；构建|test map conflict/.test(document.querySelector('#status').textContent));
 assert.equal(sent.id,'PalletTown');assert.equal(sent.revision,before.revision);const after=await read();
 if(mode==='normal'){assert.equal(after,null);assert.equal(await page.locator('#dirty').innerText(),'已保存');assert.equal(await page.locator('#undo').isDisabled(),true);}
 else {assert(after);assert.equal(after.revision,before.revision);if(mode==='edit'){assert.notDeepEqual(after.value,before.value);assert(after.history.undo.length>before.history.undo.length);}else if(mode==='other')assert.equal(after.testMarker,'other page');else assert.deepEqual(after,before);}
 await context.close();
 }
 console.log('Map save: edits/history, target switch and other-page drafts retained; unchanged cleanup and server conflict verified. Mock saves, no map writes.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
