// Two opt-in live Codex image requests, run in the owned-project harness.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),fs=require('node:fs'),assert=require('node:assert/strict');
(async()=>{
 const base=process.env.STUDIO_URL,out=process.env.STUDIO_FOCUS_OUTPUT,input=JSON.parse(fs.readFileSync(out+'/input.json'));
 const browser=await chromium.launch(),p=await browser.newPage({viewport:{width:1500,height:1050}}),errors=[],writes=[],results=[];p.setDefaultTimeout(60000);
 p.on('pageerror',e=>errors.push(e.message));p.on('request',r=>{if(r.method()==='POST'&&/\/(content-save|save-record|save-asset|save-regions|save-world-maps)$/.test(r.url()))writes.push(r.url());});
 try{
  const replay=process.env.STUDIO_REGION_VISUAL_REPLAY;
  if(replay){
   await p.route('**/api/studio/assistant-start',route=>{const kind=route.request().postDataJSON().context.visuals[0].kind;return route.fulfill({json:JSON.parse(fs.readFileSync(replay+'/'+kind+'-job.json'))});});
   for(const kind of ['region','world']){const result=JSON.parse(fs.readFileSync(replay+'/'+kind+'-job.json'));await p.route('**/api/studio/assistant-job?id='+result.id,route=>route.fulfill({json:result}));}
  }
  await p.goto(base+'/studio/');await p.locator('#activities button[data-id="regions"]').waitFor();
  await p.evaluate(ds=>{for(const d of ds)localStorage.setItem(d.table==='assets'?`firered.studio.pixel.v1.${d.id}`:['regions','world-maps'].includes(d.table)?`firered.studio.region-draft.v1.${d.table}`:`firered.studio.draft.v1.${d.table}.${d.id}`,JSON.stringify({value:d.value,revision:d.revision}));},input.drafts);
  await p.locator('#activities button[data-id="regions"]').click();await p.locator('#region-search').fill('Custom_Linked_Art');
  await p.waitForFunction(()=>document.querySelector('#region-canvas').dataset.selectedMap==='Custom_Linked_Art');
  await p.getByLabel('区域名称',{exact:true}).fill('Manual Region');await p.getByLabel('区域名称',{exact:true}).dispatchEvent('change');
  const run=async(kind,prompt)=>{
   await p.locator('#assistant-open').click();const check=p.getByLabel('附上当前画面',{exact:true});
   if(await check.isChecked())await check.dispatchEvent('change');else await check.check();await p.locator('#ai-visual-preview img').waitFor();
   await p.locator('#ai-prompt').fill(prompt);const response=p.waitForResponse(r=>r.url().endsWith('/api/studio/assistant-start'));await p.locator('#ai-send').click();
   const started=await response;assert.equal(started.status(),200,await started.text());const body=started.request().postDataJSON(),job=await started.json();
   assert.equal(job.visuals[0].kind,kind);assert(!JSON.stringify(job.visuals).includes('data:image'));
   fs.writeFileSync(out+'/'+kind+'-picture.png',Buffer.from(body.context.visuals[0].image.split(',')[1],'base64'));
   fs.writeFileSync(out+'/'+kind+'-context.json',JSON.stringify(body.context,null,2));
   let result;const deadline=Date.now()+960000;
   while(Date.now()<deadline){if(replay)result=JSON.parse(fs.readFileSync(replay+'/'+kind+'-job.json'));else{const r=await p.request.get(base+'/api/studio/assistant-job?id='+job.id);assert(r.ok());result=await r.json();}fs.writeFileSync(out+'/'+kind+'-job.json',JSON.stringify(result,null,2));if(!result.running)break;await new Promise(r=>setTimeout(r,1500));}
   assert.equal(result.running,false,'Inspect same job handle if observation expires');assert.equal(result.error,null,JSON.stringify(result));assert(result.usage?.input_tokens>0);
   await p.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await p.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用到本机草稿'));
   results.push({kind,actual_codex:!replay,replayed_actual_codex:Boolean(replay),usage:result.usage,visuals:result.visuals,notes:result.plan.notes});return {body,result};
  };
  const regionBefore=await p.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.region-draft.v1.regions')).value);
  const region=await run('region','查看区域总览附图，在 notes 描述图里地图和人物的颜色、形状。只用 region.place 把 Custom_Linked_Art 移到 kanto 的 x=2002,y=2000。保留手工区域名 Manual Region、所有其他位置、连接、出口、NPC、素材及关联草稿。不要保存或构建。');
  assert.equal(region.body.context.visuals[0].selected,'Custom_Linked_Art');assert(region.body.context.visuals[0].maps.some(m=>m.id==='Custom_Linked_Art'&&m.width===12&&m.height===10));
  const actualRegion=await p.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.region-draft.v1.regions')).value),expectedRegion=structuredClone(regionBefore);expectedRegion.regions.find(r=>r.id==='kanto').positions.Custom_Linked_Art={x:2002,y:2000};assert.deepEqual(actualRegion,expectedRegion);
  await p.screenshot({path:out+'/region-after.png',fullPage:true});await p.getByRole('button',{name:'撤销整组应用',exact:true}).click();await p.waitForFunction(()=>document.querySelector('#ai-progress').textContent==='已恢复应用前草稿');assert.deepEqual(await p.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.region-draft.v1.regions')).value),regionBefore);
  await p.locator('#ai-close').click();await p.getByRole('tab',{name:'玩家地区大地图',exact:true}).click();
  await p.locator('#world-tool').waitFor();
  await p.getByLabel('区域名称',{exact:true}).fill('Manual World');await p.getByLabel('区域名称',{exact:true}).dispatchEvent('change');
  const worldBefore=await p.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.region-draft.v1.world-maps')).value);
  const world=await run('world','查看当前玩家地区大地图附图，在 notes 描述底图和地点标记的颜色、布局。只用 world.paint 将当前 kanto 区域的 [0,0] 一格画为雪地 material=4；保留手工名称 Manual World、全部地点、绑定、飞行落点、其他格子及全部其他草稿，不保存或构建。');
  assert.equal(world.body.context.table,'world-maps');assert.equal(world.body.context.visuals[0].region_id,'kanto');
  const actualWorld=await p.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.region-draft.v1.world-maps')).value),expectedWorld=structuredClone(worldBefore);expectedWorld.regions.find(r=>r.id==='kanto').cells[0]=4;assert.deepEqual(actualWorld,expectedWorld);
  await p.screenshot({path:out+'/world-after.png',fullPage:true});await p.getByRole('button',{name:'撤销整组应用',exact:true}).click();await p.waitForFunction(()=>document.querySelector('#ai-progress').textContent==='已恢复应用前草稿');assert.deepEqual(await p.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.region-draft.v1.world-maps')).value),worldBefore);
  for(const d of input.drafts.filter(d=>!['regions','world-maps'].includes(d.table))){const stored=await p.evaluate(d=>JSON.parse(localStorage.getItem(d.table==='assets'?`firered.studio.pixel.v1.${d.id}`:`firered.studio.draft.v1.${d.table}.${d.id}`)),d);assert.deepEqual(stored.value,d.value);}
  assert.deepEqual(errors,[]);assert.deepEqual(writes,[]);
  fs.writeFileSync(out+'/report.json',JSON.stringify({complete:true,actual_codex:!replay,replayed_actual_codex:Boolean(replay),results,manual_region_and_world_edits_preserved:true,unrelated_drafts_preserved:true,apply_and_undo:true,content_writes:writes,errors},null,2));
 }catch(e){await p.screenshot({path:out+'/failure.png'});fs.writeFileSync(out+'/failure.txt',await p.locator('body').innerText());throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
