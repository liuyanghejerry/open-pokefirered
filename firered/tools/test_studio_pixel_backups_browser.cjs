const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1000}}),errors=[];let saves=0;
 page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/save-asset',r=>{saves++;return r.abort();});
 try{
  await page.goto('http://127.0.0.1:8080/studio/');
  const backup=await page.evaluate(async()=>{const s=await import('/studio/project-draft.js'),value=StudioPixels.blank('Lost art');value.id='lost-art';value.tiles=[{id:'tile',name:'Leaf',pixels:Array(64).fill(4)}];value.sprites=[{id:'npc',name:'Actor',width:16,height:16,frames:Array.from({length:3},()=>Array(256).fill(4)),fps:6,npc_graphics:'OBJ_EVENT_GFX_STUDIO_BACKUP'}];const draft={value,revision:'old',dirty:true};await s.writePixelDraft(value.id+'.conflict',draft);await s.archivePixelDraft(value.id,draft);await s.archivePixelDraft(value.id,draft);return draft;});
  await page.locator('[data-id="assets"]').click();await page.waitForFunction(()=>!document.querySelector('#pixel-editor').inert);
  await page.locator('#px-new-bundle').click();await page.locator('#px-new').click();const currentId=await page.locator('#px-bundles').inputValue();
  await page.locator('#px-backups').click();assert.equal(await page.locator('#px-backup-list option').count(),3);
  const downloadPromise=page.waitForEvent('download');await page.locator('#px-backup-export').click();const download=await downloadPromise;const stream=await download.createReadStream(),chunks=[];for await(const c of stream)chunks.push(c);assert.deepEqual(JSON.parse(Buffer.concat(chunks).toString()),backup.value);
  await page.locator('#px-backup-restore').click();await page.waitForFunction(()=>!document.querySelector('#px-backup-dialog').open);const id=await page.locator('#px-bundles').inputValue();assert.notEqual(id,backup.value.id);
  const result=await page.evaluate(async({id,currentId})=>{const s=await import('/studio/project-draft.js');return {restored:await s.readPixelDraft(id),current:await s.readPixelDraft(currentId),backups:await s.pixelBackups(),drafts:await s.pixelDrafts()};},{id,currentId});
  assert.deepEqual(result.restored.value.tiles,backup.value.tiles);assert.equal(result.restored.value.sprites[0].npc_graphics,undefined);assert.equal(result.restored.revision,'new');assert.equal(result.current.value.tiles.length,1);assert.equal(result.backups.length,3);assert.ok(result.drafts.every(r=>r.value.id!=='lost-art'));
  await page.reload();await page.locator('[data-id="assets"]').click();await page.waitForFunction(()=>!document.querySelector('#pixel-editor').inert);assert.equal(await page.locator('#px-bundles').inputValue(),id);await page.locator('#px-backups').click();assert.equal(await page.locator('#px-backup-list option').count(),3);await page.screenshot({path:'/tmp/studio-pixel-backups.png'});assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Backup enumeration, legacy compatibility, unique archives, JSON export, unbound recovery, previous draft retention and refresh passed.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
