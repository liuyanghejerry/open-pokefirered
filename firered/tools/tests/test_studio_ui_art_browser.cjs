const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs'),{execFileSync}=require('node:child_process');
(async()=>{const browser=await chromium.launch();let saved=null;const errors=[];try{
const page=await browser.newPage({viewport:{width:1500,height:1000}});page.on('pageerror',e=>errors.push(e.message));
await page.route('**/api/studio/assets',r=>r.fulfill({json:{tilesets:saved?[{id:saved.id,name:saved.name}]:[]}}));
await page.route('**/api/studio/asset?*',r=>saved?r.fulfill({json:{value:saved,revision:'fixture'}}):r.fulfill({status:404,json:{error:'not saved'}}));
await page.route('**/api/studio/save-asset',r=>{saved=r.request().postDataJSON().value;execFileSync('python3',['-c',"import sys,json;sys.path.insert(0,'firered/tools');import studio_assets;studio_assets.validate(json.load(sys.stdin))"],{input:JSON.stringify(saved)});return r.fulfill({json:{revision:'fixture'}});});
const draft=()=>page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value);
await page.goto((process.env.STUDIO_URL||'http://127.0.0.1:8081')+'/studio/');await page.getByRole('button',{name:'像素素材',exact:true}).click();

await page.locator('#px-ui-icons summary').click();
for(const [slot,n] of [['party_ball',2],['held_item',2],['status',8],['types',18],['caught',1],['keypad',6]]){
 await page.locator('#px-ui-slot').selectOption(slot);await page.locator('#px-copy-ui').click();
 await page.waitForFunction(slot=>document.querySelector('#px-info').textContent.includes(slot),slot);
 assert.equal((await draft()).sprites[0].frames.length,n);
 await page.locator('#px-bind-ui').click();assert.deepEqual((await draft()).ui_icons,{[slot]:slot});
 const before=JSON.stringify((await draft()).sprites);
 for(const id of ['add-frame','remove-frame','ow','remove-item'])if(await page.locator('#px-'+id).isEnabled())await page.locator('#px-'+id).click();
 await page.locator('#px-width').fill('99');await page.locator('#px-resize').click();
 assert.equal(JSON.stringify((await draft()).sprites),before);
 await page.locator('#px-unbind-ui').click();assert.deepEqual((await draft()).ui_icons,{});
 await page.locator('#px-undo').click();assert.deepEqual((await draft()).ui_icons,{[slot]:slot});
 await page.locator('#px-save').click();await page.waitForFunction(()=>document.querySelector('#px-dirty').textContent==='已保存');
 assert.equal(saved.ui_icons[slot],slot);
}
await page.reload();await page.getByRole('button',{name:'像素素材',exact:true}).click();
await page.locator('#px-ui-icons summary').click();await page.locator('#px-ui-slot').selectOption('keypad');
assert.match(await page.locator('#px-ui-bindings').innerText(),/按键图标.*keypad/);
await page.locator('#px-kind').selectOption('sprites');
assert.equal(await page.locator('#px-bind-ui').isDisabled(),false);
await page.locator('#px-unbind-ui').click();assert.deepEqual((await draft()).ui_icons,{});
await page.locator('#px-undo').click();assert.equal(await draft(),undefined);
const out='firered/examples/studio-ui-icons/browser';fs.mkdirSync(out,{recursive:true});
await page.screenshot({path:out+'/editor.png'});
assert.deepEqual(errors,[]);fs.writeFileSync(out+'/report.json',JSON.stringify({passed:true,errors,scope:'Six native copy requests use real backend; binding/frame/size/delete guards, unbind and undo, validated mocked saves and reload. User assets unchanged.'},null,2));console.log('UI icons browser passed.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
