const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs'),{execFileSync}=require('node:child_process');
(async()=>{const browser=await chromium.launch(),saved=new Map(),errors=[];try{
const page=await browser.newPage({viewport:{width:1500,height:1000}});page.on('pageerror',e=>errors.push(e.message));
await page.route('**/api/studio/assets',r=>r.fulfill({json:{tilesets:[...saved.values()].map(v=>({id:v.id,name:v.name}))}}));
await page.route('**/api/studio/asset?*',r=>{const value=saved.get(new URL(r.request().url()).searchParams.get('id'));return value?r.fulfill({json:{value,revision:'fixture'}}):r.fulfill({status:404,json:{error:'not saved'}})});
await page.route('**/api/studio/save-asset',r=>{const value=r.request().postDataJSON().value;execFileSync('python3',['-c',"import sys,json;sys.path.insert(0,'firered/tools');import studio_assets;studio_assets.validate(json.load(sys.stdin))"],{input:JSON.stringify(value)});saved.set(value.id,value);return r.fulfill({json:{revision:'fixture'}})});
const draft=()=>page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value);
const save=async()=>{await Promise.all([page.waitForResponse(r=>r.url().endsWith('/api/studio/save-asset')),page.locator('#px-save').click()]);await page.waitForFunction(()=>document.querySelector('#px-dirty').textContent==='已保存')};
await page.goto((process.env.STUDIO_URL||'http://127.0.0.1:8081')+'/studio/');await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.locator('#px-ui-tiles summary').click();
await page.locator('#px-ui-icons summary').click();
for(const [slot,n] of [["field_grass", 5], ["field_dust", 3], ["field_heal_ball", 1], ["field_heal_monitor", 4], ["field_hof_monitor", 4], ["field_streaks_outdoors", 16], ["field_streaks_indoors", 4], ["field_emotes", 15]]){
 await page.locator('#px-ui-slot').selectOption(slot);if(slot.startsWith('field_streaks_'))assert.match(await page.locator('#px-ui-help').innerText(),/图块编号/);else if(slot!=='field_emotes')assert.match(await page.locator('#px-ui-help').innerText(),/保留16色索引/);await page.locator('#px-copy-ui').click();await page.waitForFunction(slot=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value?.sprites?.[0]?.id===slot,slot);
 await page.locator('#px-bind-ui').click();assert.equal((await draft()).ui_icons[slot],slot);assert.equal((await draft()).sprites[0].frames.length,n);
 const value=await draft(),s=value.sprites[0],frame=s.frames.findIndex(f=>f.some(v=>v!==0));assert(frame>=0,slot);const i=s.frames[frame].findIndex(v=>v!==0);await page.locator('#px-frame').selectOption(String(frame));
 await page.locator('#px-tool').selectOption('erase');await page.locator('#px-canvas').scrollIntoViewIfNeeded();const box=await page.locator('#px-canvas').boundingBox();await page.mouse.click(box.x+(i%s.width+.5)*box.width/s.width,box.y+(Math.floor(i/s.width)+.5)*box.height/s.height);
 assert.equal((await draft()).sprites[0].frames[frame][i],0);await page.locator('#px-undo').click();assert.equal((await draft()).sprites[0].frames[frame][i],s.frames[frame][i]);
 const removeFrame=page.locator('#px-remove-frame');
 if(n===1)assert.equal(await removeFrame.isDisabled(),true);else await removeFrame.click();
 assert.equal((await draft()).sprites[0].frames.length,n);await save();
}
assert.equal(saved.size,8);await page.reload();await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.locator('#px-ui-icons summary').click();await page.locator('#px-ui-slot').selectOption('field_emotes');assert.match(await page.locator('#px-ui-bindings').innerText(),/field_emotes/);
const out='firered/examples/studio-field-art/browser';fs.mkdirSync(out,{recursive:true});await page.locator('#px-zoom').selectOption('4');await page.screenshot({path:out+'/editor.png'});assert.deepEqual(errors,[]);fs.writeFileSync(out+'/report.json',JSON.stringify({passed:true,errors,scope:'Real eight field-effect copies, sprite frame bindings, per-pixel erase/undo, bound deletion/frame protection, Python-validated mocked saves and reload. Source assets unchanged.'},null,2));console.log('Field effect artwork browser passed.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
