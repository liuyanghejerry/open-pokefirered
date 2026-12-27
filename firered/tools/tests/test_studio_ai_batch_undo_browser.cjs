const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage();try{
 const ids=['undo-first','undo-second'];let proposal;
 await page.route('**/api/studio/assistant-start',r=>r.fulfill({json:{id:'batch-undo-test'}}));
 await page.route('**/api/studio/assistant-job?*',r=>r.fulfill({json:{running:false,proposal}}));
 await page.goto('http://127.0.0.1:8080/studio/');
 proposal=await page.evaluate(async ids=>{const s=await import('/studio/project-draft.js');const drafts=[];for(const id of ids){const value={version:1,id,name:id,palette:Array(16).fill('#000000'),tiles:[],metatiles:[],sprites:[],prefabs:[]};await s.writePixelDraft(id,{value,revision:'new'});drafts.push({table:'assets',id,revision:'new',before:structuredClone(value),value:{...value,name:id+' edited'}});}return {summary:'Batch undo fixture',drafts,images:[],notes:[]};},ids);
 await page.locator('#assistant-open').click();await page.locator('#ai-prompt').fill('Batch undo fixture');await page.locator('#ai-send').click();
 await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
 const read=()=>page.evaluate(async ids=>{const s=await import('/studio/project-draft.js');return Promise.all(ids.map(id=>s.readPixelDraft(id,{observe:false})));},ids);
 const applied=await read();assert.deepEqual(applied.map(d=>d.value.name),ids.map(id=>id+' edited'));
 // Fail the second undo write in both small-storage and IndexedDB marker paths.
 await page.evaluate(id=>{window.originalSet=Storage.prototype.setItem;Storage.prototype.setItem=function(key,value){if(key==='firered.studio.pixel.v1.'+id)throw Error('injected undo failure');return originalSet.call(this,key,value);};},ids[1]);
 await page.getByRole('button',{name:'撤销整组应用',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('整组撤销失败'));
 assert.deepEqual(await read(),applied);assert.equal(await page.getByRole('button',{name:'撤销整组应用',exact:true}).isVisible(),true);
 await page.evaluate(()=>{Storage.prototype.setItem=originalSet;});
 await page.getByRole('button',{name:'撤销整组应用',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已恢复应用前草稿'));
 assert.deepEqual((await read()).map(d=>d.value.name),ids);assert((await read()).every(d=>!d.history));
 console.log('Actual assistant multi-target apply, failed second undo restoration of full snapshots/history, retained receipt and successful retry passed; fixture proposal, no model or server saves.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
