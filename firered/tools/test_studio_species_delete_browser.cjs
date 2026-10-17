const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1500,height:1000}}),errors=[];page.on('pageerror',e=>errors.push(e.message));const name='STUDIO_BROWSER_DELETE_SPECIES';
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 await page.locator('#authoring-kind').selectOption('pokemon');await page.locator('#authoring-template').selectOption('PIDGEY');await page.locator('#authoring-id').fill(name);await page.getByRole('button',{name:'载入选中内容',exact:true}).click();await page.getByRole('button',{name:'加入草稿',exact:true}).click();
 await page.locator('#authoring-kind').selectOption('pokemon_delete');await page.getByLabel('需要删除的物种',{exact:true}).selectOption(name);
 await page.getByLabel('旧存档替代物种',{exact:true}).selectOption('BULBASAUR');
 await page.getByRole('button',{name:'将物种删除加入草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('请先确认')); 
 await page.getByLabel('清楚旧存档中的该物种将被替换',{exact:true}).check();
 await page.getByLabel('旧存档替代物种',{exact:true}).selectOption('IVYSAUR');assert.equal(await page.getByLabel('清楚旧存档中的该物种将被替换',{exact:true}).isChecked(),false);
 await page.getByLabel('旧存档替代物种',{exact:true}).selectOption('BULBASAUR');await page.getByLabel('清楚旧存档中的该物种将被替换',{exact:true}).check();await page.screenshot({path:'/tmp/studio-species-delete-policy.png'});
 await page.getByRole('button',{name:'将物种删除加入草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('物种删除已加入草稿'));
 assert.equal(await page.getByLabel('需要删除的物种',{exact:true}).locator(`option[value="${name}"]`).count(),0);
 await page.locator('#authoring-kind').selectOption('pokemon');assert.equal(await page.locator(`#authoring-template option[value="${name}"]`).count(),0);
 await page.locator('#undo').click();await page.locator('#redo').click();await page.reload();await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===2);
 await page.getByRole('button',{name:'校验整组',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('校验通过'),{},{timeout:60000});
 let saved;await page.route('**/api/studio/content-save',r=>{saved=r.request().postDataJSON();return r.fulfill({json:{saved:[{table:'project',id:'content',revision:'mock'}]}});});await page.locator('#save').click();await page.waitForFunction(()=>!localStorage.getItem('firered.studio.draft.v1.project.content'));
 assert(saved.drafts[0].value.operations.some(o=>o.action==='delete'&&o.save_policy?.replacement==='BULBASAUR'));assert.deepEqual(errors,[]);console.log('Species delete browser passed: explicit policy, validation, candidates, undo/redo, refresh and mocked save.');
}catch(e){await page.screenshot({path:'/tmp/studio-species-delete-failure.png'});console.error(errors);throw e;}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
