const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 await page.locator('#authoring-kind').selectOption('moves');await page.locator('#authoring-id').fill('STUDIO_BROWSER_SEQUENCE');await page.locator('#authoring-template').selectOption('EMBER');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();
 await page.getByLabel('启用自制动画序列',{exact:true}).check();await page.getByLabel('动画步骤 1 粒子',{exact:true}).selectOption('ember');await page.getByLabel('动画步骤 1 锚点',{exact:true}).selectOption('attacker');
 await page.getByRole('button',{name:'＋ 动画步骤',exact:true}).click();await page.getByLabel('动画步骤 2 帧数',{exact:true}).fill('24');
 await page.getByRole('button',{name:'＋ 动画步骤',exact:true}).click();await page.getByLabel('动画步骤 3 类型',{exact:true}).selectOption('wait');
 await page.getByRole('button',{name:'加入草稿',exact:true}).click();await page.getByRole('button',{name:'校验整组',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('校验通过'),{},{timeout:60000});
 await page.reload();await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===1);
 const draft=await page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.draft.v1.project.content')));const expected=[{kind:'particle',preset:'ember',side:'attacker'},{kind:'delay',frames:24},{kind:'wait'}];assert.deepEqual(draft.value.operations[0].value.animation_steps,expected);
 await page.locator('#authoring-kind').selectOption('moves');await page.locator('#authoring-template').selectOption('STUDIO_BROWSER_SEQUENCE');await page.locator('#authoring-action').selectOption('put');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();assert.equal(await page.getByLabel('动画步骤 2 帧数',{exact:true}).inputValue(),'24');
 await page.getByLabel('动画步骤 2 帧数',{exact:true}).scrollIntoViewIfNeeded();await page.screenshot({path:'/tmp/studio-move-sequence-browser.png'});
 await page.getByRole('button',{name:'上移动画步骤',exact:true}).nth(2).click();assert.equal(await page.getByLabel('动画步骤 2 类型',{exact:true}).inputValue(),'wait');await page.getByRole('button',{name:'删除动画步骤',exact:true}).nth(1).click();assert.equal(await page.getByLabel('动画步骤 2 帧数',{exact:true}).inputValue(),'24');
 await page.getByLabel('启用自制动画序列',{exact:true}).uncheck();assert.equal(await page.getByLabel('动画步骤 1 类型',{exact:true}).count(),0);
 let saved;await page.route('**/api/studio/content-save',route=>{saved=route.request().postDataJSON();return route.fulfill({json:{saved:[{table:'project',id:'content',revision:'mock'}]}});});await page.locator('#save').click();await page.waitForFunction(()=>!localStorage.getItem('firered.studio.draft.v1.project.content'));assert.deepEqual(saved.drafts[0].value.operations[0].value.animation_steps,expected);assert.deepEqual(errors,[]);
 console.log('Sequence editor: enable, particles, anchors, delay, wait, real validation, recovery, reorder, delete, disable and mocked save passed.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
