const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),context=await browser.newContext(),a=await context.newPage(),b=await context.newPage();
try{
 for(const page of [a,b]){await page.goto('http://127.0.0.1:8080/studio/');await page.evaluate(async()=>{window.drafts=await import('/studio/project-draft.js');});}
 const key='firered.studio.test.concurrent';
 const read=p=>p.evaluate(k=>drafts.readEditorDraft(k),key);
 const write=(p,value)=>p.evaluate(async({key,value})=>{try{await drafts.writeEditorDraft(key,value);return null;}catch(e){return e.message;}},{key,value});
 assert.equal(await read(a),null);assert.equal(await read(b),null);
 assert.equal(await write(a,{value:'first'}),null);assert.deepEqual(await b.evaluate(k=>drafts.readEditorDraft(k,{observe:false}),key),{value:'first'});assert.match(await b.evaluate(async k=>{try{await drafts.readEditorDraft(k,{checkVersion:true});return '';}catch(e){return e.message;}},key),/另一个页面/);assert.match(await write(b,{value:'stale'}),/另一个页面/);assert.deepEqual(await read(a),{value:'first'});
 assert.deepEqual(await read(b),{value:'first'});assert.equal(await write(b,{value:'second'}),null);assert.match(await write(a,null),/另一个页面/);assert.deepEqual(await read(a),{value:'second'});
 // Two editors that read the same baseline cannot both win a simultaneous write.
 await read(b);const outcomes=await Promise.all([write(a,{value:'race-a'}),write(b,{value:'race-b'})]);assert.equal(outcomes.filter(v=>v===null).length,1);assert.equal(outcomes.filter(v=>v?.includes('另一个页面')).length,1);
 await read(a);assert.equal(await write(a,{value:'x'.repeat(1100000)}),null);await read(b);await read(a);assert.equal(await write(b,{value:'x'.repeat(1100000)}),null);assert.equal(await write(a,{value:'y'.repeat(1100000)}),null);assert.match(await write(b,{value:'z'.repeat(1100000)}),/另一个页面/);assert.equal((await read(b)).value[0],'y');
 // Failed local marker commit must leave the previous large payload readable.
 await a.evaluate(k=>{window.oldSet=Storage.prototype.setItem;Storage.prototype.setItem=function(key,value){if(key===k)throw Error('test marker failure');return oldSet.call(this,key,value);};},key);
 assert.match(await write(a,{value:'broken'.repeat(200000)}),/test marker failure/);
 await a.evaluate(()=>{Storage.prototype.setItem=oldSet;});assert.equal((await read(a)).value[0],'y');
 assert.equal(await write(a,null),null);assert.equal(await read(a),null);
 // Listing assets must not rebase a stale pixel editor.
 await a.evaluate(()=>drafts.readPixelDraft('concurrency-test'));await b.evaluate(()=>drafts.readPixelDraft('concurrency-test'));
 await a.evaluate(()=>drafts.writePixelDraft('concurrency-test',{value:{id:'concurrency-test',name:'new'}}));
 await b.evaluate(()=>drafts.pixelDrafts());
 const conflict=await b.evaluate(async()=>{try{await drafts.writePixelDraft('concurrency-test',{value:{id:'concurrency-test',name:'stale'}});return '';}catch(e){return e.message;}});assert.match(conflict,/另一个页面/);
 await b.evaluate(async()=>{await drafts.readPixelDraft('concurrency-test');await drafts.writePixelDraft('concurrency-test',null);});
 // A failed batch must not touch its failing or unattempted targets.
 const batchKeys=['firered.studio.test.batch.a','firered.studio.test.batch.b','firered.studio.test.batch.c'];
 await a.evaluate(async keys=>{for(const key of keys){await drafts.readEditorDraft(key);await drafts.writeEditorDraft(key,{value:'original'});}},batchKeys);
 const batchFailure=await a.evaluate(async keys=>{
  const {persistDraftBatch}=await import('/studio/project-draft.js');const calls=[];
  try{await persistDraftBatch(keys.map(id=>({target:{id},value:{value:'changed'},previous:{value:'original'}})),async(d,value)=>{calls.push([d.id,value.value]);if(d.id===keys[1])throw Error('injected failure');await drafts.writeEditorDraft(d.id,value);});}catch(e){return {message:e.message,calls};}
 },batchKeys);
 assert.match(batchFailure.message,/injected failure/);assert.deepEqual(batchFailure.calls,[[batchKeys[0],'changed'],[batchKeys[1],'changed'],[batchKeys[0],'original']]);
 // Another page can edit a target before rollback. Preserve that edit,
 // report its conflict, and still roll back the remaining successful targets.
 await a.exposeFunction('editBatchFromOtherPage',async()=>b.evaluate(async key=>{await drafts.readEditorDraft(key);await drafts.writeEditorDraft(key,{value:'other page'});},batchKeys[1]));
 const rollbackFailure=await a.evaluate(async keys=>{
  const {persistDraftBatch}=await import('/studio/project-draft.js');
  try{await persistDraftBatch(keys.map(id=>({target:{id},value:{value:'changed'},previous:{value:'original'}})),async(d,value)=>{if(d.id===keys[2]){await window.editBatchFromOtherPage();throw Error('later failure');}await drafts.writeEditorDraft(d.id,value);});}catch(e){return e.message;}
 },batchKeys);
 assert.match(rollbackFailure,/部分草稿无法恢复/);assert.match(rollbackFailure,/later failure/);
 const finalBatch=await a.evaluate(async keys=>Promise.all(keys.map(k=>drafts.readEditorDraft(k,{observe:false}))),batchKeys);assert.deepEqual(finalBatch.map(d=>d.value),['original','other page','original']);
 // Exercise two real content-editor forms, not only the storage API.
 // Open both empty forms before editing either; otherwise tab B correctly
 // offers recovery of tab A's unsubmitted form instead of enabling a new form.
 for(const page of [a,b]){await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);}
 for(const [page,id]of [[a,'Studio_Tab_First'],[b,'Studio_Tab_Second']]){
  await page.locator('#authoring-kind').selectOption('texts');await page.locator('#authoring-id').fill(id);await page.getByLabel('对话内容',{exact:true}).fill('A tab draft.$');
 }
 await a.getByRole('button',{name:'加入草稿',exact:true}).click();await a.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===1);
 let aiContext;
 await b.route('**/api/studio/assistant-start',async route=>{aiContext=route.request().postDataJSON().context;await route.fulfill({status:400,contentType:'application/json',body:JSON.stringify({error:'context-only test'})});});
 await b.locator('#assistant-open').click();await b.locator('#ai-prompt').fill('Read current drafts');await b.locator('#ai-send').click();
 await b.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('context-only test'));
 assert.equal(aiContext.drafts.find(d=>d.table==='project').value.operations[0].id,'Studio_Tab_First');await b.locator('#ai-close').click();
 await b.getByRole('button',{name:'加入草稿',exact:true}).click();await b.waitForFunction(()=>document.querySelector('#status').textContent.includes('另一个页面'));
 assert.match(await b.locator('.authoring-operation').innerText(),/Studio_Tab_Second/);assert.equal(await b.getByRole('button',{name:'保存当前内容',exact:true}).isDisabled(),true);
 const persisted=await a.evaluate(()=>drafts.readProjectDraft());assert.equal(persisted.value.operations[0].id,'Studio_Tab_First');
 const downloading=b.waitForEvent('download');await b.getByRole('button',{name:'导出草稿',exact:true}).click();const exported=JSON.parse(require('node:fs').readFileSync(await(await downloading).path(),'utf8'));assert.equal(exported.value.operations[0].id,'Studio_Tab_Second');
 await b.screenshot({path:'/tmp/studio-draft-tab-conflict.png'});
 // Recover the exported losing draft through the supported package importer.
 await b.reload();await b.locator('[data-id="project"]').click();await b.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await b.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===1);
 assert.match(await b.locator('.authoring-operation').innerText(),/Studio_Tab_First/);
 const upload=()=>b.getByLabel('导入内容包文件',{exact:true}).setInputFiles({name:'studio-content-draft.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(exported))});
 await upload();const panel=b.locator('.content-package-review');await panel.getByRole('button',{name:'加入整组草稿',exact:true}).waitFor();await b.waitForFunction(()=>!document.querySelector('.content-package-review button').disabled);
 await panel.getByRole('button',{name:'加入整组草稿',exact:true}).click();await b.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===2);
 const recovered=await b.evaluate(async()=>await(await import('/studio/project-draft.js')).readProjectDraft());assert.deepEqual(recovered.value.operations.map(o=>o.id),['Studio_Tab_First','Studio_Tab_Second']);
 await b.locator('#undo').click();await b.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===1);await b.locator('#redo').click();await b.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===2);
 await upload();await panel.getByText('发现冲突，未修改当前草稿。',{exact:true}).waitFor();assert.equal(await panel.getByRole('button',{name:'加入整组草稿',exact:true}).isDisabled(),true);assert.equal(await b.locator('.authoring-operation').count(),2);
 await b.screenshot({path:'/tmp/studio-draft-tab-recovered.png'});
 console.log('Cross-page stale write/delete, simultaneous writers, large payload versions, failed marker atomicity reload, exported conflict recovery, whole-batch undo/redo overlapping reimport protection, failed batch rollback and concurrent edit preservation passed.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
