const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch();try{for(const mode of ['same-page','other-page','cleanup-failure','unchanged','server-failure']){
 const context=await browser.newContext(),page=await context.newPage();
 const ids=['undo-first','undo-second'];let proposal;
 await page.route('**/api/studio/assistant-start',r=>r.fulfill({json:{id:'batch-undo-test'}}));
 await page.route('**/api/studio/assistant-job?*',r=>r.fulfill({json:{running:false,proposal}}));
 await page.goto('http://127.0.0.1:8080/studio/');
 proposal=await page.evaluate(async ids=>{const s=await import('/studio/project-draft.js');const drafts=[];for(const id of ids){const value={version:1,id,name:id,palette:Array(16).fill('#000000'),tiles:[],metatiles:[],sprites:[],prefabs:[]};await s.writePixelDraft(id,{value,revision:'new'});drafts.push({table:'assets',id,revision:'new',before:structuredClone(value),value:{...value,name:id+' edited'}});}return {summary:'Batch undo fixture',drafts,images:[],notes:[]};},ids);
 await page.locator('#assistant-open').click();await page.locator('#ai-prompt').fill('Batch undo fixture');await page.locator('#ai-send').click();
 await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
 const read=()=>page.evaluate(async ids=>{const s=await import('/studio/project-draft.js');return Promise.all(ids.map(id=>s.readPixelDraft(id,{observe:false})));},ids);
 const applied=await read();assert.deepEqual(applied.map(d=>d.value.name),ids.map(id=>id+' edited'));

 const other=mode==='other-page'?await context.newPage():null;if(other)await other.goto('http://127.0.0.1:8080/studio/');
 let submitted;
 await page.route('**/api/studio/content-save',async route=>{
  submitted=route.request().postDataJSON();
  if(mode==='server-failure')return route.fulfill({status:409,json:{error:'server version conflict'}});
  if(mode==='same-page'||mode==='other-page')await (other||page).evaluate(async id=>{const s=await import('/studio/project-draft.js');const d=await s.readPixelDraft(id);d.value.name='Later edit';await s.writePixelDraft(id,d);},ids[0]);
  if(mode==='cleanup-failure')await page.evaluate(id=>{const original=Storage.prototype.removeItem;Storage.prototype.removeItem=function(key){if(key==='firered.studio.pixel.v1.'+id)throw Error('cleanup blocked');return original.call(this,key);};},ids[0]);
  await route.fulfill({json:{saved:ids.map(id=>({table:'assets',id,revision:'saved-test'}))}});
 });
 await page.getByRole('button',{name:'保存这组当前草稿',exact:true}).click();
 if(mode==='server-failure'){
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('server version conflict'));
  assert.deepEqual(await read(),applied);assert.equal(await page.getByRole('button',{name:'撤销整组应用',exact:true}).isVisible(),true);
  assert.equal(await page.getByRole('button',{name:'保存这组当前草稿',exact:true}).isVisible(),true);await context.close();continue;
 }
 await page.waitForFunction(()=>/提交的版本已保存|整组已保存/.test(document.querySelector('#ai-progress').textContent));
 assert.deepEqual(submitted.drafts.map(d=>d.value.name),ids.map(id=>id+' edited'));
 const stored=await read();assert.equal(stored[1],null);
 if(mode==='unchanged'){assert.equal(stored[0],null);}else{
  assert.equal(stored[0].value.name,mode==='cleanup-failure'?ids[0]+' edited':'Later edit');
  assert.match(await page.locator('#ai-progress').innerText(),/本机草稿已保留/);
 }
 assert.equal(await page.getByRole('button',{name:'保存这组当前草稿',exact:true}).isVisible(),false);
 assert.equal(await page.getByRole('button',{name:'撤销整组应用',exact:true}).isVisible(),false);
 await context.close();
 }
 console.log('AI save acknowledgement: same-page/other-page edits retained, cleanup failure reported as saved, unchanged drafts cleared, submitted snapshot and receipt finalization verified; mocked server saves/provider.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
