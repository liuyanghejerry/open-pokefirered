const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{assert.equal(process.env.STUDIO_ISOLATED,'1');const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1440,height:1000}}),errors=[];page.on('pageerror',e=>errors.push(e.message));const url=process.env.STUDIO_URL;
try{
 const before=await(await page.request.get(url+'/api/studio/record?table=trainers&id=YOUNGSTER_BEN')).json();
 await page.goto(url+'/studio/');await page.getByRole('button',{name:'训练师',exact:true}).click();await page.locator('#records button').filter({hasText:'YOUNGSTER_BEN'}).click();
 const name=page.locator('#form').getByLabel('显示名称',{exact:true});assert(await name.isEnabled());assert(await page.getByLabel('id',{exact:true}).isDisabled());await name.fill('ALEX');await name.press('Tab');await page.locator('#save').click();await page.getByText('已保存；构建试玩后游戏使用新内容',{exact:true}).waitFor();
 await page.locator('#reload').click();await page.waitForFunction(()=>Array.from(document.querySelectorAll('input')).some(i=>i.value==='ALEX'));
 const after=await(await page.request.get(url+'/api/studio/record?table=trainers&id=YOUNGSTER_BEN')).json();assert.deepEqual(after.value,{...before.value,name:'ALEX'});
 assert.equal(await page.locator('#title').textContent(),'ALEX · YOUNGSTER_BEN');await page.locator('#records button').filter({hasText:'ALEX · YOUNGSTER_BEN'}).waitFor();
 await page.screenshot({path:process.env.TRAINER_NAME_SCREENSHOT});assert.deepEqual(errors,[]);console.log('Real UI trainer display name save/reload passed; fixed ID disabled, all other record fields preserved.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
