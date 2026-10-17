const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs'),{execFileSync}=require('node:child_process');
(async()=>{const browser=await chromium.launch(),saved=new Map(),errors=[];try{
const page=await browser.newPage({viewport:{width:1500,height:1000}});page.on('pageerror',e=>errors.push(e.message));
await page.route('**/api/studio/assets',r=>r.fulfill({json:{tilesets:[...saved.values()].map(v=>({id:v.id,name:v.name}))}}));
await page.route('**/api/studio/asset?*',r=>{const value=saved.get(new URL(r.request().url()).searchParams.get('id'));return value?r.fulfill({json:{value,revision:'fixture'}}):r.fulfill({status:404,json:{error:'not saved'}})});
await page.route('**/api/studio/save-asset',r=>{const value=r.request().postDataJSON().value;execFileSync('python3',['-c',"import sys,json;sys.path.insert(0,'firered/tools');import studio_assets;studio_assets.validate(json.load(sys.stdin))"],{input:JSON.stringify(value)});saved.set(value.id,value);return r.fulfill({json:{revision:'fixture'}})});
const draft=()=>page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value);
const save=async()=>{await Promise.all([page.waitForResponse(r=>r.url().endsWith('/api/studio/save-asset')),page.locator('#px-save').click()]);await page.waitForFunction(()=>document.querySelector('#px-dirty').textContent==='已保存')};
await page.goto((process.env.STUDIO_URL||'http://127.0.0.1:8081')+'/studio/');await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.locator('#px-ui-tiles summary').click();
for(const [slot,banks] of [['battle_healthbox_colors',1],['battle_message_colors',2]]){
 await page.locator('#px-ui-tiles-slot').selectOption(slot);await page.locator('#px-copy-ui-tiles').click();
 await page.waitForFunction(slot=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value?.source_resource?.ui_tiles===slot,slot);
 const order=(await draft()).source_resource.tile_order;assert.deepEqual(order,['tile_0']);await page.locator('#px-bind-ui-tiles').click();assert.deepEqual((await draft()).ui_tile_banks[slot],order);
 assert.equal(await page.locator('#px-ui-tiles-preview').isVisible(),false);assert.match(await page.locator('#px-ui-tiles-help').innerText(),/色卡图块仅供预览/);
 assert.equal(await page.locator('#px-palette-bank option').count(),banks);
 for(let bank=0;bank<banks;bank++){
  await page.locator('#px-palette-bank').selectOption(String(bank));await page.locator('#px-palette button').first().click();assert.equal(await page.locator('#px-color').isDisabled(),false);
  await page.locator('#px-color').fill('#2468ac');await page.locator('#px-color').dispatchEvent('change');
  assert.equal(bank?(await draft()).extra_palettes[bank-1][0]:(await draft()).palette[0],'#2468ac');
  const alpha=await page.locator('#px-canvas').evaluate(c=>c.getContext('2d').getImageData(0,0,1,1).data[3]);assert.equal(alpha,255);
 }
 await page.locator('#px-remove-item').click();assert.equal((await draft()).tiles.length,1);await page.locator('#px-unbind-ui-tiles').click();assert.deepEqual((await draft()).ui_tile_banks,{});await page.locator('#px-undo').click();assert.deepEqual((await draft()).ui_tile_banks[slot],order);await save();
}
await page.locator('#px-ui-icons summary').click();
for(const [slot,n] of [["hp_bar_hp_text", 2], ["hp_bar_green", 9], ["exp_bar", 9], ["status_psn", 3], ["status_par", 3], ["status_slp", 3], ["status_frz", 3], ["status_brn", 3], ["hp_bar_yellow", 9], ["hp_bar_red", 9], ["hp_bar_left_border", 1], ["ball_party_summary", 4], ["ball_caught", 1], ["battle_back_red", 5], ["battle_back_leaf", 5]]){
 await page.locator('#px-ui-slot').selectOption(slot);await page.locator('#px-copy-ui').click();await page.waitForFunction(slot=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value?.sprites?.[0]?.id===slot,slot);
 await page.locator('#px-bind-ui').click();assert.equal((await draft()).ui_icons[slot],slot);assert.equal((await draft()).sprites[0].frames.length,n);
 const value=await draft(),i=value.sprites[0].frames[0].findIndex(v=>v!==0),s=value.sprites[0];assert(i>=0);
 await page.locator('#px-tool').selectOption('erase');await page.locator('#px-canvas').scrollIntoViewIfNeeded();const box=await page.locator('#px-canvas').boundingBox();await page.mouse.click(box.x+(i%s.width+.5)*box.width/s.width,box.y+(Math.floor(i/s.width)+.5)*box.height/s.height);
 assert.equal((await draft()).sprites[0].frames[0][i],0);await page.locator('#px-undo').click();assert.equal((await draft()).sprites[0].frames[0][i],s.frames[0][i]);
 const removeFrame=page.locator('#px-remove-frame');
 if(n===1)assert.equal(await removeFrame.isDisabled(),true);else await removeFrame.click();
 assert.equal((await draft()).sprites[0].frames.length,n);await save();
}
assert.equal(saved.size,17);await page.reload();await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.locator('#px-ui-icons summary').click();await page.locator('#px-ui-slot').selectOption('battle_back_leaf');assert.match(await page.locator('#px-ui-bindings').innerText(),/battle_back_leaf/);
const out='firered/examples/studio-dynamic-battle-art/browser';fs.mkdirSync(out,{recursive:true});await page.locator('#px-zoom').selectOption('4');await page.screenshot({path:out+'/editor.png'});assert.deepEqual(errors,[]);fs.writeFileSync(out+'/report.json',JSON.stringify({passed:true,errors,scope:'Real native-copy previews for fifteen dynamic battle sprite strips plus two indexed color banks; layered binding, sprite frame counts, per-pixel erase/undo, bound deletion/frame protection, Python-validated mocked saves and reload. Source assets unchanged.'},null,2));console.log('Dynamic battle artwork browser passed.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
