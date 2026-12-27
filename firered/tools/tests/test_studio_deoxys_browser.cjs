const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');

(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');
 await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('BirthIsland_Exterior_EventScript_Triangle');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();

 await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();
 await page.getByLabel('场景预览地图',{exact:true}).selectOption('BirthIsland_Exterior');await page.getByLabel('场景起点 X',{exact:true}).fill('15');await page.getByLabel('场景起点 Y',{exact:true}).fill('13');await page.getByLabel('演出 NPC 标识（可留空）',{exact:true}).fill('LOCALID_BIRTH_ISLAND_EXTERIOR_ROCK');

 for(const source of ['built','draft']) {
  await page.getByLabel('初始剧情状态 JSON',{exact:true}).fill(JSON.stringify({party:[{species:"PIKACHU",level:40,moves:["THUNDER_SHOCK"]}],variables:{VAR_DEOXYS_INTERACTION_NUM:10,VAR_DEOXYS_INTERACTION_STEP_COUNTER:0}}));
  const before=await page.evaluate(()=>JSON.stringify({...localStorage}));
  await page.getByRole('button',{name:source==='draft'?'预览当前脚本草稿':'打开 / 刷新实际场景',exact:true}).click();
  const frame=page.frameLocator('iframe[title="游戏场景预览"]');
  await frame.locator('#seek').waitFor({timeout:60000});
  await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<600;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
  let o;
  for(const tick of [1,60,122,130,205,300,450,600,1200]) {
   await frame.locator('#seek').fill(String(tick));
   o=await frame.locator('body').evaluate(()=>window.studioSceneObservation());
   assert.equal(o.error,null);assert.equal(o.state.source,source);
   await frame.locator('canvas').screenshot({path:`/tmp/studio-deoxys-${source}-${tick}.png`});
  }
  require('node:fs').writeFileSync(`/tmp/studio-deoxys-${source}-observation.json`,JSON.stringify(o,null,2));
  assert.ok(o.state.battle,'native scene must reach battle');
  assert.equal(await page.evaluate(()=>JSON.stringify({...localStorage})),before);
  await page.getByRole('button',{name:'关闭实际场景',exact:true}).click();
 }
 assert.equal(saves,0);assert.deepEqual(errors,[]);
 console.log('Deoxys built/draft WASM cutscene reached battle; keyframes captured; zero saves/errors/storage mutations.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
