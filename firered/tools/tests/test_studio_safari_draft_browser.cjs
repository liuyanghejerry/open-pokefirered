const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 for(const [suffix,x] of [['Left',3],['Mid',4],['Right',5]]){
  await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('FuchsiaCity_SafariZone_Entrance_EventScript_EntryTrigger'+suffix);await page.getByRole('button',{name:'载入选中内容',exact:true}).click();
  await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();
  await page.getByLabel('场景预览地图',{exact:true}).selectOption('FuchsiaCity_SafariZone_Entrance');await page.getByLabel('场景起点 X',{exact:true}).fill(String(x));await page.getByLabel('场景起点 Y',{exact:true}).fill('3');await page.getByLabel('演出 NPC 标识（可留空）',{exact:true}).fill('');
  await page.getByLabel('初始剧情状态 JSON',{exact:true}).fill(JSON.stringify({variables:{VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE:0},bag:{},party:[{species:'PIKACHU',level:20,moves:['THUNDER_SHOCK']}]}));
  await page.getByRole('button',{name:'预览当前脚本草稿',exact:true}).click();const frame=page.frameLocator('iframe[title="游戏场景预览"]');await frame.locator('#seek').waitFor({timeout:30000});await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<300;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
  let o;for(let tick=30;tick<5800;tick+=30){await frame.locator('#seek').fill(String(tick));o=await frame.locator('body').evaluate(()=>window.studioSceneObservation());assert.equal(o.error,null);if(o.state.finished)break;await frame.locator('#a').click();}
  assert.equal(o.state.finished,true,JSON.stringify(o.state));assert.equal(o.state.source,'draft');assert.equal(o.state.map,'SafariZone_Center');assert.equal(o.state.money,2500);assert.equal(o.state.bag.SAFARI_BALL,30);assert.equal(o.state.script_locked,false);assert.deepEqual(o.state.player,[26*16,30*16]);
  await frame.locator('canvas').screenshot({path:`/tmp/studio-safari-${suffix}.png`});await page.getByRole('button',{name:'关闭实际场景',exact:true}).click();
 }
 assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Safari Left/Mid/Right native draft/WASM: one fee, 30 balls, correct destination, released controls; zero saves/page errors.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
