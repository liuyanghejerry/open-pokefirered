const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{const base=process.env.STUDIO_URL||'http://127.0.0.1:8081',out=process.env.STUDIO_FOCUS_OUTPUT||'firered/examples/studio-material-capacity',browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1000}}),errors=[],requests=[],writes=[];page.on('pageerror',e=>errors.push(e.message));page.on('request',r=>{if(r.method()==='POST'&&/\/(save[^/]*|content-save|create-map|export)$/.test(new URL(r.url()).pathname))writes.push(r.url());if(r.url().endsWith('/api/studio/map-capacity'))requests.push(r.postDataJSON());});
try{
 await page.goto(base+'/studio/');
 const open=async id=>{await page.getByRole('button',{name:'地图制作',exact:true}).click();await page.locator('#search').fill(id);await page.getByRole('button',{name:id,exact:true}).click();await page.waitForFunction(()=>{const c=document.querySelector('#map');return c?.width>0&&c.dataset.npcCount!==undefined;});};
 await open('PalletTown');await page.locator('#map-capacity').click();const dialog=page.getByRole('dialog',{name:'地图素材容量',exact:true});await dialog.waitFor();assert.equal(await dialog.locator('[data-fits]').getAttribute('data-fits'),'true');assert.equal(requests.length,1);assert.equal(requests[0].id,'PalletTown');assert(requests[0].value.blocks.length>0);
 const posted=requests[0],api=await page.request.post(base+'/api/studio/map-capacity',{data:posted});assert(api.ok());const report=await api.json();assert.equal(report.metatiles.free,295);assert.equal(report.tiles.free,304);await page.screenshot({path:out+'/capacity-desktop.png'});
 await dialog.getByRole('button',{name:'关闭',exact:true}).click();await dialog.waitFor({state:'detached'});
 // A changed, unsaved map is analyzed from its submitted snapshot, not reloaded.
 const pending=structuredClone(posted.value);pending.blocks.fill(0x3001);pending.border_pattern={width:1,height:1,blocks:[0x3001]};pending.border_fill=0x3001;
 const r=await page.request.post(base+'/api/studio/map-capacity',{data:{id:'PalletTown',value:pending}});assert(r.ok());const changed=await r.json();assert.equal(changed.metatiles.visible_native,1);assert(changed.metatiles.visible_native<report.metatiles.visible_native);
 await open('Johto_Azalea_SlowpokeWell_B1F');await page.locator('#map-capacity').click();await dialog.waitFor();assert.equal(await dialog.locator('[data-fits]').getAttribute('data-fits'),'true');assert(requests.at(-1).value.source_document);await dialog.getByRole('button',{name:'关闭',exact:true}).click();
 // A narrower desktop can still reach the diagnostic and close it.
 await page.setViewportSize({width:1000,height:800});await page.locator('#map-capacity').click();await dialog.waitFor();await dialog.getByRole('button',{name:'关闭',exact:true}).click();assert.deepEqual(errors,[]);assert.deepEqual(writes,[]);
 fs.writeFileSync(out+'/browser-report.json',JSON.stringify({passed:true,errors,ordinary:report,pending:changed,source_cave:true,narrow_desktop:true,no_save_requests:true},null,2));
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
