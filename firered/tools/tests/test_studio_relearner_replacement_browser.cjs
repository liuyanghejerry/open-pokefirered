const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');
 await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('TwoIsland_House_EventScript_MoveManiac');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();

 await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();
 await page.getByLabel('场景预览地图',{exact:true}).selectOption('TwoIsland_House');await page.getByLabel('场景起点 X',{exact:true}).fill('7');await page.getByLabel('场景起点 Y',{exact:true}).fill('6');await page.getByLabel('演出 NPC 标识（可留空）',{exact:true}).fill('');
 const original=['GROWL','EMBER','SMOKESCREEN','METAL_CLAW'];
 for(const cancel of [true,false]){
  await page.getByLabel('初始剧情状态 JSON',{exact:true}).fill(JSON.stringify({bag:{BIG_MUSHROOM:1},party:[{species:'CHARMANDER',level:20,moves:original}]}));
  const before=await page.evaluate(()=>JSON.stringify({...localStorage}));await page.getByRole('button',{name:'预览当前脚本草稿',exact:true}).click();
  const frame=page.frameLocator('iframe[title="游戏场景预览"]');await frame.locator('#seek').waitFor({timeout:120000});await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<300;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
  const observe=()=>frame.locator('body').evaluate(()=>window.studioSceneObservation());
  const advance=async n=>{const o=await observe();await frame.locator('#seek').fill(String(o.state.frame+n));};
  for(let i=0;i<100;i++){await advance(30);if((await observe()).state.menu?.move_selection)break;await frame.locator('#a').click();}
  let o=await observe();assert.equal(o.error,null);assert.equal(o.state.source,'draft');assert.equal(o.state.menu.move_selection.move,'SCRATCH');assert.deepEqual(o.state.party[0].moves.map(m=>m[0]),original);assert.equal(o.state.bag.BIG_MUSHROOM,1);
  await advance(60);await frame.locator('canvas').screenshot({path:'/tmp/studio-relearner-replacement-choice.png'});
  if(cancel)await frame.locator('#b').click();else{await frame.locator('#down').click();await frame.locator('#down').click();assert.equal((await observe()).state.menu.summary_cursor,2);await frame.locator('#a').click();}
  for(let i=0;i<100;i++){await advance(30);const state=(await observe()).state;if(state.finished)break;if(cancel&&!state.dialogue&&['Party','MoveChoice'].includes(state.menu?.state)){await advance(30);await frame.locator('#b').click();}else await frame.locator('#a').click();}
  o=await observe();assert.equal(o.error,null);assert.equal(o.state.finished,true);assert.equal(o.state.script_locked,false);assert.equal(o.state.bag.BIG_MUSHROOM||0,cancel?1:0);assert.deepEqual(o.state.party[0].moves.map(m=>m[0]),cancel?original:['GROWL','EMBER','SCRATCH','METAL_CLAW']);
  await frame.locator('canvas').screenshot({path:`/tmp/studio-relearner-replacement-${cancel?'cancel':'replace'}.png`});
  assert.equal(await page.evaluate(()=>JSON.stringify({...localStorage})),before);await page.getByRole('button',{name:'关闭实际场景',exact:true}).click();
 }
 assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Native relearner draft/WASM: cancel preserves moves/materials; replace changes third slot and charges one mushroom; unlock, unchanged storage, zero saves/errors.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
