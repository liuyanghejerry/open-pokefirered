const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1500,height:1000}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 for(const [kind,id,label] of [['flag','FLAG_STUDIO_BROWSER_REWARD','奖励已领取'],['variable','VAR_STUDIO_BROWSER_QUEST','任务阶段']]){
  await page.locator('#authoring-kind').selectOption('states');await page.getByLabel('状态类型',{exact:true}).selectOption(kind);await page.locator('#authoring-id').fill(id);await page.getByLabel('状态名称',{exact:true}).fill(label);await page.getByLabel('用途说明',{exact:true}).fill('测试剧情状态说明');await page.getByRole('button',{name:'加入草稿',exact:true}).click();
  await page.locator('#authoring-kind').selectOption('texts');
 }
 await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-id').fill('Studio_Browser_State_Script');await page.locator('.authoring-step select').nth(0).selectOption('setvar');await page.getByPlaceholder('VAR_标识',{exact:true}).fill('VAR_STUDIO_BROWSER_QUEST');await page.getByPlaceholder('值',{exact:true}).fill('1');await page.locator('.authoring-step select').nth(1).selectOption('setflag');await page.getByPlaceholder('FLAG_标识',{exact:true}).fill('FLAG_STUDIO_BROWSER_REWARD');await page.getByRole('button',{name:'加入草稿',exact:true}).click();
 await page.locator('#authoring-kind').selectOption('states');await page.locator('#authoring-template').selectOption('VAR_STUDIO_BROWSER_QUEST');await page.locator('#authoring-action').selectOption('put');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 assert.equal(await page.getByLabel('状态名称',{exact:true}).inputValue(),'任务阶段');await page.getByRole('button',{name:'查找引用（含草稿）',exact:true}).click();await page.getByText('scripts Studio_Browser_State_Script',{exact:false}).waitFor({timeout:60000});

 await page.getByLabel('新状态标识',{exact:true}).fill('VAR_STUDIO_BROWSER_RENAMED');
 await page.getByRole('button',{name:'重命名并迁移引用',exact:true}).click();
 await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===4);
 await page.getByRole('button',{name:'校验整组',exact:true}).click();
 await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('校验通过'),{},{timeout:60000});
 await page.locator('#undo').click();assert.equal(await page.locator('.authoring-operation').count(),3);await page.locator('#redo').click();assert.equal(await page.locator('.authoring-operation').count(),4);
 await page.reload();await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===4);
 await page.locator('#authoring-kind').selectOption('states');await page.locator('#authoring-template').selectOption('VAR_STUDIO_BROWSER_RENAMED');await page.locator('#authoring-action').selectOption('put');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();
 await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 assert.equal(await page.getByLabel('状态名称',{exact:true}).inputValue(),'任务阶段');
 await page.getByRole('button',{name:'查找引用（含草稿）',exact:true}).click();await page.getByText('scripts Studio_Browser_State_Script',{exact:false}).waitFor({timeout:60000});
 await page.screenshot({path:'/tmp/studio-state-rename-browser.png'});
 let saved;await page.route('**/api/studio/content-save',route=>{saved=route.request().postDataJSON();return route.fulfill({json:{saved:[{table:'project',id:'content',revision:'mock'}]}});});await page.locator('#save').click();await page.waitForFunction(()=>!localStorage.getItem('firered.studio.draft.v1.project.content'));
 assert.equal(saved.drafts[0].value.operations[3].new_id,'VAR_STUDIO_BROWSER_RENAMED');assert.deepEqual(errors,[]);
 console.log('State rename browser passed: pending references, migration preview, reload, renamed form, undo/redo and mocked save.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
