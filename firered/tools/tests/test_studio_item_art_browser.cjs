const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{const fixture=JSON.parse(fs.readFileSync(process.env.ITEM_ART_RECORD||'firered/target/studio-item-art-runtime-proof/record.json','utf8')),key=fixture.value.icon;
const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1440,height:1000}}),errors=[];page.on('pageerror',e=>errors.push(e.message));let selected=false;
try{
 await page.route('**/api/studio/record?table=items&*',r=>r.fulfill({json:{...fixture,value:{...fixture.value,icon:'potion'}}}));
 await page.route('**/api/studio/item-preview',async r=>{const data=r.request().postDataJSON();if(data.value.icon===key){selected=true;assert.equal(data.value.heal,35);assert.equal(data.value.behavior,'POTION');return r.fulfill({json:fixture.resources});}return r.fulfill({json:{cards:[]}});});
 await page.goto((process.env.STUDIO_URL||'http://127.0.0.1:8081')+'/studio/');await page.getByRole('button',{name:'道具',exact:true}).click();await page.locator('#records button').first().click();
 await page.getByLabel('道具图标',{exact:true}).selectOption(key);
 await page.waitForFunction(()=>Array.from(document.images).some(i=>i.naturalWidth===24));
 assert(selected);assert.equal(await page.getByLabel('道具图标',{exact:true}).inputValue(),key);
 const label=await page.getByLabel('道具图标',{exact:true}).locator('option:checked').textContent();assert.equal(label,fixture.choices.sprite_labels[key]);
 await page.screenshot({path:'firered/target/studio-item-art-browser.png'});assert.deepEqual(errors,[]);
 console.log('Custom item icon dropdown label and resource refresh passed; saved fixture responses mocked, no project writes.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
