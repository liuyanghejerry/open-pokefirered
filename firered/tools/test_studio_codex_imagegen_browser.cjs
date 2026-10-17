// Opt-in live native generation. Run only through the owned-project wrapper.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),crypto=require('node:crypto');
(async()=>{
 const base=process.env.STUDIO_URL,out=process.env.STUDIO_FOCUS_OUTPUT;
 assert(base&&out,'Requires owned-project harness');
 const input=JSON.parse(fs.readFileSync(path.join(out,'input.json')));
 assert.equal(input.proposal.images.length,1);assert.equal(input.proposal.drafts.length,0);
 const browser=await chromium.launch();
 try{
  const page=await browser.newPage({viewport:{width:1440,height:1100}}),errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(p=>sessionStorage.setItem('firered.studio.review-proposal.v1',JSON.stringify(p)),input.proposal);
  await page.goto(base+'/studio/');
  const response=page.waitForResponse(r=>r.url().endsWith('/api/studio/image-generate'));
  await page.getByRole('button',{name:'通过本机 Codex 生成这些草稿',exact:true}).click();
  const started=await response;assert(started.ok(),await started.text());const handle=await started.json();
  fs.writeFileSync(path.join(out,'handle.json'),JSON.stringify({base,...handle},null,2));
  let result,finished=false;const deadline=Date.now()+960000;
  while(Date.now()<deadline){
   const r=await page.request.get(base+'/api/studio/assistant-job?id='+encodeURIComponent(handle.id));assert(r.ok());result=await r.json();
   fs.writeFileSync(path.join(out,'job.json'),JSON.stringify(result,null,2));
   if(!result.running){finished=true;break;}
   await new Promise(r=>setTimeout(r,5000));
  }
  assert(finished,'Observation deadline reached; inspect same handle, do not restart generation');
  assert(!result.error,result.error);assert.equal(result.images.length,1);
  const image=result.images[0],receipt=result.image_receipts[0];
  assert.equal(image.provider,'codex-imagegen');assert.equal(receipt.transport,'codex-cli-native');assert(receipt.new_managed_png_verified);assert(receipt.transparent);
  const raw=Buffer.from(image.image.split(',')[1],'base64');
  assert.equal(crypto.createHash('sha256').update(raw).digest('hex'),receipt.sha256);assert.equal(image.sha256,receipt.sha256);
  fs.writeFileSync(path.join(out,'generated.png'),raw);
  await page.getByRole('button',{name:'进入像素编辑器精修',exact:true}).waitFor({timeout:15000});
  await page.screenshot({path:path.join(out,'gallery.png'),fullPage:true});
  await page.getByRole('button',{name:'进入像素编辑器精修',exact:true}).click();
  await page.locator('#px-import-dialog').waitFor();assert.equal(await page.locator('#px-import-cols').inputValue(),'3');
  await page.locator('#px-import-fit').check();await page.locator('#px-import-palette').selectOption('extract');
  await page.locator('#px-confirm-import').click();
  const draft=()=>page.evaluate(id=>Object.keys(localStorage).filter(k=>k.startsWith('firered.studio.pixel.v1.')).map(k=>JSON.parse(localStorage.getItem(k)).value).find(v=>v.source_draft===id),image.id);
  const original=await draft();assert.equal(original.sprites[0].frames.length,9);
  await page.locator('#px-kind').selectOption('sprites');await page.locator('#px-frame').selectOption('0');
  const old=original.sprites[0].frames[0][34],color=old===15?14:15;
  await page.locator('#px-palette button').nth(color).click();await page.locator('#px-canvas').scrollIntoViewIfNeeded();
  const bounds=await page.locator('#px-canvas').boundingBox();await page.mouse.click(bounds.x+2.5*bounds.width/16,bounds.y+2.5*bounds.height/32);
  assert.equal((await draft()).sprites[0].frames[0][34],color);
  await page.locator('#px-undo').click();assert.deepEqual(await draft(),original);
  await page.locator('#px-redo').click();assert.equal((await draft()).sprites[0].frames[0][34],color);
  const reread=await page.request.get(base+'/api/studio/image-draft?id='+image.id);assert(reread.ok());assert.equal((await reread.json()).image,image.image);
  await page.screenshot({path:path.join(out,'refinement.png'),fullPage:true});assert.deepEqual(errors,[]);
  fs.writeFileSync(path.join(out,'report.json'),JSON.stringify({complete:true,scope:'Native Codex generation through Studio UI into original draft library and manual pixel refinement',proposal_source:'Deterministic image-only proposal, not a text-model call',actual_native_generation:true,receipt,nine_frames:true,manual_edit_undo_redo:true,original_png_unchanged:true,formal_assets_saved:false},null,2));
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
