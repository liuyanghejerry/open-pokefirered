// Run after exporting studio_double_browser_save_fixture with STUDIO_DOUBLE_TEST_SAVE.
// A fresh Playwright context owns all save data; no content/save API writes.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
const fs=require('node:fs');
(async()=>{
 const transform=process.env.STUDIO_DOUBLE_CASE==='transform';
 const palette=process.env.STUDIO_DOUBLE_CASE==='palette';
 let save=fs.readFileSync(process.env.STUDIO_DOUBLE_TEST_SAVE||'/tmp/studio-double-browser-save.json','utf8');
 if(transform){const data=JSON.parse(save);data.party[0].moves=[['TRANSFORM',10]];data.party[0].known_moves=['TRANSFORM'];save=JSON.stringify(data);}
 if(palette){const data=JSON.parse(save);data.party[0].moves=[['STRING_SHOT',40]];data.party[0].known_moves=['STRING_SHOT'];save=JSON.stringify(data);}
 const shot=name=>`/tmp/studio-double-${transform?'transform':palette?'palette':'browser'}-${name}.png`;
 const browser=await chromium.launch();
 const page=await browser.newPage({viewport:{width:1500,height:1000}});
 const errors=[];page.on('pageerror',e=>errors.push(e.message));
 let sequence=0;
 const read=()=>page.evaluate(id=>new Promise((resolve,reject)=>{
  const frame=document.querySelector('#game'), session=new URL(frame.src).searchParams.get('studioDebug');
  const timeout=setTimeout(()=>{removeEventListener('message',listener);reject(Error('Battle diagnostics timed out'));},5000);
  const listener=e=>{if(e.source!==frame.contentWindow||e.origin!==location.origin||e.data?.id!==id)return;
   clearTimeout(timeout);removeEventListener('message',listener);
   if(e.data.error)reject(Error(e.data.error));else resolve(e.data.data);
  };
  addEventListener('message',listener);
  frame.contentWindow.postMessage({type:'firered-script-debug',session,id,request:{cmd:'get_battle_state'}},location.origin);
 }),`battle-${++sequence}`);
 const key=async(k='z')=>{await page.keyboard.down(k);await page.waitForTimeout(65);await page.keyboard.up(k);await page.waitForTimeout(100);};
 const battle=async()=>{const s=await read();assert(s.double_battle,'double battle remains active');return s.double_battle;};
 try{
  await page.addInitScript(save=>localStorage.setItem('firered.save',save),save);
  await page.goto(process.env.STUDIO_URL||'http://127.0.0.1:8080/studio/');
  await page.locator('#play').click();await page.locator('#play-mode').selectOption('firered');
  const frame=page.frameLocator('#game');await frame.locator('canvas').waitFor({timeout:60000});
  await page.waitForTimeout(1500);await frame.locator('canvas').click();
  let loaded=false;
  for(let i=0;i<60;i++){
   try{if((await read()).map==='Route12'){loaded=true;break;}}catch(e){if(!/booting/.test(e.message))throw e;}
   await key();await page.waitForTimeout(250);
  }
  assert(loaded,'Continue loads the isolated Route12 save');
  let intro;
  for(let i=0;i<60;i++){intro=(await read()).double_battle;if(intro?.phase==='choose0')break;await key();await page.waitForTimeout(100);}
  assert.equal(intro.phase,'choose0');assert.equal(intro.trainer,'YOUNG_COUPLE_GIA_JES');
  assert.deepEqual(intro.battlers.map(b=>b.species),['CHARMANDER','NIDORAN_M','SQUIRTLE','NIDORAN_F']);
  await page.screenshot({path:shot('choose')});
  // First slot SCRATCH or TRANSFORM, then TACKLE; select their normal enemy targets.
  for(let i=0;i<20;i++){if((await battle()).phase==='resolve')break;await key();}
  let state=await battle();assert.equal(state.phase,'resolve');
  const initialTurn=state.turn;
  const resolved=state.battlers.map(b=>({hp:b.hp,moves:b.moves}));
  if(transform){
   assert.equal(state.battlers[0].species,'NIDORAN_M');
   assert.deepEqual(resolved[0].moves.map(m=>m[0]),intro.battlers[1].moves.map(m=>m[0]));
   assert(resolved[0].moves.every(m=>m[1]<=5),'copied PP is capped');
  }else assert.equal(resolved[0].moves[0][1],intro.battlers[0].moves[0][1]-1);
  assert.equal(resolved[2].moves[0][1],intro.battlers[2].moves[0][1]-1);
  const positions=new Set();let particleScreenshot=false;let transformFrame=false;let paletteFrame=false;
  for(let i=0;i<1000;i++){
   state=await battle();if(state.phase==='choose0')break;
   assert.equal(state.phase,'resolve');assert.equal(state.turn,initialTurn);
   assert.deepEqual(state.battlers.map(b=>({hp:b.hp,moves:b.moves})),resolved,'presentation cannot repeat HP/PP effects');
   if(state.animation){
    positions.add(state.animation.positions.join(','));
    if(palette&&state.animation.positions[0]===0&&state.animation.frame>=70&&!paletteFrame){await page.screenshot({path:shot('faded')});paletteFrame=true;}
    if(transform&&state.animation.positions[0]===0){
     assert.equal(state.battlers[0].displayed_species,'CHARMANDER','old appearance held during transform');
     if(!transformFrame){await page.screenshot({path:shot('casting')});transformFrame=true;}
    }
    if(state.animation.particles>0&&!particleScreenshot){await page.screenshot({path:shot('animation')});particleScreenshot=true;}
    await page.waitForTimeout(20);
   }else if(state.queued_animations>0){
    // A queued animation on a later page must be reached by normal input.
    await key();
   }else await key();
  }
  assert.equal(state.phase,'choose0','all animation pages return control for the next turn');
  assert(positions.has('0,1'),'left player animates against selected enemy');
  assert(positions.has('2,1'),'right player animates against selected enemy');
  if(palette)assert(paletteFrame,'observe the field-fade portion of String Shot');
  if(transform){assert(transformFrame);assert.equal(state.battlers[0].displayed_species,'NIDORAN_M');}
  else assert(particleScreenshot,'real browser rendered a particle-bearing animation frame');
  assert.deepEqual(state.battlers.map(b=>({hp:b.hp,moves:b.moves})),resolved);
  await page.screenshot({path:shot('next-turn')});
  assert.equal(await page.evaluate(()=>localStorage.getItem('firered.save')),save,'fixture save was not overwritten');
  assert.deepEqual(errors,[]);
  console.log(JSON.stringify({result:'passed',case:transform?'transform':palette?'palette':'damage',positions:[...positions],turn:state.turn,particleScreenshot}));
 }catch(e){await page.screenshot({path:shot('failure')});console.error(errors);throw e;}
 finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
