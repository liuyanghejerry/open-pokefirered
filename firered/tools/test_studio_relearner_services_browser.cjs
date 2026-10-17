const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');
 await page.evaluate(async()=>{const m=await import('/studio/project-draft.js');await m.writeProjectDraft({revision:(await (await fetch('/api/studio/content?table=project&id=content')).json()).revision,value:{operations:[{action:'create',table:'scripts',id:'Studio_Relearner_Service',value:{runnable:true,gap:null,stmts:{Studio_Relearner_Service:[['special',['ChooseMonForMoveRelearner']],['waitstate',[]],['copyvar',['VAR_STUDIO_PICK','VAR_0x8004']],['goto_if_ge',['VAR_0x8004','PARTY_SIZE','Cancelled']],['special',['TeachMoveRelearnerMove']],['waitstate',[]],['copyvar',['VAR_STUDIO_TAUGHT','VAR_0x8004']],['end',[]]],Cancelled:[['end',[]]]}}}]}});});await page.reload();
 await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('Studio_Relearner_Service');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();

 await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();
 await page.getByLabel('场景预览地图',{exact:true}).selectOption('TwoIsland_House');await page.getByLabel('场景起点 X',{exact:true}).fill('7');await page.getByLabel('场景起点 Y',{exact:true}).fill('6');await page.getByLabel('演出 NPC 标识（可留空）',{exact:true}).fill('');
 for(const cancel of [true,false]){
  await page.getByLabel('初始剧情状态 JSON',{exact:true}).fill(JSON.stringify({party:[{species:'CHARMANDER',level:20,moves:['GROWL']}],bag:{BIG_MUSHROOM:2}}));
  const before=await page.evaluate(()=>JSON.stringify({...localStorage}));await page.getByRole('button',{name:'预览当前脚本草稿',exact:true}).click();
  const frame=page.frameLocator('iframe[title="游戏场景预览"]');await frame.locator('#seek').waitFor({timeout:120000});await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<300;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
  await frame.locator('#seek').fill('120');await frame.locator(cancel?'#b':'#a').click();
  let o;for(let tick=180;tick<5000;tick+=30){await frame.locator('#seek').fill(String(tick));o=await frame.locator('body').evaluate(()=>window.studioSceneObservation());assert.equal(o.error,null);if(o.state.finished)break;await frame.locator('#a').click();}
  assert.equal(o.state.finished,true);assert.equal(o.state.watch.VAR_STUDIO_PICK,cancel?6:0);assert.equal(o.state.watch.VAR_STUDIO_TAUGHT,cancel?0:1);assert.equal(o.state.bag.BIG_MUSHROOM,2);assert.deepEqual(o.state.party[0].moves.map(m=>m[0]),cancel?['GROWL']:['GROWL','SCRATCH']);
  await frame.locator('canvas').screenshot({path:`/tmp/studio-relearner-${cancel?'cancel':'teach'}.png`});assert.equal(await page.evaluate(()=>JSON.stringify({...localStorage})),before);await page.getByRole('button',{name:'关闭实际场景',exact:true}).click();
 }
 assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Relearner services draft/WASM: party cancel returns 6, teaching returns 1 and adds Scratch, mushrooms unchanged, zero saves/errors/storage changes.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
