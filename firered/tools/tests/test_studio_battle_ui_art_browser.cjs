const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs'),{execFileSync}=require('node:child_process');
(async()=>{const browser=await chromium.launch(),saved=new Map(),errors=[];try{
const page=await browser.newPage({viewport:{width:1500,height:1000}});page.on('pageerror',e=>errors.push(e.message));
await page.route('**/api/studio/assets',r=>r.fulfill({json:{tilesets:[...saved.values()].map(v=>({id:v.id,name:v.name}))}}));
await page.route('**/api/studio/asset?*',r=>{const value=saved.get(new URL(r.request().url()).searchParams.get('id'));return value?r.fulfill({json:{value,revision:'fixture'}}):r.fulfill({status:404,json:{error:'not saved'}})});
await page.route('**/api/studio/save-asset',r=>{const value=r.request().postDataJSON().value;execFileSync('python3',['-c',"import sys,json;sys.path.insert(0,'firered/tools');import studio_assets;studio_assets.validate(json.load(sys.stdin))"],{input:JSON.stringify(value)});saved.set(value.id,value);return r.fulfill({json:{revision:'fixture'}})});
const draft=()=>page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value);
const save=async()=>{await Promise.all([page.waitForResponse(r=>r.url().endsWith('/api/studio/save-asset')),page.locator('#px-save').click()]);await page.waitForFunction(()=>document.querySelector('#px-dirty').textContent==='已保存')};
await page.goto((process.env.STUDIO_URL||'http://127.0.0.1:8081')+'/studio/');await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.locator('#px-title summary').click();
for(const [slot,w,h] of [['battle_textbox',240,160],['evolution_bg',240,160]]){
 await page.locator('#px-title-slot').selectOption('screen:'+slot);await page.locator('#px-copy-title').click();await page.waitForFunction(slot=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value?.source_resource?.screen_layer===slot,slot);
 const layers=(await draft()).source_resource.prefab_layers;await page.locator('#px-title-original-stack').click();assert.deepEqual((await draft()).screen_layers[slot],layers);assert.deepEqual(await page.locator('#px-title-preview').evaluate(c=>[c.width,c.height]),[w,h]);
 await page.locator('#px-remove-item').click();assert.equal((await draft()).prefabs.length,layers.length);await save();
}
await page.locator('#px-ui-icons summary').click();
for(const [slot,n] of [['healthbox_opponent',1],['healthbox_player',1],['healthbox_doubles_player',1],['healthbox_doubles_opponent',1],['healthbox_safari',1],['party_summary_bar',1],['bag_swap',2],['red_arrow',1],['scroll_arrow',4],['enemy_mon_shadow',1]]){
 await page.locator('#px-ui-slot').selectOption(slot);await page.locator('#px-copy-ui').click();await page.waitForFunction(slot=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value?.sprites?.[0]?.id===slot,slot);
 await page.locator('#px-bind-ui').click();assert.equal((await draft()).ui_icons[slot],slot);assert.equal((await draft()).sprites[0].frames.length,n);
 const value=await draft(),i=value.sprites[0].frames[0].findIndex(v=>v!==0),s=value.sprites[0];assert(i>=0);
 await page.locator('#px-tool').selectOption('erase');await page.locator('#px-canvas').scrollIntoViewIfNeeded();const box=await page.locator('#px-canvas').boundingBox();await page.mouse.click(box.x+(i%s.width+.5)*box.width/s.width,box.y+(Math.floor(i/s.width)+.5)*box.height/s.height);
 assert.equal((await draft()).sprites[0].frames[0][i],0);await page.locator('#px-undo').click();assert.equal((await draft()).sprites[0].frames[0][i],s.frames[0][i]);
 const removeFrame=page.locator('#px-remove-frame');
 if(n===1)assert.equal(await removeFrame.isDisabled(),true);else await removeFrame.click();
 assert.equal((await draft()).sprites[0].frames.length,n);await save();
}
assert.equal(saved.size,12);await page.reload();await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.locator('#px-ui-icons summary').click();await page.locator('#px-ui-slot').selectOption('enemy_mon_shadow');assert.match(await page.locator('#px-ui-bindings').innerText(),/enemy_mon_shadow/);
const out='firered/examples/studio-battle-ui-art/browser';fs.mkdirSync(out,{recursive:true});await page.screenshot({path:out+'/editor.png'});assert.deepEqual(errors,[]);fs.writeFileSync(out+'/report.json',JSON.stringify({passed:true,errors,scope:'Real native-copy previews for twelve battle/interface resources; layered binding, sprite frame counts, per-pixel erase/undo, bound deletion/frame protection, Python-validated mocked saves and reload. Source assets unchanged.'},null,2));console.log('Battle/interface artwork browser passed.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
