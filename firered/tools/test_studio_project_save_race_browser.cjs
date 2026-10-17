const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch();try{for(const mode of ['edit','other','normal','reject']){
 const context=await browser.newContext(),page=await context.newPage();await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 const add=async id=>{await page.locator('#authoring-kind').selectOption('texts');await page.locator('#authoring-id').fill(id);await page.getByLabel('对话内容',{exact:true}).fill('Save test.$');await page.getByRole('button',{name:'加入草稿',exact:true}).click();};
 await add('Studio_Save_First');await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===1);
 const read=()=>page.evaluate(async()=>(await import('/studio/project-draft.js')).readProjectDraft({observe:false}));const before=await read();
 const other=mode==='other'?await context.newPage():null;if(other)await other.goto('http://127.0.0.1:8080/studio/');let sent;
 await page.route('**/api/studio/content-save',async route=>{
  sent=route.request().postDataJSON();if(mode==='reject')return route.fulfill({status:409,json:{error:'test project conflict'}});
  if(mode==='edit'){await add('Studio_Save_Second');await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===2);}
  if(other)await other.evaluate(async()=>{const s=await import('/studio/project-draft.js');const d=await s.readProjectDraft();d.value.operations.push({action:'create',table:'texts',id:'Studio_Other',value:'Other.$'});await s.writeProjectDraft(d);});
  await route.fulfill({json:{saved:[{table:'project',id:'content',revision:'saved-fixture'}]}});
 });
 await page.locator('#save').click();await page.waitForFunction(()=>/内容整组已保存|test project conflict/.test(document.querySelector('#status').textContent));
 assert.equal(sent.drafts[0].value.operations.length,1);const after=await read();
 if(mode==='normal'){assert.equal(after,null);assert.equal(await page.locator('.authoring-operation').count(),0);}
 else if(mode==='edit'){assert.equal(after.value.operations.length,2);assert(after.history.undo.length>before.history.undo.length);assert.equal(await page.locator('.authoring-operation').count(),2);}
 else if(mode==='other'){assert.equal(after.value.operations[1].id,'Studio_Other');assert.equal(await page.locator('.authoring-operation').count(),1);}
 else {assert.deepEqual(after,before);assert.equal(await page.locator('#save').isEnabled(),true);}
 await context.close();
 }
 console.log('Project direct save: new queued edit/history and other-page edit preserved, normal clear/reopen and server conflict verified. Mock saves, no content writes.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
