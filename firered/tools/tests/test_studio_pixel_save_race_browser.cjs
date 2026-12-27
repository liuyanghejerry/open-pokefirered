const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch();try{for(const mode of ['edit','switch','other','normal','reject']){
 const context=await browser.newContext(),page=await context.newPage();await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="assets"]').click();await page.waitForFunction(()=>!document.querySelector('#pixel-editor').inert);
 const oldId=await page.locator('#px-bundles').inputValue();await page.locator('#px-new-bundle').click();await page.waitForFunction(old=>document.querySelector('#px-bundles').value!==old&&document.querySelector('#px-bundle-name').value==='新素材集',oldId);await page.locator('#px-bundle-name').fill('Submitted art');await page.locator('#px-bundle-name').blur();
 const id=await page.locator('#px-bundles').inputValue();
 const read=()=>page.evaluate(async id=>(await import('/studio/project-draft.js')).readPixelDraft(id,{observe:false}),id);
 await read();const other=mode==='other'?await context.newPage():null;if(other)await other.goto('http://127.0.0.1:8080/studio/');
 let submitted;
 await page.route('**/api/studio/save-asset',async route=>{
  submitted=route.request().postDataJSON();
  if(mode==='reject')return route.fulfill({status:409,json:{error:'test server conflict'}});
  if(mode==='edit'){await page.locator('#px-bundle-name').fill('Later drawing');await page.locator('#px-bundle-name').blur();}
  if(mode==='switch'){const oldId=await page.locator('#px-bundles').inputValue();await page.locator('#px-new-bundle').click();await page.waitForFunction(old=>document.querySelector('#px-bundles').value!==old&&document.querySelector('#px-bundle-name').value==='新素材集',oldId);await page.locator('#px-bundle-name').fill('Different bundle');await page.locator('#px-bundle-name').blur();}
  if(other)await other.evaluate(async id=>{const s=await import('/studio/project-draft.js');const d=await s.readPixelDraft(id);d.value.name='Other drawing';await s.writePixelDraft(id,d);},id);
  await route.fulfill({json:{revision:'saved-fixture'}});
 });
 await page.locator('#px-save').click();await page.waitForFunction(()=>/素材.*已保存|test server conflict/.test(document.querySelector('#status').textContent));
 assert.equal(submitted.value.name,'Submitted art');const current=await read();
 if(mode==='normal'){assert.equal(current.revision,'saved-fixture');assert.equal(current.dirty,false);assert.equal(await page.locator('#px-dirty').innerText(),'已保存');}
 else if(mode==='edit'){assert.equal(current.value.name,'Later drawing');assert.equal(current.revision,'new');assert.equal(await page.locator('#px-dirty').innerText(),'未保存草稿');}
 else if(mode==='switch'){assert.equal(await page.locator('#px-bundle-name').inputValue(),'Different bundle');assert.notEqual(await page.locator('#px-bundles').inputValue(),id);assert.equal(current.value.name,'Submitted art');}
 else if(mode==='other'){assert.equal(current.value.name,'Other drawing');assert.equal(await page.locator('#px-bundle-name').inputValue(),'Submitted art');}
 else {assert.equal(current.value.name,'Submitted art');assert.equal(current.revision,'new');assert.equal(await page.locator('#px-save').isEnabled(),true);}
 await context.close();
 }
 console.log('Pixel save: visible edits, bundle switch and other-page draft preserved; normal saved revision/dirty state and server rejection retry verified. Save responses mocked, no asset writes.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
