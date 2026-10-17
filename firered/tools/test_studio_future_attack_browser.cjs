// Independent draft scene: no game save or project content is written.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
const source=process.env.STUDIO_FUTURE_SOURCE||'FUTURE_SIGHT';assert(['FUTURE_SIGHT','DOOM_DESIRE'].includes(source));
(async()=>{
 const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
 page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
 try{
  await page.goto('http://127.0.0.1:8080/studio/');
  await page.evaluate(async source=>{
   const api=async p=>{const r=await fetch('/api/studio/'+p);if(!r.ok)throw Error(await r.text());return r.json();};
   const revision=(await api('content?table=project&id=content')).revision;
   const trainer=(await api('authoring-template?table=trainers&template=TRAINER_YOUNGSTER_BEN&id=TRAINER_STUDIO_FUTURE_PAIR')).value;
   trainer.double_battle=true;trainer.items=[];trainer.party=['FERALIGATR','FERALIGATR'].map(species=>({species,level:50,iv:0,moves:['GROWL']}));
   const move=(await api('authoring-template?table=moves&template='+source+'&id=STUDIO_FUTURE_TEST')).value;move.accuracy=100;move.power=30;move.display_name='FUTURE SIGHT';
   const operations=[{action:'create',table:'moves',id:'STUDIO_FUTURE_TEST',value:move},{action:'create',table:'trainers',id:'TRAINER_STUDIO_FUTURE_PAIR',value:trainer},{action:'create',table:'texts',id:'Studio_Future_Lost',value:'DONE!'},{action:'create',table:'scripts',id:'Studio_Future_Test',value:{runnable:true,gap:null,stmts:{Studio_Future_Test:[['trainerbattle_no_intro',['TRAINER_STUDIO_FUTURE_PAIR','Studio_Future_Lost']],['end',[]]]}}}];
   await(await import('/studio/project-draft.js')).writeProjectDraft({revision,value:{operations}});
  },source);
  await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
  await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('Studio_Future_Test');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();
  await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();await page.getByText('试玩队伍与背包',{exact:true}).click();await page.getByLabel('使用自定义试玩队伍',{exact:true}).check();
  for(const [i,species,move]of [[1,'ABRA','STUDIO_FUTURE_TEST'],[2,'SQUIRTLE','GROWL']]){
   await page.getByRole('button',{name:'添加试玩队员',exact:true}).click();await page.getByLabel(`试玩队员 ${i} 宝可梦`,{exact:true}).selectOption(species);await page.getByLabel(`试玩队员 ${i} 等级`,{exact:true}).fill('20');await page.getByLabel(`试玩队员 ${i} 招式 1`,{exact:true}).selectOption(move);
  }
  const baseline=await page.evaluate(()=>JSON.stringify({...localStorage}));await page.getByRole('button',{name:'预览当前脚本草稿',exact:true}).click();
  const frame=page.frameLocator('iframe[title="游戏场景预览"]');await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<600;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
  const observe=()=>frame.locator('body').evaluate(()=>window.studioSceneObservation());
  let initialHP,initialPP,failed=false,landed=false,visual=false,finished=false;const counters=new Set(),reports=[],pixels=new Set();
  for(let i=0;i<1800;i++){
   const observation=await observe();assert.equal(observation.error,null);const b=observation.state?.battle;assert(b,'battle must remain active');assert.equal(b.kind,'double');
   const target=b.battlers.find(x=>x.position===1);initialHP??=target.hp;initialPP??=b.battlers[0].moves[0][1];failed||=b.message==='But it failed!';
   if(b.future_attacks.length){const shot=b.future_attacks[0];assert.equal(shot.target,1);assert.equal(shot.attacker,0);assert.equal(shot.move,'STUDIO_FUTURE_TEST');counters.add(shot.turns);if(!landed)assert.equal(target.hp,initialHP,'pending attack must not damage before landing');}
   if(target.hp<initialHP){landed=true;assert.equal(b.future_attacks.length,0);}
   if(landed&&b.animation?.positions[0]===0&&b.animation.positions[1]===1&&/took.*attack/i.test(b.message||'')){
    assert.equal(b.turn,3);assert.equal(b.text_pages,1);assert.equal(b.text_page,0);assert(await frame.locator('canvas').evaluate(c=>{const a=c.getContext('2d').getImageData(10,140,218,12).data;let n=0;for(let i=0;i<a.length;i+=4)if(a[i]>230&&a[i+1]>230&&a[i+2]>230)n++;return n>20;}),'wrapped second line must be visible');pixels.add(await frame.locator('canvas').evaluate(c=>{const a=c.getContext('2d').getImageData(0,0,240,112).data;let h=2166136261;for(const v of a)h=Math.imul(h^v,16777619);return h>>>0;}));
    if(!visual&&pixels.size>1){visual=true;await frame.locator('canvas').screenshot({path:`/tmp/studio-future-${source}.png`});}
   }
   if(landed&&b.phase==='choose0'){reports.push(b);finished=true;break;}
   if(b.animation){await frame.locator('#step').evaluate(e=>{for(let j=0;j<2;j++)e.click();});}
   else{await frame.locator('#a').click();await frame.locator('#step').evaluate(e=>{for(let j=0;j<8;j++)e.click();});}
  }
  assert(finished&&landed&&visual,'third-turn landing must finish with visible animation');assert(counters.has(2)&&counters.has(1));assert.equal(reports[0].turn,3);assert(failed,'repeat cast must fail without replacing pending attack');assert.equal(reports[0].battlers[0].moves[0][1],initialPP-3);for(const mon of reports[0].battlers.filter(b=>b.position!==1))assert.equal(mon.hp,mon.max_hp);
  const end=await observe(),image=await frame.locator('canvas').evaluate(c=>c.toDataURL());await frame.locator('#seek').fill('0');await frame.locator('#seek').fill(String(end.frame));assert.deepEqual((await observe()).state,end.state);assert.equal(await frame.locator('canvas').evaluate(c=>c.toDataURL()),image);assert.equal(await page.evaluate(()=>JSON.stringify({...localStorage})),baseline);assert.equal(saves,0);assert.deepEqual(errors,[]);
  console.log('PASS draft delayed attack: counters 2/1, no early damage, landing pixel changes, original storage preserved',source,JSON.stringify(reports));
 }catch(e){console.error((await page.locator('body').innerText()).slice(-5000));throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
