const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];page.on('pageerror',e=>errors.push(e.message));try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="maps"]').click();
 const open=async id=>{await page.locator('#search').fill(id);await page.getByRole('button',{name:id,exact:true}).click();await page.waitForFunction(id=>document.querySelector('#title').textContent===id,id);await page.waitForFunction(()=>/内容已载入|已恢复/.test(document.querySelector('#status').textContent));};
 await open('PalletTown');await page.locator('#zoom').selectOption('1');await page.locator('#tool').selectOption('inspect');await page.locator('#map').click({position:{x:3*16+8,y:10*16+8}});
 await page.locator('#context-panel').waitFor();await page.waitForFunction(()=>document.querySelectorAll('#context-records .related-editor').length>0&&[...document.querySelectorAll('#context-records .related-editor')].every(e=>!e.inert));
 const editor=page.locator('#context-records .related-editor').filter({has:page.getByLabel('X 坐标',{exact:true})}).first();const x=editor.getByLabel('X 坐标',{exact:true}).first();const old=Number(await x.inputValue());await x.fill(String(old+1));await x.blur();await editor.getByText('关联内容未保存 · 草稿留在本机',{exact:true}).waitFor();
 const handle=await editor.elementHandle(),decodeRace=process.env.STUDIO_DECODE_RACE==='1';
 if(decodeRace)await page.evaluate(()=>{const original=Image.prototype.decode;let held=false;Image.prototype.decode=async function(){if(!held){held=true;window.decodeStarted=true;await new Promise(resolve=>window.releaseDecode=resolve);}return original.call(this);};});
 let release;const waiting=new Promise(r=>release=r);let sent,notifySent;const submitted=new Promise(resolve=>notifySent=resolve);await page.route('**/api/studio/save-record',async route=>{sent=route.request().postDataJSON();notifySent();await waiting;await route.fulfill({json:{revision:'sidebar-saved-fixture'}});});
 await editor.getByRole('button',{name:/^保存/}).click();
 if(decodeRace){release();await page.waitForFunction(()=>window.decodeStarted===true);}else{await Promise.race([submitted,new Promise((_,reject)=>setTimeout(()=>reject(Error('save request missing')),10000))]);}
 assert(sent);await page.locator('#close-context').click();await open('ViridianCity');
 const width=await page.locator('#map').getAttribute('width'),pixels=await page.locator('#map').evaluate(c=>c.toDataURL());
 if(decodeRace)await page.evaluate(()=>releaseDecode());else release();
 await page.waitForFunction(el=>!el.querySelector('button').disabled,handle);
 assert.equal(await page.locator('#map').evaluate(c=>c.toDataURL()),pixels);
 assert.equal(await page.locator('#title').innerText(),'ViridianCity');assert.equal(await page.locator('#map').getAttribute('width'),width);assert.deepEqual(errors,[]);
 await page.getByText('调整地图大小',{exact:true}).click();const oldWidth=Number(await page.locator('#map-width').inputValue());await page.locator('#map-width').fill(String(oldWidth+1));await page.locator('#resize-map').click();
 const draft=await page.evaluate(async()=>(await import('/studio/project-draft.js')).readEditorDraft('firered.studio.draft.v1.maps.ViridianCity',{observe:false}));const expected=await(await page.request.get('http://127.0.0.1:8080/api/studio/map?id=ViridianCity')).json();assert.equal(draft.revision,expected.revision);
 console.log('Actual map inspector NPC field edit and delayed mocked save after switching maps preserves destination title/canvas; no page errors or source writes.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
