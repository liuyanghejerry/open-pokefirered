// Replay the saved workspace in an owned fixture; no additional model request.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{
 const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1550,height:1050}});
 const base=process.env.STUDIO_URL,out=process.env.STUDIO_FOCUS_OUTPUT,errors=[];
 page.on('pageerror',e=>errors.push(e.message));
 try{
  const input=JSON.parse(fs.readFileSync(out+'/input.json'));
  const seeded=await page.request.post(base+'/api/studio/content-save',{data:{drafts:input.drafts}});
  assert.equal(seeded.status(),200,await seeded.text());
  await page.goto(base+'/studio/');
  await page.locator('#activities button[data-id="species"]').click();
  await page.locator('#search').fill('RATTATA');
  await page.locator('#records button').filter({hasText:'RATTATA'}).first().click();
  await page.getByRole('tab',{name:'图片与声音',exact:true}).click();
  await page.getByRole('button',{name:'编辑正面像素素材',exact:true}).waitFor();
  const labels=await page.locator('.resource-cards figcaption').allTextContents();
  assert.deepEqual(labels.slice(0,3),['正面','背面','菜单图标']);
  await page.screenshot({path:out+'/ordered-native-art.png'});
  const source=input.drafts.find(d=>d.table==='assets'&&d.value.source_target);
  assert(source);
  await page.locator('#activities button[data-id="assets"]').click();
  await page.locator('#px-bundles').selectOption(source.id);
  const readDraft=()=>page.evaluate(id=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+id)||'null'),source.id);
  await page.locator('#px-clear-source').waitFor();
  await page.locator('#px-clear-source').click();
  await page.locator('#px-clear-source').waitFor({state:'hidden'});
  const cleared=(await readDraft()).value,expected=structuredClone(source.value);delete expected.source_target;
  assert.deepEqual(cleared,expected);
  await page.locator('#px-undo').click();
  await page.locator('#px-clear-source').waitFor();
  // Undo to the saved baseline removes the local draft entirely.
  assert.equal(await readDraft(),null);
  await page.locator('#px-redo').click();
  await page.locator('#px-clear-source').waitFor({state:'hidden'});
  const response=page.waitForResponse(r=>r.url().endsWith('/api/studio/save-asset'));
  await page.locator('#px-save').click();assert.equal((await response).status(),200);
  await page.reload();await page.locator('#activities button[data-id="assets"]').click();
  await page.locator('#px-bundles').selectOption(source.id);
  await page.locator('#px-clear-source').waitFor({state:'hidden'});
  const saved=await(await page.request.get(base+'/api/studio/asset?id='+source.id)).json();
  assert.deepEqual(saved.value,expected);
  for(const d of input.drafts.filter(d=>d.table==='species')){
   const current=await(await page.request.get(base+'/api/studio/record?table=species&id='+d.id)).json();
   assert.deepEqual(current.value,d.value);
  }
  assert.deepEqual(errors,[]);
  fs.writeFileSync(out+'/report.json',JSON.stringify({passed:true,actual_codex:false,errors,scope:'Final resource order; closing origin shortcut preserves all pixels and actual species bindings, supports undo/redo, saves and survives reload.'},null,2));
 }catch(e){await page.screenshot({path:out+'/failure.png'});throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
