// Real native copy/edit/bind/save/reload in an owned disposable Studio project.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{const base=process.env.STUDIO_URL,out=process.env.STUDIO_FOCUS_OUTPUT,b=await chromium.launch(),p=await b.newPage({viewport:{width:1500,height:1050}}),errors=[];p.on('pageerror',e=>errors.push(e.message));p.setDefaultTimeout(30000);try{
 await p.goto(base+'/studio/');await p.getByRole('button',{name:'像素素材',exact:true}).click();await p.locator('#px-title summary').click();
 const draft=()=>p.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value);
 const save=async()=>{const response=p.waitForResponse(r=>r.url().endsWith('/api/studio/save-asset'));await p.locator('#px-save').click();const r=await response;assert(r.ok(),await r.text());await p.waitForFunction(()=>document.querySelector('#px-dirty').textContent==='已保存');};
 const rows=[];
 for(const name of ['forest','city','desert','savanna','crag','volcano','snow','cave','beach','seafloor','river','sky','stars','pokecenter','tiles','simple']){
  const slot='storage_wallpaper_'+name;await p.locator('#px-title-slot').selectOption('screen:'+slot);await p.locator('#px-copy-title').click();
  await p.waitForFunction(slot=>JSON.parse(localStorage.getItem('firered.studio.pixel.v1.'+document.querySelector('#px-bundles').value))?.value?.source_resource?.screen_layer===slot,slot);
  const original=await draft();assert.equal(original.source_resource.viewport[0],160);assert.equal(original.source_resource.viewport[1],144);
  await p.locator('#px-title-original-stack').click();assert.deepEqual((await draft()).screen_layers[slot],original.source_resource.prefab_layers);
  await p.locator('#px-remove-item').click();assert.deepEqual((await draft()).prefabs,original.prefabs,'bound layer must be protected');
  await p.locator('#px-palette button').nth(1).click();const old=(await draft()).palette[1];await p.locator('#px-color').fill('#8040a0');await p.locator('#px-color').dispatchEvent('change');assert.equal((await draft()).palette[1],'#8040a0');
  await p.locator('#px-undo').click();assert.equal((await draft()).palette[1],old);await p.locator('#px-redo').click();assert.equal((await draft()).palette[1],'#8040a0');
  const pixels=await p.locator('#px-title-preview').evaluate(c=>{const rgba=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let transparent=0,opaque=0;for(let i=3;i<rgba.length;i+=4){if(!rgba[i])transparent++;else opaque++;}return {size:[c.width,c.height],transparent,opaque};});assert.deepEqual(pixels.size,[160,144]);assert(pixels.transparent>0&&pixels.opaque>20000);
  await save();rows.push({slot,id:original.id,value:await draft(),image:await p.locator('#px-title-preview').evaluate(c=>c.toDataURL())});
 }
 await p.reload();await p.getByRole('button',{name:'像素素材',exact:true}).click();await p.locator('#px-title summary').click();
 for(const row of rows){await p.locator('#px-bundles').selectOption(row.id);await p.locator('#px-title-slot').selectOption('screen:'+row.slot);await p.waitForFunction(()=>document.querySelector('#px-dirty').textContent==='已保存');assert.equal(await p.locator('#px-title-preview').evaluate(c=>c.toDataURL()),row.image);}
 const last=rows.at(-1);await p.locator('#px-unbind-title').click();assert(!(await draft()).screen_layers[last.slot]);await save();await p.reload();await p.getByRole('button',{name:'像素素材',exact:true}).click();await p.locator('#px-bundles').selectOption(last.id);await p.locator('#px-title summary').click();await p.locator('#px-title-slot').selectOption('screen:'+last.slot);assert.equal(await p.locator('#px-unbind-title').isDisabled(),true);
 await p.locator('#px-title-original-stack').click();await save();await p.screenshot({path:out+'/manual-editor.png',fullPage:true});assert.deepEqual(errors,[]);
 fs.writeFileSync(out+'/report.json',JSON.stringify({complete:true,templates:16,real_http_save:true,all_templates_save_reload_preview_exact:true,manual_palette_undo_redo:true,bound_layer_delete_protected:true,transparent_borders:true,unbind_save_reload_rebind:true,errors},null,2));
 }catch(e){await p.screenshot({path:out+'/failure.png'});fs.writeFileSync(out+'/failure.txt',await p.locator('body').innerText());throw e;}finally{await b.close();}})().catch(e=>{console.error(e);process.exitCode=1;});
