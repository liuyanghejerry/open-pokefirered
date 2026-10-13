const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict'),{execFileSync}=require('node:child_process');
(async()=>{const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1600,height:1000}}),errors=[];page.on('pageerror',e=>errors.push(e.message));let saved=null;
 try{
 await page.route('**/api/studio/save-asset',async route=>{saved=route.request().postDataJSON().value;const res=await page.request.post('http://127.0.0.1:8080/api/studio/validate-asset',{data:{value:saved}});assert(res.ok(),await res.text());await route.fulfill({json:{revision:'test-revision'}});});
 await page.route('**/api/studio/assets',route=>route.fulfill({json:{tilesets:saved?[{id:saved.id,name:saved.name}]:[]}}));
 await page.route('**/api/studio/asset?*',route=>saved?route.fulfill({json:{value:saved,revision:'test-revision'}}):route.fulfill({status:400,json:{error:'未知素材集'}}));
 await page.route('**/api/studio/mount-asset',route=>{const d=route.request().postDataJSON();const out=execFileSync('python3',['-c',"import sys,json;sys.path.insert(0,'firered/tools');import firered_studio as s;d=json.load(sys.stdin);s.studio_assets.read=lambda root,id:dict(value=d['bundle']);print(json.dumps(s.mount_asset(d['id'],d['value'],d['bundle']['id'])))"],{input:JSON.stringify({...d,bundle:saved}),maxBuffer:8*1024*1024}).toString();return route.fulfill({contentType:'application/json',body:out});});
 await page.goto('http://127.0.0.1:8080/studio/');await page.getByRole('button',{name:'地图制作',exact:true}).click();await page.locator('#search').fill('PalletTown');await page.getByRole('button',{name:'PalletTown',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#map').width===384);
 await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.locator('#px-new').click();await page.locator('#px-tool').selectOption('fill');await page.locator('#px-palette button').nth(4).click();await page.locator('#px-canvas').click();
 const draft=()=>page.evaluate(()=>JSON.parse(localStorage.getItem(Object.keys(localStorage).find(k=>k.startsWith('firered.studio.pixel.v1.')))).value);
 assert((await draft()).tiles[0].pixels.every(v=>v===4));await page.locator('#px-undo').click();assert((await draft()).tiles[0].pixels.every(v=>v===0));await page.locator('#px-redo').click();
 await page.reload();await page.getByRole('button',{name:'像素素材',exact:true}).click();assert((await draft()).tiles[0].pixels.every(v=>v===4),'new unsaved tileset recovered');
 await page.locator('#px-kind').selectOption('metatiles');await page.locator('#px-new').click();let c=await page.locator('#px-canvas').boundingBox();for(const [x,y]of [[4,4],[12,4],[4,12],[12,12]])await page.mouse.click(c.x+x*16,c.y+y*16);
 assert((await draft()).metatiles[0].tiles.slice(0,4).every(v=>v&&v.tile));
 await page.locator('#px-kind').selectOption('prefabs');await page.locator('#px-new').click();c=await page.locator('#px-canvas').boundingBox();await page.mouse.click(c.x+8*4,c.y+8*4); // composition uses zoom selected below if necessary
 await page.locator('#px-kind').selectOption('sprites');await page.locator('#px-new').click();await page.locator('#px-ow').click();assert.equal((await draft()).sprites[0].frames.length,9);
 await page.screenshot({path:'/tmp/studio-pixels.png'});await page.locator('#px-save').click();await page.waitForFunction(()=>document.querySelector('#px-dirty').textContent==='已保存');
 await page.getByRole('button',{name:'地图制作',exact:true}).click();await page.locator('#search').fill('PalletTown');await page.getByRole('button',{name:'PalletTown',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#map').width===384);
 await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.locator('#px-kind').selectOption('metatiles');await page.locator('#px-use').click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('已装入地图草稿'));
 await page.locator('#undo').click();await page.waitForFunction(()=>document.querySelector('#dirty').textContent==='已保存');await page.locator('#redo').click();await page.getByRole('tab',{name:'自制素材',exact:true}).click();assert.match(await page.locator('#atlas-category-info').innerText(),/1 个图块/);
 await page.reload();await page.getByRole('button',{name:'地图制作',exact:true}).click();await page.locator('#search').fill('PalletTown');await page.getByRole('button',{name:'PalletTown',exact:true}).click();await page.getByRole('tab',{name:'自制素材',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#atlas-category-info').textContent==='1 个图块');
 assert.deepEqual(errors,[]);console.log('Pixel browser passed: fill/undo/redo, unsaved recovery, metatile composition, OW frames, mount undo and reload. No project assets written.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
