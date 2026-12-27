const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');
 await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('TwoIsland_House_EventScript_MoveManiac');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();

 await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();
 await page.getByLabel('场景预览地图',{exact:true}).selectOption('TwoIsland_House');await page.getByLabel('场景起点 X',{exact:true}).fill('7');await page.getByLabel('场景起点 Y',{exact:true}).fill('6');await page.getByLabel('演出 NPC 标识（可留空）',{exact:true}).fill('');
 for(const [big,tiny,cancel,payBig] of [[1,0,false,true],[0,2,false,false],[1,2,false,true],[1,2,false,false],[1,2,true,false],[0,0,false,false]]){
  await page.getByLabel('初始剧情状态 JSON',{exact:true}).fill(JSON.stringify({party:[{species:'CHARMANDER',level:20,moves:['GROWL']}],bag:Object.fromEntries(Object.entries({BIG_MUSHROOM:big,TINY_MUSHROOM:tiny}).filter(([,n])=>n>0))}));
  const before=await page.evaluate(()=>JSON.stringify({...localStorage}));await page.getByRole('button',{name:'预览当前脚本草稿',exact:true}).click();
  const frame=page.frameLocator('iframe[title="游戏场景预览"]');await frame.locator('#seek').waitFor({timeout:120000});await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<300;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
  let o,picked=false,chosen=false,learned=false;
  for(let tick=60;tick<5800;tick+=30){
   await frame.locator('#seek').fill(String(tick));o=await frame.locator('body').evaluate(()=>window.studioSceneObservation());assert.equal(o.error,null);assert.equal(o.state.source,'draft');
   if(o.state.party[0].moves.length>1&&!learned){learned=true;assert.equal(o.state.bag.BIG_MUSHROOM||0,big);assert.equal(o.state.bag.TINY_MUSHROOM||0,tiny);}
   if(o.state.finished)break;
   if(o.state.menu?.state==='Party'&&!picked){picked=true;await frame.locator('#seek').fill(String(tick+25));await frame.locator(cancel?'#b':'#a').click();continue;}
   if(o.state.choices&&!chosen){assert(learned);assert.equal(o.state.choices.labels.length,2);await frame.locator('canvas').screenshot({path:'/tmp/studio-draft-relearner-payment-choice.png'});if(payBig)await frame.locator('#down').click();chosen=true;}
   await frame.locator('#a').click();
  }
  const success=!cancel&&(big>0||tiny>=2);assert.equal(o.state.finished,true,JSON.stringify(o.state));assert.equal(o.state.script_locked,false);assert.equal(learned,success);assert.equal(o.state.bag.BIG_MUSHROOM||0,big-Number(success&&payBig));assert.equal(o.state.bag.TINY_MUSHROOM||0,tiny-(success&&!payBig?2:0));
  await frame.locator('canvas').screenshot({path:'/tmp/studio-draft-relearner-finished.png'});assert.equal(await page.evaluate(()=>JSON.stringify({...localStorage})),before);await page.getByRole('button',{name:'关闭实际场景',exact:true}).click();
 }
 assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Native relearner draft/WASM: big/tiny/either payment, party cancel/no materials, teaching before payment, unlocked control, zero saves/errors/storage changes.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
