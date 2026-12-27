const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs'),{execFileSync}=require('node:child_process');
(async()=>{const browser=await chromium.launch();let saved=null;const errors=[];try{
const page=await browser.newPage({viewport:{width:1500,height:1000}});page.on('pageerror',e=>errors.push(e.message));
await page.route('**/api/studio/assets',r=>r.fulfill({json:{tilesets:saved?[{id:saved.id,name:saved.name}]:[]}}));
await page.route('**/api/studio/asset?*',r=>saved?r.fulfill({json:{value:saved,revision:'fixture'}}):r.fulfill({status:404,json:{error:'not saved'}}));
await page.route('**/api/studio/save-asset',r=>{saved=r.request().postDataJSON().value;execFileSync('python3',['-c',"import sys,json;sys.path.insert(0,'firered/tools');import studio_assets;studio_assets.validate(json.load(sys.stdin))"],{input:JSON.stringify(saved)});return r.fulfill({json:{revision:'fixture'}});});
const draft=()=>page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value);
await page.goto((process.env.STUDIO_URL||'http://127.0.0.1:8081')+'/studio/');await page.getByRole('button',{name:'像素素材',exact:true}).click();


await page.locator('#px-ui-tiles summary').click();
for(const [slot,n,banks] of [['party',64,11],['summary',512,7]]){
 await page.locator('#px-ui-tiles-slot').selectOption(slot);await page.locator('#px-copy-ui-tiles').click();
 await page.waitForFunction(n=>document.querySelectorAll('#px-items button').length===n,n);
 const order=(await draft()).source_resource.tile_order;assert.equal(order.length,n);
 assert.equal(await page.locator('#px-ui-layout option').count(),slot==='party'?1:4);
 assert.equal(await page.locator('#px-ui-tiles-preview').isVisible(),true);
 const entry=(await draft()).source_resource.ui_layouts[slot==='party'?'bg_map':'page_info_map'][0];
 await page.locator('#px-ui-tiles-preview').click({position:{x:1,y:1}});
 assert.match(await page.locator('#px-info').innerText(),new RegExp('tile_'+(entry&1023)+'$'));

 await page.locator('#px-bind-ui-tiles').click();assert.deepEqual((await draft()).ui_tile_banks,{[slot]:order});
 assert.equal(await page.locator('#px-palette-bank option').count(),banks);
 await page.locator('#px-palette-bank').selectOption(String(banks-1));
 assert.equal((await draft()).tiles.find(t=>t.id===order[entry&1023]).palette_index,banks-1);
 assert.equal(await page.locator('#px-add-palette').isDisabled(),true);
 await page.locator('#px-palette button').first().click();
 assert.equal(await page.locator('#px-color').isDisabled(),slot!=='party');
 if(slot==='party'){
  await page.locator('#px-color').fill('#2468ac');await page.locator('#px-color').dispatchEvent('change');
  assert.equal((await draft()).extra_palettes[banks-2][0],'#2468ac');
  const alpha=await page.locator('#px-canvas').evaluate(c=>c.getContext('2d').getImageData(0,0,1,1).data[3]);assert.equal(alpha,255);
  await page.locator('#px-undo').click();assert.notEqual((await draft()).extra_palettes[banks-2][0],'#2468ac');
 }

 await page.locator('#px-remove-item').click();assert.equal((await draft()).tiles.length,n);
 await page.locator('#px-unbind-ui-tiles').click();assert.deepEqual((await draft()).ui_tile_banks,{});
 await page.locator('#px-undo').click();assert.deepEqual((await draft()).ui_tile_banks,{[slot]:order});

 await page.getByRole('button',{name:'原生图块 1',exact:true}).click();
 await page.locator('#px-palette-bank').selectOption('1');
 await page.locator('#px-ui-layout-x').check();await page.locator('#px-ui-layout-y').uncheck();
 await page.locator('#px-ui-layout-tool').selectOption('paint');
 const layout=slot==='party'?'bg_map':'page_info_map';
 const beforePreview=await page.locator('#px-ui-tiles-preview').evaluate(c=>c.toDataURL());
 await page.locator('#px-ui-tiles-preview').click({position:{x:1,y:1}});
 assert.equal((await draft()).ui_tilemaps[slot][layout][0],5121);
 assert.notEqual(await page.locator('#px-ui-tiles-preview').evaluate(c=>c.toDataURL()),beforePreview);
 await page.locator('#px-undo').click();assert.equal((await draft()).ui_tilemaps?.[slot]?.[layout],undefined);
 assert.equal(await page.locator('#px-ui-tiles-preview').evaluate(c=>c.toDataURL()),beforePreview);
 await page.locator('#px-redo').click();assert.equal((await draft()).ui_tilemaps[slot][layout][0],5121);
 await page.locator('#px-ui-layout-restore').click();assert.equal((await draft()).ui_tilemaps[slot][layout],undefined);
 await page.locator('#px-undo').click();assert.equal((await draft()).ui_tilemaps[slot][layout][0],5121);
 const beforeStroke=JSON.stringify((await draft()).ui_tilemaps[slot][layout]);
 const box=await page.locator('#px-ui-tiles-preview').boundingBox();
 await page.mouse.move(box.x+box.width/60,box.y+box.height*2.5/20);await page.mouse.down();
 // One large pointer move must interpolate all cells, with one undo record.
 await page.mouse.move(box.x+box.width*5.5/30,box.y+box.height*2.5/20);await page.mouse.up();
 assert.deepEqual((await draft()).ui_tilemaps[slot][layout].slice(64,70),Array(6).fill(5121));
 await page.locator('#px-undo').click();assert.equal(JSON.stringify((await draft()).ui_tilemaps[slot][layout]),beforeStroke);
 await page.locator('#px-redo').click();assert.deepEqual((await draft()).ui_tilemaps[slot][layout].slice(64,70),Array(6).fill(5121));
 await page.locator('#px-ui-layout-tool').selectOption('pick');
 await page.locator('#px-save').click();await page.waitForFunction(()=>document.querySelector('#px-dirty').textContent==='已保存');
 assert.equal(saved.ui_tile_banks[slot].length,n);
}
await page.reload();await page.getByRole('button',{name:'像素素材',exact:true}).click();
await page.locator('#px-ui-tiles summary').click();await page.locator('#px-ui-tiles-slot').selectOption('summary');
assert.match(await page.locator('#px-ui-tiles-bindings').innerText(),/summary/);
assert.equal(saved.ui_tilemaps.summary.page_info_map[0],5121);
await page.locator('#px-unbind-ui-tiles').click();assert.deepEqual((await draft()).ui_tile_banks,{});
await page.locator('#px-undo').click();assert.equal(await draft(),undefined);
const out='firered/examples/studio-ui-layout/browser';fs.mkdirSync(out,{recursive:true});
await page.screenshot({path:out+'/editor.png'});
assert.deepEqual(errors,[]);fs.writeFileSync(out+'/report.json',JSON.stringify({passed:true,errors,scope:'Real native copy backend for both indexed UI banks; manual click and interpolated drag layout painting with one-stroke undo/redo and flip/palette bits, changed composite preview, undo/redo, restore-native, validated mocked save and reload. User assets unchanged.'},null,2));console.log('UI layout browser passed.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
