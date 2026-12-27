const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1000}}),errors=[];let saves=0;const key=m=>'firered.studio.region-draft.v1.'+m;
page.on('pageerror',e=>errors.push(e.message));
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="regions"]').click();await page.locator('#region-select').selectOption('johto');
 const original=await page.getByLabel('区域名称',{exact:true}).inputValue();
 const rename=async name=>{await page.getByLabel('区域名称',{exact:true}).fill(name);await page.getByLabel('区域名称',{exact:true}).press('Tab');};
 for(let i=1;i<=60;i++)await rename('History '+i);
 const read=m=>page.evaluate(async k=>(await import('/studio/project-draft.js')).readEditorDraft(k),key(m));
 let d=await read('regions');assert.equal(d.history.undo.length,60);assert.equal(d.value.regions.find(r=>r.id==='johto').name,'History 60');
 const indexed=await page.evaluate(k=>JSON.parse(localStorage.getItem(k)).indexed===true,key('regions'));assert.ok(indexed,'large region history must use IndexedDB');
 await page.reload();await page.locator('[data-id="regions"]').click();await page.locator('#region-select').selectOption('johto');await page.locator('#undo').click();assert.equal(await page.getByLabel('区域名称',{exact:true}).inputValue(),'History 59');await page.locator('#redo').click();assert.equal(await page.getByLabel('区域名称',{exact:true}).inputValue(),'History 60');
 await page.getByRole('tab',{name:'玩家地区大地图'}).click();await page.locator('#world-tool').waitFor();await page.waitForFunction(()=>!document.querySelector('.region-toolbar').inert);const worldOriginal=await page.getByLabel('区域名称',{exact:true}).inputValue();await rename('World history');await page.locator('#undo').click();assert.equal(await page.getByLabel('区域名称',{exact:true}).inputValue(),worldOriginal);
 assert.equal((await read('world-maps')).history.redo.length,1);await page.reload();await page.locator('[data-id="regions"]').click();await page.locator('#region-select').waitFor();await page.waitForFunction(()=>!document.querySelector('.region-toolbar').inert);await page.getByRole('tab',{name:'玩家地区大地图'}).click();await page.locator('#world-tool').waitFor();await page.waitForFunction(()=>!document.querySelector('.region-toolbar').inert);await page.locator('#redo').click();assert.equal(await page.getByLabel('区域名称',{exact:true}).inputValue(),'World history');
 await page.locator('#undo').click();await rename('Branched world');assert.ok(await page.locator('#redo').isDisabled());
 const world=await(await page.request.get('http://127.0.0.1:8080/api/studio/world-maps')).json();await page.route('**/api/studio/save-world-maps',r=>{saves++;return r.fulfill({json:{...world,value:r.request().postDataJSON().value}});});await page.locator('#save').click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('区域已保存；'));assert.equal(await read('world-maps'),null);assert.ok(await page.locator('#undo').isDisabled());
 assert.equal((await read('regions')).value.regions.find(r=>r.id==='johto').name,'History 60');assert.equal(saves,1);assert.deepEqual(errors,[]);await page.screenshot({path:'/tmp/studio-region-history.png'});console.log('Region 60-step IndexedDB history, refresh undo/redo, independent atlas history, clean-value redo persistence, branching and mocked save cleanup passed.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
