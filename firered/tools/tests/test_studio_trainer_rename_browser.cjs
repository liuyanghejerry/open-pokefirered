const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
const old='TRAINER_STUDIO_BROWSER_COACH',next='TRAINER_STUDIO_BROWSER_COACH_NEW';
const open=async()=>{await page.locator('[data-id="project"]').click();await page.locator('#authoring-kind').selectOption('trainers');};
const load=async(id)=>{await page.getByLabel('模板 / 已有内容',{exact:true}).selectOption(id);await page.getByRole('button',{name:'载入选中内容',exact:true}).click();};
try{
 await page.goto('http://127.0.0.1:8080/studio/');await open();
 await page.locator('#authoring-id').fill(old);await load('TRAINER_YOUNGSTER_BEN');
 await page.getByLabel('训练师姓名',{exact:true}).fill('COACH');await page.getByRole('button',{name:'加入草稿',exact:true}).click();
 await page.getByText('重命名与引用迁移',{exact:true}).click();await page.getByLabel('新内容标识',{exact:true}).fill(next);
 await page.getByLabel('训练师姓名',{exact:true}).fill('UNSTAGED');await page.getByRole('button',{name:'重命名内容',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('未加入草稿'));assert.equal(await page.locator('.authoring-operation').count(),1);
 await page.getByLabel('训练师姓名',{exact:true}).fill('COACH');await page.getByRole('button',{name:'重命名内容',exact:true}).click();await page.waitForFunction(next=>document.querySelector('#authoring-id').value===next,next);assert.equal(await page.getByLabel('训练师姓名',{exact:true}).inputValue(),'COACH');
 assert.equal(await page.getByLabel('模板 / 已有内容',{exact:true}).locator(`option[value="${old}"]`).count(),0);
 await page.locator('#undo').click();await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===1);await page.locator('#redo').click();await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===2);
 await page.reload();await open();await page.locator('#authoring-action').selectOption('put');await load(next);assert.equal(await page.getByLabel('训练师姓名',{exact:true}).inputValue(),'COACH');
 await page.getByRole('button',{name:'校验整组',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('校验通过'),null,{timeout:60000});
 await page.getByText('重命名与引用迁移',{exact:true}).click();await page.screenshot({path:'/tmp/studio-trainer-rename-browser.png'});
 assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Trainer rename browser passed: dirty guard, projected trainer fields/options, refresh, undo/redo, backend validation; no saves.');
}catch(e){console.error('status',await page.locator('#status').textContent());throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
