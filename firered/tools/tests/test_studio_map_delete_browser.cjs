const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1500,height:1000}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
const old='Studio_Delete_Browser',safe='Studio_Delete_BrowserSafe';const ops=()=>page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.draft.v1.project.content')).value.operations);
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 for(const name of [old,safe]){await page.locator('#authoring-kind').selectOption('maps');await page.locator('#authoring-id').fill(name);await page.getByLabel('新地图宽度',{exact:true}).fill('8');await page.getByLabel('新地图高度',{exact:true}).fill('8');await page.getByRole('button',{name:'加入草稿',exact:true}).click();}
 await page.getByRole('button',{name:'在画布编辑',exact:true}).first().click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('正在编辑内容草稿'));
 await page.getByRole('button',{name:'删除本地图',exact:true}).click();assert.equal(await page.getByLabel('需要删除的地图',{exact:true}).inputValue(),old);
 await page.getByLabel('旧存档迁移到地图',{exact:true}).selectOption(safe);await page.getByLabel('迁移落点 X',{exact:true}).fill('99');await page.getByLabel('迁移落点 Y',{exact:true}).fill('3');await page.getByRole('button',{name:'将地图删除加入草稿',exact:true}).click();
 await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('落点超出地图'));assert.equal((await ops()).length,2);
 await page.getByLabel('迁移落点 X',{exact:true}).fill('2');await page.getByRole('button',{name:'将地图删除加入草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('删除已加入草稿'));assert.equal((await ops()).length,3);
 assert.equal(await page.getByRole('button',{name:'在画布编辑',exact:true}).count(),1);
 await page.locator('#undo').click();assert.equal((await ops()).length,2);await page.locator('#redo').click();assert.equal((await ops()).length,3);
 await page.getByRole('button',{name:'校验整组',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('校验通过'),{},{timeout:60000});
 await page.reload();await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===3);await page.locator('#authoring-kind').selectOption('map_delete');
 assert(!await page.getByLabel('需要删除的地图',{exact:true}).locator(`option[value="${old}"]`).count());
 await page.screenshot({path:'/tmp/studio-map-delete-browser.png'});
 await page.locator('[data-id="regions"]').click();const response=await page.request.post('http://127.0.0.1:8080/api/studio/authoring-regions',{data:{operations:await ops()}});assert(response.ok(),await response.text());const region=await response.json();assert(!region.nodes.some(n=>n.id===old));assert(region.nodes.some(n=>n.id===safe));
 await page.locator('[data-id="project"]').click();let saved;await page.route('**/api/studio/content-save',r=>{saved=r.request().postDataJSON();return r.fulfill({json:{saved:[{table:'project',id:'content',revision:'mock'}]}});});await page.locator('#save').click();await page.waitForFunction(()=>!localStorage.getItem('firered.studio.draft.v1.project.content'));
 assert.deepEqual(saved.drafts[0].value.operations.at(-1),{action:'delete',table:'maps',id:old,fallback:{map:safe,x:2,y:3}});assert.deepEqual(errors,[]);
 console.log('Map deletion browser passed: canvas entry, invalid landing rejected, staged deletion, undo/redo, final map lists, region projection, refresh, mocked save.');
}catch(e){console.error(errors);await page.screenshot({path:'/tmp/studio-map-delete-failure.png'});throw e;}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
