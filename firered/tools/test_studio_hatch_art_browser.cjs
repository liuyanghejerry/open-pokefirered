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
for(const [slot,n] of [['hatch_egg',4],['hatch_shards',4]]){
 await page.locator('#px-ui-slot').selectOption(slot);await page.locator('#px-copy-ui').click();await page.waitForFunction(slot=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value?.sprites?.[0]?.id===slot,slot);
 await page.locator('#px-bind-ui').click();assert.equal((await draft()).ui_icons[slot],slot);assert.equal((await draft()).sprites[0].frames.length,n);
 const value=await draft(),s=value.sprites[0],frame=s.frames.findIndex(f=>f.some(v=>v!==0));assert(frame>=0,slot);const i=s.frames[frame].findIndex(v=>v!==0);await page.locator('#px-frame').selectOption(String(frame));
 await page.locator('#px-tool').selectOption('erase');await page.locator('#px-canvas').scrollIntoViewIfNeeded();const box=await page.locator('#px-canvas').boundingBox();await page.mouse.click(box.x+(i%s.width+.5)*box.width/s.width,box.y+(Math.floor(i/s.width)+.5)*box.height/s.height);
 assert.equal((await draft()).sprites[0].frames[frame][i],0);await page.locator('#px-undo').click();assert.equal((await draft()).sprites[0].frames[frame][i],s.frames[frame][i]);
 const removeFrame=page.locator('#px-remove-frame');
 if(n===1)assert.equal(await removeFrame.isDisabled(),true);else await removeFrame.click();
 assert.equal((await draft()).sprites[0].frames.length,n);await save();
}

await page.locator('#px-ui-tiles-slot').selectOption('hatch_trade');await page.locator('#px-copy-ui-tiles').click();
await page.waitForFunction(()=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value?.source_resource?.ui_tiles==='hatch_trade');
await page.locator('#px-bind-ui-tiles').click();assert.equal((await draft()).ui_tile_banks.hatch_trade.length,160);
const layout=page.locator('#px-ui-tiles-preview');assert.deepEqual(await layout.evaluate(c=>[c.width,c.height]),[512,256]);
await page.locator('#px-items button').filter({hasText:/^原生图块 18$/}).click();await page.locator('#px-ui-layout-tool').selectOption('paint');await page.locator('#px-ui-layout-x').check();await page.locator('#px-ui-layout-y').check();
await layout.scrollIntoViewIfNeeded();let box=await layout.boundingBox();await page.mouse.click(box.x+box.width*63.5/64,box.y+box.height*31.5/32);
assert.equal((await draft()).ui_tilemaps.hatch_trade.shadow[2047],0x3c12);
await page.locator('#px-undo').click();assert.equal((await draft()).ui_tilemaps?.hatch_trade?.shadow,undefined);
box=await layout.boundingBox();await page.mouse.click(box.x+box.width*63.5/64,box.y+box.height*31.5/32);await save();
assert.equal(saved.size,3);fs.mkdirSync('firered/examples/studio-hatch-art/browser',{recursive:true});await page.screenshot({path:'firered/examples/studio-hatch-art/browser/layout.png'});
const bg=[...saved.values()].find(b=>b.ui_tile_banks?.hatch_trade);await page.reload();await page.getByRole('button',{name:'像素素材',exact:true}).click();
await page.waitForFunction(id=>document.querySelector('#px-bundles').value===id&&document.querySelector('#px-ui-tiles-slot').value==='hatch_trade',bg.id);
assert.equal(bg.ui_tilemaps.hatch_trade.shadow[2047],0x3c12);const ink=bg.tiles[18].pixels[63],color=bg.extra_palettes[2][ink];
assert.deepEqual(await page.locator('#px-ui-tiles-preview').evaluate(c=>Array.from(c.getContext('2d').getImageData(504,248,1,1).data).slice(0,3)),[1,3,5].map(i=>parseInt(color.slice(i,i+2),16)));
await page.locator('#px-bundles').selectOption([...saved.values()].find(b=>b.ui_icons?.hatch_shards).id);await page.waitForFunction(()=>document.querySelector('#px-ui-bindings').textContent.includes('hatch_shards'));await page.locator('#px-ui-icons summary').click();await page.locator('#px-ui-slot').selectOption('hatch_shards');assert.match(await page.locator('#px-ui-bindings').innerText(),/hatch_shards/);
const out='firered/examples/studio-hatch-art/browser';fs.mkdirSync(out,{recursive:true});await page.locator('#px-zoom').selectOption('4');await page.screenshot({path:out+'/editor.png'});assert.deepEqual(errors,[]);fs.writeFileSync(out+'/report.json',JSON.stringify({passed:true,errors,scope:'Real egg/shard copies and full 64x32 hatch/trade layout painting, rightmost-bottom corner and undo, sprite frame bindings, per-pixel erase/undo, bound deletion/frame protection, Python-validated mocked saves and reload. Source assets unchanged.'},null,2));console.log('Hatch/trade artwork browser passed.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
