const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1500,height:1000}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 await page.locator('#authoring-kind').selectOption('items');await page.locator('#authoring-id').fill('STUDIO_BROWSER_BALL');await page.locator('#authoring-template').selectOption('NET_BALL');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();
 assert.equal(await page.getByLabel('倍率规则',{exact:true}).inputValue(),'net');await page.getByLabel('显示名称',{exact:true}).fill('STUDIO BALL');await page.getByLabel('基础倍率（十分之一倍）',{exact:true}).fill('12');await page.getByLabel('条件倍率 / 上限',{exact:true}).fill('45');await page.getByLabel('投球动画来源',{exact:true}).selectOption('GREAT_BALL');await page.getByRole('button',{name:'加入草稿',exact:true}).click();
 await page.getByRole('button',{name:'校验整组',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('校验通过'),{},{timeout:60000});
 await page.reload();await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===1);
 const draft=await page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.draft.v1.project.content')));assert.equal(draft.value.operations[0].value.studio_effect.bonus,45);assert.equal(draft.value.operations[0].value.studio_effect.art_source,'GREAT_BALL');
 await page.locator('#authoring-kind').selectOption('items');await page.locator('#authoring-template').selectOption('STUDIO_BROWSER_BALL');await page.locator('#authoring-action').selectOption('put');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();assert.equal(await page.getByLabel('基础倍率（十分之一倍）',{exact:true}).inputValue(),'12');await page.screenshot({path:'/tmp/studio-balls-authoring.png'});
 let saved;await page.route('**/api/studio/content-save',route=>{saved=route.request().postDataJSON();return route.fulfill({json:{saved:[{table:'project',id:'content',revision:'mock'}]}});});await page.locator('#save').click();await page.waitForFunction(()=>!localStorage.getItem('firered.studio.draft.v1.project.content'));assert.equal(saved.drafts[0].value.operations.length,1);assert.deepEqual(errors,[]);
 console.log('Ball UI passed: native template, rule parameters, art, validation, recovery, mocked save.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
