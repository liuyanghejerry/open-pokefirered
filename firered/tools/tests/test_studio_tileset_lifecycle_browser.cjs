const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1000}}),errors=[];let saves=0;
 page.on('pageerror',e=>errors.push(e.message));
 await page.route('**/api/studio/content-save',r=>{saves++;return r.fulfill({json:{}});});
 const open=async()=>{await page.locator('[data-id="ui_scenes"]').click();await page.waitForFunction(()=>!document.querySelector('#content-authoring').inert);await page.locator('#authoring-kind').selectOption('assets');};
 const draft=()=>page.evaluate(async()=>(await import('/studio/project-draft.js')).readProjectDraft());
 try{
  await page.goto('http://127.0.0.1:8080/studio/');
  const revision=(await(await page.request.get('http://127.0.0.1:8080/api/studio/content?table=project&id=content')).json()).revision;
  const bundle={version:1,id:'lifecycle-source',name:'Lifecycle source',palette:Array(16).fill('#123456'),tiles:[],metatiles:[],prefabs:[],sprites:[{id:'actor',name:'Actor',width:16,height:16,frames:Array.from({length:3},()=>Array(256).fill(1)),fps:6,npc_graphics:'OBJ_EVENT_GFX_STUDIO_LIFECYCLE'}]};
  await page.evaluate(async({revision,bundle})=>(await import('/studio/project-draft.js')).writeProjectDraft({revision,value:{operations:[{action:'create',table:'assets',id:bundle.id,value:bundle}]}}),{revision,bundle});
  await open();await page.locator('#content-authoring').getByLabel('素材集',{exact:true}).selectOption(bundle.id);await page.getByLabel('副本标识').fill('lifecycle-copy');await page.getByRole('button',{name:'复制素材集',exact:true}).click();
  await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===2);
  let d=await draft();assert.equal(d.value.operations[1].value.sprites[0].npc_graphics,undefined);assert.deepEqual(d.value.operations[1].value.sprites[0].frames,bundle.sprites[0].frames);
  await page.reload();await open();assert.equal(await page.locator('.authoring-operation').count(),2);await page.locator('#undo').click();await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===1);await page.locator('#redo').click();await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===2);
  await page.locator('#authoring-kind').selectOption('texts');await page.locator('#authoring-kind').selectOption('assets');await page.locator('#content-authoring').getByLabel('素材集',{exact:true}).selectOption('lifecycle-copy');await page.getByRole('button',{name:'删除素材集',exact:true}).click();await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===1);
  // Model a saved bundle deletion to check post-save browser cleanup without writing project assets.
  await page.evaluate(async({revision,bundle})=>{const s=await import('/studio/project-draft.js');await s.writePixelDraft(bundle.id,{value:bundle,revision:'old',dirty:true});await s.writeProjectDraft({revision,value:{operations:[{action:'delete',table:'assets',id:bundle.id}]}});},{revision,bundle});
  await page.reload();await open();await page.locator('#save').click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('内容整组已保存'));
  const result=await page.evaluate(async id=>{const s=await import('/studio/project-draft.js');return [await s.readPixelDraft(id),(await s.pixelBackups()).find(r=>r.draft.value.id===id)?.draft];},bundle.id);
  assert.equal(result[0],null);assert.deepEqual(result[1].value,bundle);assert.equal(saves,1);assert.deepEqual(errors,[]);await page.screenshot({path:'/tmp/studio-tileset-lifecycle.png'});
  console.log('Real clone projection, binding removal, refresh undo/redo, draft deletion, mocked save cleanup and conflict backup passed.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
