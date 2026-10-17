const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1500,height:1050}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 await page.locator('#authoring-kind').selectOption('texts');await page.locator('#authoring-id').fill('Studio_Rename_Text');await page.getByLabel('对话内容',{exact:true}).fill('Renamed greeting!$');await page.getByRole('button',{name:'加入草稿',exact:true}).click();
 await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-id').fill('Studio_Rename_Script');await page.locator('.authoring-step select').nth(1).selectOption('msgbox');await page.getByPlaceholder('文本标识',{exact:true}).fill('Studio_Rename_Text');await page.getByRole('button',{name:'加入草稿',exact:true}).click();
 for(const [table,old,next] of [['texts','Studio_Rename_Text','Studio_Renamed_Text'],['scripts','Studio_Rename_Script','Studio_Renamed_Script']]){
  await page.locator('#authoring-kind').selectOption(table);await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption(old);await page.getByRole('button',{name:'载入选中内容',exact:true}).click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
  if(table==='scripts')assert.equal(await page.getByPlaceholder('文本标识',{exact:true}).inputValue(),'Studio_Renamed_Text');
  await page.getByText('重命名与引用迁移',{exact:true}).click();await page.getByLabel('新内容标识',{exact:true}).fill(next);await page.getByRole('button',{name:'重命名内容',exact:true}).click();
  await page.waitForFunction(id=>document.querySelector('#authoring-id').value===id,next);
 }
 assert.equal(await page.locator('.authoring-operation').count(),4);
 assert.equal(await page.locator('.authoring-script').first().getAttribute('data-label'),'Studio_Renamed_Script');
 await page.getByRole('button',{name:'校验整组',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('校验通过'),{},{timeout:60000});
 await page.locator('#undo').click();assert.equal(await page.locator('.authoring-operation').count(),3);await page.locator('#redo').click();
 await page.reload();await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===4);
 await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('Studio_Renamed_Script');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 assert.equal(await page.getByPlaceholder('文本标识',{exact:true}).inputValue(),'Studio_Renamed_Text');
 await page.screenshot({path:'/tmp/studio-narrative-rename-browser.png'});
 let saved;await page.route('**/api/studio/content-save',route=>{saved=route.request().postDataJSON();return route.fulfill({json:{saved:[{table:'project',id:'content',revision:'mock'}]}});});await page.locator('#save').click();await page.waitForFunction(()=>!localStorage.getItem('firered.studio.draft.v1.project.content'));assert.equal(saved.drafts[0].value.operations[3].new_id,'Studio_Renamed_Script');assert.deepEqual(errors,[]);
 console.log('Narrative rename browser passed: text and script rename, projected references/entry, validation, undo/redo, reload, mocked save.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
