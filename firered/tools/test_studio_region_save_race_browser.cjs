const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch();try{for(const view of ['regions','world-maps'])for(const mode of ['before','during','normal']){
 const context=await browser.newContext(),page=await context.newPage(),other=await context.newPage();for(const p of [page,other])await p.goto('http://127.0.0.1:8080/studio/');
 await page.locator('[data-id="regions"]').click();await page.waitForFunction(()=>!document.querySelector('.region-toolbar').inert);
 if(view==='world-maps'){await page.getByRole('tab',{name:'玩家地区大地图'}).click();await page.locator('#world-tool').waitFor();await page.waitForFunction(()=>!document.querySelector('.region-toolbar').inert);}
 await page.getByLabel('区域名称',{exact:true}).fill('Submitted region');await page.getByLabel('区域名称',{exact:true}).press('Tab');
 const key='firered.studio.region-draft.v1.'+view;const read=()=>page.evaluate(async k=>(await import('/studio/project-draft.js')).readEditorDraft(k,{observe:false}),key);const before=await read();assert(before.history.undo.length);
 const update=()=>other.evaluate(async k=>{const s=await import('/studio/project-draft.js');const d=await s.readEditorDraft(k);d.value.regions[0].name='Other region';await s.writeEditorDraft(k,d);},key);
 let requests=0;await page.route('**/api/studio/save-'+view,async route=>{requests++;if(mode==='during')await update();await route.fulfill({json:{value:route.request().postDataJSON().value,revision:'saved-fixture'}});});
 if(mode==='before')await update();await page.locator('#save').click();await page.waitForFunction(()=>/另一个页面|区域已保存；|提交的区域版本已保存/.test(document.querySelector('#status').textContent));
 assert.equal(requests,mode==='before'?0:1);const after=await read();
 if(mode==='normal'){assert.equal(after,null);assert.equal(await page.locator('#undo').isDisabled(),true);}
 else {assert.equal(after.value.regions[0].name,'Other region');assert.equal(after.revision,before.revision);assert.equal(await page.getByLabel('区域名称',{exact:true}).inputValue(),'Submitted region');assert.equal(await page.locator('#undo').isEnabled(),true);}
 assert.equal(await page.locator('.region-toolbar').evaluate(e=>e.inert),false);await context.close();
 }
 console.log('Both region views: pre-submit conflict blocks request; other-page edit during save preserves storage, visible draft/history; normal cleanup and UI unlock passed. Mock saves only.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
