const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage(),errors=[];page.on('pageerror',e=>errors.push(e.message));let writes=0;
try{
 await page.route('**/api/studio/save*',r=>{writes++;return r.abort();});
 await page.goto((process.env.STUDIO_URL||'http://127.0.0.1:8081')+'/studio/');await page.locator('#search').fill('PalletTown');await page.getByRole('button',{name:'PalletTown',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#map').width===384);
 await page.locator('#collision').selectOption('3');await page.locator('#elevation').fill('7');await page.locator('#copy-native-metatile').click();await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();
 await page.waitForFunction(()=>document.querySelector('#ai-progress')?.textContent.includes('已应用到本机草稿'));
 const draft=await page.evaluate(()=>Object.keys(localStorage).filter(k=>k.startsWith('firered.studio.pixel.v1.')).map(k=>JSON.parse(localStorage[k])).find(d=>d.value.id.startsWith('metatile_')));
 assert(draft);assert.equal(draft.value.metatiles.length,1);assert.equal(draft.value.metatiles[0].tiles.length,8);assert.equal(draft.value.metatiles[0].collision,3);assert.equal(draft.value.metatiles[0].elevation,7);
 await page.getByRole('button',{name:'打开 '+draft.value.id,exact:true}).click();await page.locator('#ai-close').click();await page.locator('#px-kind').selectOption('metatiles');await page.waitForFunction(()=>document.querySelector('#px-info')?.textContent.includes('16'));assert.equal(writes,0);assert.deepEqual(errors,[]);console.log('Native metatile copy: actual content preview, reversible draft apply, pixel editor open, 8 parts and block attributes retained; no project writes.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
