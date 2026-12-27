const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
const fs=require('node:fs'),path=require('node:path'),reward=JSON.parse(fs.readFileSync(path.join(require('node:path').dirname(__dirname),'../assets/items.json'),'utf8')).findIndex(i=>i.name==='NUGGET');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');
 await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('FiveIsland_ResortGorgeous_House_EventScript_Selphy');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();

 await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();
 await page.getByLabel('场景预览地图',{exact:true}).selectOption('FiveIsland_ResortGorgeous_House');await page.getByLabel('场景起点 X',{exact:true}).fill('4');await page.getByLabel('场景起点 Y',{exact:true}).fill('5');await page.getByLabel('演出 NPC 标识（可留空）',{exact:true}).fill('LOCALID_RESORT_GORGEOUS_HOUSE_SELPHY');
 for(const full of [false,true]){
  await page.getByLabel('初始剧情状态 JSON',{exact:true}).fill(JSON.stringify({flags:{FLAG_TEMP_2:false},variables:{VAR_RESORT_GORGEOUS_REQUESTED_MON:25,VAR_RESORT_GORGEOUS_REWARD:reward},party:[{species:'PIKACHU',level:20,moves:['THUNDER_SHOCK']}],bag:full?{NUGGET:999}:{}}));
  const before=await page.evaluate(()=>JSON.stringify({...localStorage}));await page.getByRole('button',{name:'预览当前脚本草稿',exact:true}).click();
  const frame=page.frameLocator('iframe[title="游戏场景预览"]');await frame.locator('#seek').waitFor({timeout:30000}).catch(async e=>{throw Error((await page.locator('#status').textContent())+'; '+e.message);});await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<300;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
  let o;
  for(let tick=60;tick<5800;tick+=30){await frame.locator('#seek').fill(String(tick));o=await frame.locator('body').evaluate(()=>window.studioSceneObservation());assert.equal(o.error,null);assert.equal(o.state.source,'draft');if(o.state.finished)break;await frame.locator('#a').click();}
  assert.equal(o.state.finished,true,JSON.stringify(o.state));assert.equal(o.state.script_locked,false);assert.equal(o.state.bag.NUGGET||0,full?999:1);assert.equal(o.state.watch.VAR_RESORT_GORGEOUS_REQUESTED_MON,0);assert.equal(o.state.watch.FLAG_TEMP_2,true);
  await frame.locator('canvas').screenshot({path:`/tmp/studio-draft-selphy-${full?'full':'reward'}.png`});assert.equal(await page.evaluate(()=>JSON.stringify({...localStorage})),before);await page.getByRole('button',{name:'关闭实际场景',exact:true}).click();
 }
 assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Native Selphy complete draft/WASM: reward and full bag, request clears, lock releases, zero saves/errors/storage mutation.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
