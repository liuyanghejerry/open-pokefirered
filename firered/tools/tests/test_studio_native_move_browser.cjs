const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{assert.equal(process.env.STUDIO_ISOLATED,'1');const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1440,height:1000}}),errors=[];page.on('pageerror',e=>errors.push(e.message));const url=process.env.STUDIO_URL;
try{
 const get=async()=>await(await page.request.get(url+'/api/studio/record?table=moves&id=TACKLE')).json(),before=await get();
 await page.goto(url+'/studio/');await page.getByRole('button',{name:'招式',exact:true}).click();await page.getByRole('button',{name:'TACKLE',exact:true}).click();
 const animation=page.locator('#form').getByLabel('动画模板',{exact:true});assert.equal(await animation.inputValue(),'TACKLE');
 await animation.selectOption('EMBER');await page.getByRole('region',{name:'资源预览'}).locator('img').first().waitFor();await page.locator('#save').click();await page.getByText('已保存；构建试玩后游戏使用新内容',{exact:true}).waitFor();
 await page.locator('#reload').click();await page.waitForFunction(()=>Array.from(document.querySelectorAll('select')).some(s=>s.value==='EMBER'));
 assert.deepEqual((await get()).value,{...before.value,animation:'EMBER'});await page.screenshot({path:process.env.MOVE_SCREENSHOT});
 await animation.selectOption('TACKLE');await page.locator('#save').click();await page.getByText('已保存；构建试玩后游戏使用新内容',{exact:true}).waitFor();assert.deepEqual((await get()).value,before.value);assert.deepEqual(errors,[]);
 console.log('Real UI native move animation selection, preview, save/reload and restoration passed; all other move fields preserved.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
