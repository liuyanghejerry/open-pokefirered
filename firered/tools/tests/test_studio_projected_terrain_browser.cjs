// Mock provider only; real proposal validation, draft application and map canvas.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const plan=JSON.parse(fs.readFileSync(path.join(require('node:path').dirname(__dirname),'fixtures/studio-spring-chapter-terrain-plan.json'),'utf8'));
(async()=>{
 const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1450,height:1000}});
 const errors=[],writes=[],jobs=new Map(),requestIds=new Map();let requests=0;
 page.on('pageerror',e=>errors.push(e.message));
 await page.route('**/api/studio/content-save',async route=>{writes.push(route.request().url());await route.abort();});
 await page.route('**/api/studio/assistant-start',async route=>{
  const body=route.request().postDataJSON(),context=body.context;
  if(requestIds.has(body.request_id)){await route.fulfill({json:{id:requestIds.get(body.request_id)}});return;}
  const first=requests===0,id='projected-terrain-'+(++requests);requestIds.set(body.request_id,id);jobs.set(id,{running:true,phase:'正式工具正在校验地形'});
  const next=first?plan:{summary:'扩宽未保存花园',operations:[{tool:'map.resize',target:'Studio_AI_SpringGarden',args_json:JSON.stringify({width:14,height:13,fill:12289})}],notes:[]};
  const task=(async()=>{
   try{
    if(!first){assert.equal(context.table,'project');assert(context.value.operations.some(o=>o.id==='Studio_AI_SpringGarden'&&o.table==='maps'));}
    const response=await page.request.post('http://127.0.0.1:8080/api/studio/content-preview',{data:{plan:next,context},timeout:120000});
    assert(response.ok(),await response.text());const proposal=await response.json();assert.equal(proposal.drafts.length,1);assert.equal(proposal.drafts[0].table,'project');
    jobs.set(id,{running:false,phase:'方案就绪',proposal});
   }catch(e){errors.push(e.message);jobs.set(id,{running:false,error:e.message});}
  })();
  await route.fulfill({json:{id}});
 });
 await page.route('**/api/studio/assistant-job?*',route=>route.fulfill({json:jobs.get(new URL(route.request().url()).searchParams.get('id'))}));
 const draft=()=>page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.draft.v1.project.content')).value);
 const openGarden=async()=>{
  await page.locator('[data-id="project"]').click();
  await page.locator('.authoring-operation').filter({hasText:'maps · Studio_AI_SpringGarden'}).getByRole('button',{name:'在画布编辑',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('正在编辑内容草稿'));
 };
 try{
  await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();
  await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
  await page.locator('#assistant-open').click();await page.locator('#ai-prompt').fill('新建春泉花园并绘制地形');await page.locator('#ai-send').click();
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click({timeout:120000});
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
  const initial=await draft();const map=initial.operations.find(o=>o.table==='maps'&&o.id==='Studio_AI_SpringGarden');
  assert.equal(map.action,'create');assert.equal(map.value.height,13);assert(map.value.extra.length>0);
  assert(initial.operations.some(o=>o.table==='events'&&o.id==='Studio_AI_SpringGarden'));
  await page.locator('#ai-close').click();await openGarden();
  await page.screenshot({path:'/tmp/studio-projected-terrain-canvas.png'});
  await page.reload();await openGarden();assert.deepEqual(await draft(),initial);
  await page.locator('#reconnect-terrain').click();
  await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('已重算本地图'));
  const connected=await draft();assert.notDeepEqual(connected,initial);
  assert.notDeepEqual(connected.operations.find(o=>o.table==='maps'&&o.id==='Studio_AI_SpringPath').value.blocks,initial.operations.find(o=>o.table==='maps'&&o.id==='Studio_AI_SpringPath').value.blocks);
  await page.screenshot({path:'/tmp/studio-connected-terrain-canvas.png'});
  await page.locator('#undo-reconnect').click();
  await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('已撤销整组'));
  assert.deepEqual(await draft(),initial);

  await page.locator('#assistant-open').click();await page.locator('#ai-prompt').fill('扩宽这张未保存的花园');await page.locator('#ai-send').click();
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click({timeout:120000});
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
  assert.equal((await draft()).operations.find(o=>o.table==='maps'&&o.id==='Studio_AI_SpringGarden').value.width,14);
  assert.equal(await page.evaluate(()=>localStorage.getItem('firered.studio.draft.v1.maps.Studio_AI_SpringGarden')),null);
  await page.getByRole('button',{name:'撤销整组应用',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已恢复'));
  assert.deepEqual(await draft(),initial);assert.deepEqual(errors,[]);assert.deepEqual(writes,[]);
  console.log('Projected terrain passed: new maps, real brushes, pending NPCs, canvas, refresh, AI context resize and undo; provider mocked, no content saved.');
 }catch(e){await page.screenshot({path:'/tmp/studio-projected-terrain-failure.png'});throw e;}
 finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
