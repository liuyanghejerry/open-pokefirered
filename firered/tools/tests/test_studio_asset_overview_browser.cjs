// Capture editor context without a model call; the Python suite verifies the rendered sheets.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1000}}),requests=[],errors=[];let saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/assistant-start',r=>{requests.push(r.request().postDataJSON());return r.fulfill({status:400,json:{error:'Captured overview context'}});});for(const route of ['content-save','save-asset'])await page.route('**/api/studio/'+route,r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="assets"]').click();await page.waitForFunction(()=>!document.querySelector('#pixel-editor').inert);
 // Use the existing real three-frame fixture; no formal asset is saved.
 await page.locator('#px-json-file').setInputFiles('firered/examples/ai-sprite-sheet-vision/asset.json');await page.waitForFunction(()=>document.querySelector('#px-bundle-name').value==='Visual review sample');
 const before=await page.evaluate(async()=> (await(await import('/studio/project-draft.js')).readPixelDraft(document.querySelector('#px-bundles').value)).value);
 await page.locator('#assistant-open').click();await page.getByLabel('附带当前素材集总览（精灵展示首帧）',{exact:true}).check();await page.locator('#ai-prompt').fill('检查整个素材集');await page.locator('#ai-send').click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('Captured overview context'));
 assert.equal(requests.length,1);assert.equal(requests[0].context.asset_overview,true);assert.deepEqual(requests[0].context.value,before);assert.equal(requests[0].context.table,'assets');
 await page.getByLabel('附带当前素材集总览（精灵展示首帧）',{exact:true}).uncheck();await page.locator('#ai-send').click();await page.waitForFunction(()=>!document.querySelector('#ai-send').disabled);assert.equal(requests.length,2);assert.equal(requests[1].context.asset_overview,undefined);
 await page.getByLabel('附带当前素材集总览（精灵展示首帧）',{exact:true}).check();await page.locator('#ai-close').click();await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#assistant-open').click();await page.locator('#ai-send').click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('取消素材集总览'));assert.equal(requests.length,2);
 assert.equal(saves,0);assert.deepEqual(errors,[]);await page.screenshot({path:'/tmp/studio-asset-overview-context.png'});console.log(JSON.stringify({checks:['explicit overview option','exact unsaved bundle retained','unchecked option omitted','wrong editor rejected without model request'],saves,errors}));
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
