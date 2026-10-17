// Independent draft scene: no game save or project content is written.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
const source='DOUBLE_KICK';
(async()=>{
 const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
 page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
 try{
  await page.goto('http://127.0.0.1:8080/studio/');
  await page.evaluate(async source=>{
   const api=async p=>{const r=await fetch('/api/studio/'+p);if(!r.ok)throw Error(await r.text());return r.json();};
   const revision=(await api('content?table=project&id=content')).revision;
   const trainer=(await api('authoring-template?table=trainers&template=TRAINER_YOUNGSTER_BEN&id=TRAINER_STUDIO_HP_PAIR')).value;
   trainer.double_battle=false;trainer.items=[];trainer.party=['SHARPEDO'].map(species=>({species,level:50,iv:0,moves:['GROWL']}));
   const move=(await api('authoring-template?table=moves&template='+source+'&id=STUDIO_HP_TEST')).value;move.accuracy=100;move.power=30;move.display_name='TWIN KICK';
   const operations=[{action:'create',table:'moves',id:'STUDIO_HP_TEST',value:move},{action:'create',table:'trainers',id:'TRAINER_STUDIO_HP_PAIR',value:trainer},{action:'create',table:'texts',id:'Studio_Hp_Lost',value:'DONE!'},{action:'create',table:'scripts',id:'Studio_Hp_Test',value:{runnable:true,gap:null,stmts:{Studio_Hp_Test:[['trainerbattle_no_intro',['TRAINER_STUDIO_HP_PAIR','Studio_Hp_Lost']],['end',[]]]}}}];
   await(await import('/studio/project-draft.js')).writeProjectDraft({revision,value:{operations}});
  },source);
  await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
  await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('Studio_Hp_Test');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();
  await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();await page.getByText('试玩队伍与背包',{exact:true}).click();await page.getByLabel('使用自定义试玩队伍',{exact:true}).check();
  for(const [i,species,move]of [[1,'HITMONTOP','STUDIO_HP_TEST']]){
   await page.getByRole('button',{name:'添加试玩队员',exact:true}).click();await page.getByLabel(`试玩队员 ${i} 宝可梦`,{exact:true}).selectOption(species);await page.getByLabel(`试玩队员 ${i} 等级`,{exact:true}).fill('20');await page.getByLabel(`试玩队员 ${i} 招式 1`,{exact:true}).selectOption(move);
  }
  await page.getByLabel('试玩队员 1 携带道具',{exact:true}).selectOption('SHELL_BELL');
  const baseline=await page.evaluate(()=>JSON.stringify({...localStorage}));await page.getByRole('button',{name:'预览当前脚本草稿',exact:true}).click();
  const frame=page.frameLocator('iframe[title="游戏场景预览"]');await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<600;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
  const observe=()=>frame.locator('body').evaluate(()=>window.studioSceneObservation());
  let initialHP,initialPP,finished=false;const strikes=new Map(),hurts=new Map(),heals=new Map();
  for(let i=0;i<1800;i++){
   const o=await observe();assert.equal(o.error,null);const b=o.state?.battle;if(!b){await frame.locator('#a').click();await frame.locator('#step').evaluate(e=>{for(let j=0;j<8;j++)e.click();});continue;}
   assert.equal(b.enemy_ability,'ROUGH_SKIN');initialHP??=b.player_hp;initialPP??=b.moves[0][1];const v=b.hp_display,loss=Math.max(1,Math.floor(initialHP/16));
   if(v?.attack?.move==='STUDIO_HP_TEST'){
    if(!strikes.has(v.step))strikes.set(v.step,{damage:v.attack.damage,before:v.shown[0]});
    const n=[...strikes.keys()].indexOf(v.step);assert(n<2);assert.equal(v.shown[0],n===0?initialHP:[...heals.values()][n-1],'attacker HP must hold through attack animation');
   }
   const message=(v?.message||[]).join(' ');
   if(/rough skin/i.test(message)&&!v.scroll&&!hurts.has(v.step)){
    const n=hurts.size,expected=(n===0?initialHP:[...heals.values()][n-1])-loss;assert.equal(v.shown[0],expected);hurts.set(v.step,expected);await frame.locator('canvas').screenshot({path:`/tmp/studio-contact-hurt-${n+1}.png`});
   }
   if(/restored HP with SHELL BELL/i.test(message)&&!v.scroll&&!heals.has(v.step)){
    const n=heals.size,expected=Math.min(initialHP,[...hurts.values()][n]+Math.max(1,Math.floor([...strikes.values()][n].damage/8)));assert.equal(v.shown[0],expected);heals.set(v.step,expected);await frame.locator('canvas').screenshot({path:`/tmp/studio-contact-heal-${n+1}.png`});
   }
   if(strikes.size===2&&hurts.size===2&&heals.size===2&&b.phase==='menu'){finished=true;break;}
   if(b.phase==='resolving'){await frame.locator('#step').evaluate(e=>{for(let j=0;j<2;j++)e.click();});}else{await frame.locator('#a').click();await frame.locator('#step').evaluate(e=>{for(let j=0;j<8;j++)e.click();});}
  }
  assert(finished);const end=await observe();assert.equal(end.state.battle.moves[0][1],initialPP-1);assert.equal(end.state.battle.player_hp,[...heals.values()].at(-1));assert.equal(end.state.battle.hp_display.shown[0],end.state.battle.player_hp);
  const image=await frame.locator('canvas').evaluate(c=>c.toDataURL());await frame.locator('#seek').fill('0');await frame.locator('#seek').fill(String(end.frame));assert.deepEqual((await observe()).state,end.state);assert.equal(await frame.locator('canvas').evaluate(c=>c.toDataURL()),image);assert.equal(await page.evaluate(()=>JSON.stringify({...localStorage})),baseline);assert.equal(saves,0);assert.deepEqual(errors,[]);
  console.log(JSON.stringify({checks:['custom draft contact move','attacker HP held through each animation','two rough skin HP changes','two shell bell recoveries','one PP','state and pixel replay','no content or storage write'],initialHP,strikes:[...strikes.values()],hurts:[...hurts.values()],heals:[...heals.values()],end_frame:end.frame,saves,errors}));
 }catch(e){console.error((await page.locator('body').innerText()).slice(-5000));throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
