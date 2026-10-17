const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');
 await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('NavelRock_Base_EventScript_Lugia');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();

 await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();
 await page.getByLabel('场景预览地图',{exact:true}).selectOption('NavelRock_Base');await page.getByLabel('场景起点 X',{exact:true}).fill('10');await page.getByLabel('场景起点 Y',{exact:true}).fill('16');await page.getByLabel('演出 NPC 标识（可留空）',{exact:true}).fill('LOCALID_NAVEL_ROCK_LUGIA');
 await page.getByLabel('初始剧情状态 JSON',{exact:true}).fill(JSON.stringify({party:[{species:'CHARIZARD',level:100,moves:['GROWL']}],bag:{MASTER_BALL:1}}));
 const before=await page.evaluate(()=>JSON.stringify({...localStorage}));await page.getByRole('button',{name:'预览当前脚本草稿',exact:true}).click();
 const frame=page.frameLocator('iframe[title="游戏场景预览"]');await frame.locator('#seek').waitFor({timeout:120000});await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<300;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
 const observe=()=>frame.locator('body').evaluate(()=>window.studioSceneObservation());
 const advance=async()=>{const v=await observe();await frame.locator('#seek').fill(String(v.state.frame+30));};
 for(let i=0;i<100;i++){await advance();if((await observe()).state.battle?.phase==='menu')break;await frame.locator('#a').click();}
 assert.equal((await observe()).state.battle.phase,'menu');
 await frame.locator('#right').click();await frame.locator('#a').click();assert.equal((await observe()).state.battle.phase,'bag');
 await frame.locator('#right').click();await frame.locator('#a').click();await frame.locator('#a').click();
 for(let i=0;i<180;i++){await advance();if((await observe()).state.finished)break;await frame.locator('#b').click();}
 const observed=await observe();assert.equal(observed.error,null);assert.equal(observed.state.finished,true);assert.equal(observed.state.watch.VAR_RESULT,7);
 const caught=observed.state.party.find(m=>m.species==='LUGIA');assert(caught);assert.equal(caught.level,70);assert.equal(caught.modern_fateful_encounter,true);assert.equal(caught.held_item,null);assert.equal(observed.state.watch.FLAG_FOUGHT_LUGIA,true);assert.equal(observed.state.watch.FLAG_SYS_SPECIAL_WILD_BATTLE,false);assert.equal(observed.state.script_locked,false);
 await frame.locator('canvas').screenshot({path:'/tmp/studio-native-lugia-captured.png'});
 assert.equal(await page.evaluate(()=>JSON.stringify({...localStorage})),before);assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Native Lugia original draft/WASM capture: level 70, fateful flag, native completion flags, released lock, unchanged draft, zero saves/errors.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
