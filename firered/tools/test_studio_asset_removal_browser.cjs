const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{assert.equal(process.env.STUDIO_ISOLATED,'1');const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1440,height:1000}}),errors=[];page.on('pageerror',e=>errors.push(e.message));const url=process.env.STUDIO_URL;
try{
 const ids=async()=>((await(await page.request.get(url+'/api/studio/assets')).json()).tilesets).map(v=>v.id);
 await page.goto(url+'/studio/');await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.getByLabel('素材集',{exact:true}).selectOption('remove_unused');await page.waitForFunction(()=>document.querySelector('#px-bundle-name').value==='Unused removal test');
 await Promise.all([new Promise(resolve=>page.once('dialog',async d=>{await d.dismiss();resolve();})),page.locator('#px-remove-bundle').click()]);assert((await ids()).includes('remove_unused'));
 await Promise.all([new Promise(resolve=>page.once('dialog',async d=>{await d.accept();resolve();})),page.locator('#px-remove-bundle').click()]);await page.getByText('素材集已删除',{exact:true}).waitFor();assert(!(await ids()).includes('remove_unused'));
 await page.getByLabel('素材集',{exact:true}).selectOption('remove_bound');await page.waitForFunction(()=>document.querySelector('#px-bundle-name').value==='Bound removal test');
 await page.locator('#px-references').click();await page.locator('#px-references-dialog').waitFor();assert.match(await page.locator('#px-references-list').innerText(),/item_icons.json.*POTION/);assert((await page.locator('#px-references-dialog').boundingBox()).height<450);await page.screenshot({path:process.env.REMOVAL_SCREENSHOT.replace('editor.png','references.png')});await page.getByRole('button',{name:'打开 道具 POTION',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#title').textContent.includes('POTION'));await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#px-bundle-name').value==='Bound removal test');
 let dialogs=0;page.on('dialog',async d=>{dialogs++;await d.dismiss();});await page.locator('#px-remove-bundle').click();await page.getByText(/不能删除仍被引用的素材集/).waitFor();assert((await ids()).includes('remove_bound'));assert.equal(dialogs,0);

 await page.getByLabel('素材集',{exact:true}).selectOption('remove_ai');await page.waitForFunction(()=>document.querySelector('#px-bundle-name').value==='AI removal test');
 let proposal;
 await page.route('**/api/studio/assistant-start',async route=>{
  const response=await page.request.post(url+'/api/studio/content-preview',{data:{plan:{operations:[{tool:'record.remove',target:'assets:remove_ai',args_json:'{}'},{tool:'record.patch',target:'items:ANTIDOTE',args_json:JSON.stringify({path:['icon'],value:'antidote'})}]}}});assert(response.ok(),await response.text());proposal=await response.json();await route.fulfill({json:{id:'asset-removal-ui'}});
 });
 await page.route('**/api/studio/assistant-job?*',route=>route.fulfill({json:{running:false,phase:'方案就绪',proposal}}));
 await page.locator('#assistant-open').click();await page.locator('#ai-prompt').fill('删除当前素材集');await page.locator('#ai-send').click();
 const apply=()=>page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();
 const pending=()=>page.waitForFunction(()=>document.querySelector('#px-dirty').textContent.includes('待删除'));
 await apply();await pending();assert((await ids()).includes('remove_ai'));assert(await page.locator('#px-save').isDisabled());
 assert(await page.locator('.pixel-layout').evaluate(e=>e.inert));
 await page.getByRole('button',{name:'撤销整组应用',exact:true}).click();await page.waitForFunction(()=>!document.querySelector('#px-dirty').textContent.includes('待删除'));
 assert(!(await page.locator('.pixel-layout').evaluate(e=>e.inert)));
 await apply();await pending();await page.reload();await page.getByRole('button',{name:'像素素材',exact:true}).click();await pending();
 if(!await page.locator('#assistant-panel').isVisible())await page.locator('#assistant-open').click();
 await page.getByRole('button',{name:'保存这组当前草稿',exact:true}).click();await page.waitForFunction(()=>document.body.textContent.includes('整组已保存'));
 assert(!(await ids()).includes('remove_ai'));const antidote=await(await page.request.get(url+'/api/studio/record?table=items&id=ANTIDOTE')).json();assert.equal(antidote.value.icon,'antidote');assert.equal(await page.evaluate(()=>localStorage.getItem('firered.studio.pixel.v1.remove_ai')),null);
 assert.notEqual(await page.locator('#px-bundle-name').inputValue(),'AI removal test');
 await page.screenshot({path:process.env.REMOVAL_SCREENSHOT});await page.reload();await page.getByRole('button',{name:'像素素材',exact:true}).click();assert(!(await ids()).includes('remove_unused'));assert((await ids()).includes('remove_bound'));assert.deepEqual(errors,[]);
 console.log('Real UI deletion: cancel preserves, confirmed unused deletion persists, bound asset blocked with reference; assistant apply/undo/reload/save passes. Only generation mocked.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
