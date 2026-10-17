const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
const id='TRAINER_STUDIO_BROWSER_REMOVAL';const count=n=>page.waitForFunction(n=>document.querySelectorAll('.authoring-operation').length===n,n);
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.locator('#authoring-kind').selectOption('trainers');await page.locator('#authoring-id').fill(id);
 await page.getByLabel('模板 / 已有内容',{exact:true}).selectOption('TRAINER_YOUNGSTER_BEN');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();await page.getByRole('button',{name:'加入草稿',exact:true}).click();await count(1);
 await page.getByText('删除训练师与存档策略',{exact:true}).click();await page.getByRole('button',{name:'删除训练师',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('请明确选择'));await count(1);
 await page.getByLabel('遗忘旧存档中此训练师的胜利和再战记录',{exact:true}).check();await page.screenshot({path:'/tmp/studio-trainer-delete-policy.png'});await page.getByRole('button',{name:'删除训练师',exact:true}).click();await count(2);
 assert.equal(await page.getByLabel('模板 / 已有内容',{exact:true}).locator(`option[value="${id}"]`).count(),0);
 await page.locator('#undo').click();await count(1);await page.locator('#redo').click();await count(2);
 await page.reload();await page.locator('[data-id="project"]').click();await page.locator('#authoring-kind').selectOption('trainers');await count(2);assert.equal(await page.getByLabel('模板 / 已有内容',{exact:true}).locator(`option[value="${id}"]`).count(),0);
 await page.getByRole('button',{name:'校验整组',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('校验通过'),null,{timeout:60000});assert.equal(saves,0);assert.deepEqual(errors,[]);
 console.log('Trainer deletion passed: explicit old-save policy, backend validation, option removal, undo/redo, refresh, no saves.');
}catch(e){console.error('status',await page.locator('#status').textContent());throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
