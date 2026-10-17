const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{assert(process.env.STUDIO_ISOLATED==='1','Requires isolated test service');const browser=await chromium.launch(),context=await browser.newContext({viewport:{width:1440,height:1000}}),page=await context.newPage(),stale=await context.newPage(),errors=[];for(const p of [page,stale])p.on('pageerror',e=>errors.push(e.message));
const url=process.env.STUDIO_URL,key=process.env.ITEM_ART_KEY;
try{
 for(const p of [page,stale]){await p.goto(url+'/studio/');await p.getByRole('button',{name:'道具',exact:true}).click();await p.getByRole('button',{name:'POTION',exact:true}).click();await p.getByLabel('道具图标',{exact:true}).waitFor();}
 const old=await page.getByLabel('道具图标',{exact:true}).inputValue();assert.notEqual(old,key);
 await page.getByLabel('道具图标',{exact:true}).selectOption(key);
 await page.getByRole('region',{name:'资源预览'}).getByText(/editor\/tilesets.json/).waitFor();
 await page.locator('#save').click();await page.getByText('已保存；构建试玩后游戏使用新内容',{exact:true}).waitFor();
 await page.locator('#reload').click();await page.waitForFunction(k=>Array.from(document.querySelectorAll('select')).some(s=>s.value===k),key);
 const resource=page.getByRole('region',{name:'资源预览'});assert.equal(await resource.locator('img').first().evaluate(i=>i.naturalWidth),24);
 await stale.getByLabel('价格',{exact:true}).fill('451');await stale.getByLabel('价格',{exact:true}).press('Tab');await stale.locator('#save').click();await stale.getByText('道具表已改变，请重新载入',{exact:true}).waitFor();
 const saved=await (await page.request.get(url+'/api/studio/record?table=items&id=POTION')).json();assert.equal(saved.value.icon,key);assert.notEqual(saved.value.price,451);assert.equal(saved.value.behavior,undefined);
 await page.screenshot({path:process.env.ITEM_ART_SCREENSHOT});assert.deepEqual(errors,[]);
 console.log('Live isolated UI passed: native icon selection, preview, save, reload, stale-page rejection; no response mocking.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
