const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let writes=0;page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{writes++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.locator('#authoring-kind').selectOption('trainers');await page.locator('#authoring-action').selectOption('put');await page.getByLabel('模板 / 已有内容',{exact:true}).selectOption('TRAINER_YOUNGSTER_BEN');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();
 await page.getByRole('button',{name:'检查训练师引用（含草稿）',exact:true}).click();const refs=page.locator('.authoring-state-references');await refs.getByRole('heading').waitFor();
 assert.match(await refs.textContent(),/scripts Route3_EventScript_Ben/);assert.match(await refs.textContent(),/events Route3 · objects → 8 → trainer_id/);assert.match(await refs.textContent(),/assets\/rematches.json/);
 await page.screenshot({path:'/tmp/studio-trainer-references-browser.png'});
 let entered,release,finished;const pending=new Promise(r=>entered=r),gate=new Promise(r=>release=r),done=new Promise(r=>finished=r);
 await page.route('**/api/studio/authoring-references',async route=>{const response=await route.fetch();entered();await gate;await route.fulfill({response});finished();});
 await page.getByRole('button',{name:'检查训练师引用（含草稿）',exact:true}).click();await pending;await page.locator('#authoring-kind').selectOption('texts');release();await done;
 await page.getByLabel('对话内容',{exact:true}).waitFor();await page.unroute('**/api/studio/authoring-references');assert.equal(await page.locator('.authoring-state-references').count(),0);assert.equal(writes,0);assert.deepEqual(errors,[]);
 console.log('Trainer references browser passed: actual native script/NPC/rematch references, read-only lookup, stale result cannot overwrite another editor.');
}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
