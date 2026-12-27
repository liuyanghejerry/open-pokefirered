const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{
 const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1050}}),base=process.env.STUDIO_URL,out=process.env.STUDIO_FOCUS_OUTPUT,errors=[];
 page.setDefaultTimeout(90000);page.on('pageerror',e=>errors.push(e.message));
 try{
  const open=async id=>{await page.locator('#activities button[data-id="species"]').click();await page.locator('#search').fill(id);await page.locator('#records button').filter({hasText:id}).first().click();await page.getByRole('tab',{name:'图片与声音',exact:true}).click();await page.getByLabel('图鉴足迹',{exact:true}).waitFor();};
  await page.goto(base+'/studio/');await open('RATTATA');
  const original=(await(await page.request.get(base+'/api/studio/record?table=species&id=RATTATA')).json()).resources.cards.find(c=>c.label==='图鉴足迹').image;
  await page.getByRole('button',{name:'复制图鉴足迹到像素编辑器',exact:true}).click();await page.locator('#px-confirm-import').click();await page.locator('#px-import-dialog').waitFor({state:'hidden'});
  await page.locator('#px-palette button').nth(1).click();await page.locator('#px-zoom').selectOption('8');await page.locator('#px-canvas').click({position:{x:2,y:2}});
  const id=await page.evaluate(()=>localStorage.getItem('firered.studio.pixel.active'));
  await page.getByRole('button',{name:'用于 RATTATA 的图鉴足迹',exact:true}).click();await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
  let response=page.waitForResponse(r=>r.url().endsWith('/api/studio/content-save'));await page.getByRole('button',{name:'保存这组当前草稿',exact:true}).click();assert.equal((await response).status(),200);
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('整组已保存'));await page.locator('#ai-close').click();await open('RATTATA');
  await page.getByRole('button',{name:'编辑图鉴足迹像素素材',exact:true}).click();assert.equal(await page.locator('#px-bundles').inputValue(),id);
  // Keep a second refinement pending; the real worker must include this dependency.
  await page.locator('#px-palette button').nth(1).click();await page.locator('#px-color').fill('#ff0000');await page.locator('#px-color').dispatchEvent('change');await page.locator('#px-canvas').click({position:{x:10,y:2}});
  await page.locator('#assistant-open').click();await page.getByLabel('助手任务',{exact:true}).fill('将 RATTATA 和 CHARMANDER 的图鉴足迹绑定到当前未保存的 '+id+' 素材集里唯一的精灵。用 species.bind-art 的 footprint 位置，保留该素材当前修改和所有其他数据。只做这两项绑定，不新建素材或修改像素。');
  response=page.waitForResponse(r=>r.url().endsWith('/api/studio/assistant-start'));await page.getByRole('button',{name:'生成修改方案',exact:true}).click();const started=await response;assert.equal(started.status(),200,await started.text());fs.writeFileSync(out+'/assistant-request.json',JSON.stringify(started.request().postDataJSON(),null,2));const job=await started.json();let result;
  for(let n=0;n<900;n++){result=await(await page.request.get(base+'/api/studio/assistant-job?id='+job.id)).json();if(!result.running)break;await page.waitForTimeout(1000);}
  fs.writeFileSync(out+'/actual-codex.json',JSON.stringify(result,null,2));assert.equal(result.running,false);assert.equal(result.error,null);assert.equal(result.plan.operations.length,2);assert(result.plan.operations.every(op=>op.tool==='species.bind-art'&&JSON.parse(op.args_json).slot==='footprint'));
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));response=page.waitForResponse(r=>r.url().endsWith('/api/studio/content-save'));await page.getByRole('button',{name:'保存这组当前草稿',exact:true}).click();assert.equal((await response).status(),200);
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('整组已保存'));await page.locator('#ai-close').click();await open('CHARMANDER');await page.screenshot({path:out+'/bound-footprint.png'});
  await open('RATTATA');await page.getByLabel('图鉴足迹',{exact:true}).selectOption('');response=page.waitForResponse(r=>r.url().endsWith('/api/studio/save-record'));await page.locator('#save').click();assert.equal((await response).status(),200);await page.reload();await page.locator('#activities button[data-id="species"]').waitFor();await open('RATTATA');assert.equal(await page.getByLabel('图鉴足迹',{exact:true}).inputValue(),'');
  const finals={species:{},assets:{}};for(const name of ['RATTATA','CHARMANDER'])finals.species[name]=(await(await page.request.get(base+'/api/studio/record?table=species&id='+name)).json()).value;finals.assets[id]=(await(await page.request.get(base+'/api/studio/asset?id='+id)).json()).value;
  const restored=(await(await page.request.get(base+'/api/studio/record?table=species&id=RATTATA')).json()).resources.cards.find(c=>c.label==='图鉴足迹').image;assert.equal(restored,original);assert(finals.species.CHARMANDER.footprint_sprite);assert.deepEqual(errors,[]);
  fs.writeFileSync(out+'/final-values.json',JSON.stringify(finals,null,2));fs.writeFileSync(out+'/report.json',JSON.stringify({passed:true,actual_codex:true,errors,scope:'Native footprint copy/refine/manual bind, real Codex two species bindings using pending pixels, save, resource preview and restore/reload.'},null,2));
 }catch(e){fs.writeFileSync(out+'/failure.txt',await page.locator('body').innerText());await page.screenshot({path:out+'/failure.png'});throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
