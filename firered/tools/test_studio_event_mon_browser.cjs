const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');
 await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#authoring-kind').selectOption('items');await page.locator('#authoring-template').selectOption('POTION');await page.locator('#authoring-id').fill('STUDIO_EVENT_CHARM');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();await page.getByLabel('显示名称',{exact:true}).fill('EVENT CHARM');await page.getByRole('button',{name:'加入草稿',exact:true}).click();
 await page.evaluate(async()=>{const m=await import('/studio/project-draft.js'),d=await m.readProjectDraft();d.value.operations.push({action:'create',table:'scripts',id:'Studio_Event_Mon',value:{runnable:true,gap:null,stmts:{Studio_Event_Mon:[['setvar',['VAR_RESULT','73']],['seteventmon',['SPECIES_PIDGEY','5','ITEM_STUDIO_EVENT_CHARM']],['dowildbattle',[]],['specialvar',['VAR_RESULT','GetBattleOutcome']],['end',[]]]}}});await m.writeProjectDraft(d);});await page.reload();
 await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('Studio_Event_Mon');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();
 assert.match(await page.locator('.authoring-step').nth(1).innerText(),/设置事件宝可梦遭遇/);
 await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();
 await page.getByLabel('初始剧情状态 JSON',{exact:true}).fill(JSON.stringify({party:[{species:'CHARMANDER',level:35,moves:['GROWL']}],bag:{MASTER_BALL:1}}));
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
 const caught=observed.state.party.find(m=>m.species==='PIDGEY');assert(caught);assert.equal(caught.level,5);assert.equal(caught.modern_fateful_encounter,true);assert.equal(caught.held_item,'STUDIO_EVENT_CHARM');
 await frame.locator('canvas').screenshot({path:'/tmp/studio-event-mon-captured.png'});
 assert.equal(await page.evaluate(()=>JSON.stringify({...localStorage})),before);assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Real editor/WASM event capture: fateful Pidgey, same-draft held item, outcome 7, unchanged draft, zero saves/errors.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
