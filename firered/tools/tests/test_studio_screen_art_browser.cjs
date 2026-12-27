const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs'),{execFileSync}=require('node:child_process');
(async()=>{const browser=await chromium.launch();let saved=null;const errors=[];try{
const page=await browser.newPage({viewport:{width:1500,height:1000}});page.on('pageerror',e=>errors.push(e.message));
await page.route('**/api/studio/assets',r=>r.fulfill({json:{tilesets:saved?[{id:saved.id,name:saved.name}]:[]}}));
await page.route('**/api/studio/asset?*',r=>saved?r.fulfill({json:{value:saved,revision:'fixture'}}):r.fulfill({status:404,json:{error:'not saved'}}));
await page.route('**/api/studio/save-asset',r=>{saved=r.request().postDataJSON().value;execFileSync('python3',['-c',"import sys,json;sys.path.insert(0,'firered/tools');import studio_assets;studio_assets.validate(json.load(sys.stdin))"],{input:JSON.stringify(saved)});return r.fulfill({json:{revision:'fixture'}});});
const draft=()=>page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value);
await page.goto((process.env.STUDIO_URL||'http://127.0.0.1:8081')+'/studio/');await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.locator('#px-title summary').click();
for(const [slot,w,h] of [['berry_pouch_bg',240,160],['berry_pouch_sprite',64,64],['bag_bg',240,160],['bag_sprite',64,64],['item_pc_bg',240,160]]){
 await page.locator('#px-title-slot').selectOption('screen:'+slot);await page.locator('#px-copy-title').click();
 await page.waitForFunction(slot=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value?.source_resource?.screen_layer===slot,slot);
 const layers=(await draft()).source_resource.prefab_layers;await page.locator('#px-title-original-stack').click();assert.deepEqual((await draft()).screen_layers[slot],layers);
 assert.deepEqual(await page.locator('#px-title-preview').evaluate(c=>[c.width,c.height]),[w,h]);
 const preview=await page.locator('#px-title-preview').evaluate(c=>c.toDataURL());
 await page.locator('#px-palette button').nth(1).click();await page.locator('#px-color').fill('#2468ac');await page.locator('#px-color').dispatchEvent('change');assert.equal((await draft()).palette[1],'#2468ac');
 await page.locator('#px-undo').click();assert.equal(await page.locator('#px-title-preview').evaluate(c=>c.toDataURL()),preview);
 await page.locator('#px-remove-item').click();assert.equal((await draft()).prefabs.length,layers.length);
 await page.locator('#px-width').fill(String(w/16-1));await page.locator('#px-resize').click();assert.equal((await draft()).prefabs[0].width,w/16);
 await page.locator('#px-unbind-title').click();assert.deepEqual((await draft()).screen_layers,{});await page.locator('#px-undo').click();assert.deepEqual((await draft()).screen_layers[slot],layers);
 await Promise.all([page.waitForResponse(r=>r.url().endsWith('/api/studio/save-asset')),page.locator('#px-save').click()]);await page.waitForFunction(()=>document.querySelector('#px-dirty').textContent==='已保存');assert.deepEqual(saved.screen_layers[slot],layers);
}
await page.reload();await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.locator('#px-title summary').click();await page.locator('#px-title-slot').selectOption('screen:item_pc_bg');assert.equal(await page.locator('#px-title-stack li').count(),saved.screen_layers.item_pc_bg.length);
await page.locator('#px-title-preview').scrollIntoViewIfNeeded();const out=process.env.STUDIO_SCREEN_ART_OUTPUT||'firered/examples/studio-screen-art/browser';fs.mkdirSync(out,{recursive:true});await page.screenshot({path:out+'/editor.png'});
assert.deepEqual(errors,[]);fs.writeFileSync(out+'/report.json',JSON.stringify({passed:true,errors,scope:'Real backend native copies; manual binding, palette edit/undo, resize/deletion protection, restore/undo, mocked Python-validated save and reload. Source assets unchanged.'},null,2));console.log('Screen art browser passed.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
