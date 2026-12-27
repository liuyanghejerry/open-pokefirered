const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];page.on('pageerror',e=>errors.push(e.message));let saves=0;
 await page.route('**/api/studio/save-asset',r=>{saves++;return r.abort();});
 const read=()=>page.evaluate(async()=>{const s=await import('/studio/project-draft.js');return s.readPixelDraft(document.querySelector('#px-bundles').value);});
 const remove=async()=>{await page.locator('#px-delete').click();await page.waitForFunction(()=>!document.querySelector('#pixel-editor').inert);};
 try{
  await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="assets"]').click();await page.waitForFunction(()=>!document.querySelector('#pixel-editor').inert);
  const bundle=await page.evaluate(()=>{const b=StudioPixels.blank('Deletion checks');b.tiles=[{id:'tile',name:'Leaf tile',pixels:Array(64).fill(4)}];b.metatiles=[{id:'meta',name:'Leaf metatile',tiles:[{tile:'tile'},...Array(7).fill(null)],layer:0,collision:0,elevation:3,behavior:0}];b.prefabs=[{id:'tree',name:'Tree prefab',width:1,height:1,cells:['meta']}];b.sprites=[{id:'actor',name:'Actor',width:16,height:32,frames:Array.from({length:3},()=>Array(512).fill(4)),fps:6,npc_graphics:'OBJ_EVENT_GFX_STUDIO_DELETE_ACTOR'}];return b;});
  await page.locator('#px-json-file').setInputFiles({name:'delete.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(bundle))});await page.waitForFunction(()=>document.querySelector('#px-bundle-name').value==='Deletion checks');
  await remove();assert.match(await page.locator('#status').innerText(),/Leaf metatile/);assert.equal((await read()).value.tiles.length,1);
  await page.locator('#px-kind').selectOption('metatiles');await remove();assert.match(await page.locator('#status').innerText(),/Tree prefab/);
  for(const kind of ['prefabs','metatiles','tiles']){await page.locator('#px-kind').selectOption(kind);await remove();assert.equal((await read()).value[kind].length,0);}
  await page.reload();await page.locator('[data-id="assets"]').click();await page.waitForFunction(()=>!document.querySelector('#pixel-editor').inert);
  for(let i=0;i<3;i++)await page.locator('#px-undo').click();let d=await read();for(const k of ['prefabs','metatiles','tiles'])assert.equal(d.value[k].length,1);
  await page.locator('#px-kind').selectOption('sprites');await remove();assert.match(await page.locator('#status').innerText(),/取消/);await page.locator('#px-unregister-npc').click();
  const scene=(await(await page.request.get('http://127.0.0.1:8080/api/studio/content?table=ui_scenes&id=title')).json()).value;
  const project=await(await page.request.get('http://127.0.0.1:8080/api/studio/content?table=project&id=content')).json();d=await read();scene.layers.push({kind:'image',x:0,y:0,asset:d.value.id,sprite:'actor',frame:0,scale:1});
  await page.evaluate(async({scene,revision})=>(await import('/studio/project-draft.js')).writeProjectDraft({revision,value:{operations:[{action:'put',table:'ui_scenes',id:'title',value:scene}]}}),{scene,revision:project.revision});
  const before=(await read()).value;await remove();assert.match(await page.locator('#status').innerText(),/引用未知图片/);assert.deepEqual((await read()).value,before);
  await page.screenshot({path:'/tmp/studio-asset-delete-reference.png'});
  await page.evaluate(async()=>(await import('/studio/project-draft.js')).writeProjectDraft(null));await remove();assert.equal((await read()).value.sprites.length,0);await page.locator('#px-undo').click();assert.deepEqual((await read()).value,before);
  assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Asset deletion: local tile/metatile/prefab references, delete order, refresh undo, explicit unbinding, pending title reference refusal and removal; real validation, no saves.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
