const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1500,height:1000}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#authoring-kind').selectOption('items');
 for(const [template,id] of [['REPEL','STUDIO_BROWSER_REPEL'],['ESCAPE_ROPE','STUDIO_BROWSER_ESCAPE'],['RARE_CANDY','STUDIO_BROWSER_CANDY']]){
  await page.locator('#authoring-id').fill(id);await page.locator('#authoring-template').selectOption(template);await page.getByRole('button',{name:'载入选中内容',exact:true}).click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
  if(template==='REPEL'){await page.getByLabel('持续步数',{exact:true}).fill('137');await page.getByLabel('成功后消耗道具',{exact:true}).uncheck();}
  if(template==='ESCAPE_ROPE'){await page.getByLabel('允许地图（可多选）',{exact:true}).selectOption('MtMoon_1F');}
  if(template==='RARE_CANDY')assert.equal(await page.getByLabel('使用效果',{exact:true}).inputValue(),'level_up');
  await page.getByRole('button',{name:'加入草稿',exact:true}).click();
 }
 await page.getByRole('button',{name:'校验整组',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('校验通过'),{},{timeout:60000});
 await page.reload();await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===3);
 const draft=await page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.draft.v1.project.content')));assert.equal(draft.value.operations[0].value.studio_effect.steps,137);assert.equal(draft.value.operations[0].value.studio_effect.consume,false);assert.deepEqual(draft.value.operations[1].value.studio_effect.maps,['MtMoon_1F']);
 await page.locator('#authoring-kind').selectOption('items');await page.locator('#authoring-template').selectOption('STUDIO_BROWSER_ESCAPE');await page.locator('#authoring-action').selectOption('put');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.screenshot({path:'/tmp/studio-field-items-authoring.png'});
 let saved;await page.route('**/api/studio/content-save',route=>{saved=route.request().postDataJSON();return route.fulfill({json:{saved:[{table:'project',id:'content',revision:'mock'}]}});});await page.locator('#save').click();await page.waitForFunction(()=>!localStorage.getItem('firered.studio.draft.v1.project.content'));assert.equal(saved.drafts[0].value.operations.length,3);assert.deepEqual(errors,[]);
 console.log('Field-item UI passed: templates, duration, allowed maps, reusable rules, validation, recovery, mocked save.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
