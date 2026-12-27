const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('FiveIsland_WaterLabyrinth_EventScript_EggGentleman');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();
 await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();await page.getByLabel('场景预览地图',{exact:true}).selectOption('FiveIsland_WaterLabyrinth');await page.getByLabel('场景起点 X',{exact:true}).fill('14');await page.getByLabel('场景起点 Y',{exact:true}).fill('12');await page.getByLabel('演出 NPC 标识（可留空）',{exact:true}).fill('1');
 await page.getByText('试玩队伍与背包',{exact:true}).click();
 for(const [friendship,count,awarded] of [[0,1,false],[255,1,true],[255,6,false]]){
  await page.getByLabel('初始剧情状态 JSON',{exact:true}).fill(JSON.stringify({flags:{},variables:{},party:Array.from({length:count},()=>({species:'PIDGEY',level:5,moves:['GROWL']}))}));
  await page.getByLabel('试玩队员 1 亲密度（可留空）',{exact:true}).fill(String(friendship));
  const before=await page.evaluate(()=>JSON.stringify({...localStorage}));await page.getByRole('button',{name:'预览当前脚本草稿',exact:true}).click();
  const frame=page.frameLocator('iframe[title="游戏场景预览"]');await frame.locator('#seek').waitFor({timeout:120000});await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<300;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
  let observed;
  for(let tick=60;tick<4000;tick+=50){await frame.locator('#seek').fill(String(tick));observed=await frame.locator('body').evaluate(()=>window.studioSceneObservation());assert.equal(observed.error,null);if(observed.state.finished)break;await frame.locator('#a').click();}
  assert.equal(observed.state.finished,true);assert.equal(observed.state.script_locked,false);assert.equal(observed.state.party[0].friendship,friendship);assert.equal(observed.state.party.length,count+Number(awarded));assert.equal(observed.state.party.filter(m=>m.is_egg).length,Number(awarded));assert.equal(observed.state.watch.FLAG_GOT_TOGEPI_EGG,awarded);assert.equal(observed.state.watch.FLAG_NO_ROOM_FOR_TOGEPI_EGG,count===6);
  assert.equal(await page.evaluate(()=>JSON.stringify({...localStorage})),before);await page.getByRole('button',{name:'关闭实际场景',exact:true}).click();
 }
 assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Native egg script editable WASM: friendship refusal, real egg gift, full-party refusal, release, unchanged drafts; zero saves/errors.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
