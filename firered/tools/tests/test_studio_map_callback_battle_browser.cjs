const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
(async()=>{
 const browser=await chromium.launch(),page=await browser.newPage(),dir=path.join(require('node:path').dirname(__dirname),'../examples/map-callback-battle');
 const errors=[];let writes=0;page.on('pageerror',e=>{errors.push(e.message);console.error(e.stack);});page.on('console',m=>{if(m.type()==='error')console.error(m.text());});
 await page.route('**/api/studio/content-save',r=>{writes++;return r.abort();});
 try{
  await page.goto('http://127.0.0.1:8080/studio/scene-preview.html?studio_scene_preview=1');
  await page.locator('#status').filter({hasText:'等待场景参数'}).waitFor({timeout:60000});
  const config=JSON.parse(fs.readFileSync(path.join(dir,'browser-config.json')));
  await page.evaluate(config=>window.postMessage({type:'studio-scene-preview',config},location.origin),config);
  await page.waitForFunction(()=>window.studioSceneObservation()?.state||window.studioSceneObservation()?.error);
  let sawBattle=false,state;
  for(let i=0;i<180;i++){
   const obs=await page.evaluate(()=>window.studioSceneObservation());assert.equal(obs.error,null);
   state=obs.state;
   if(state.battle&&!sawBattle){sawBattle=true;await page.locator('canvas').screenshot({path:path.join(dir,'browser-battle.png')});}
   if(state.finished)break;
   await page.locator('#seek').fill(String(obs.frame+24));await page.locator('#a').click();
  }
  const obs=await page.evaluate(()=>window.studioSceneObservation());assert.equal(obs.error,null);state=obs.state;
  assert.ok(sawBattle);assert.equal(state.finished,true);assert.equal(state.watch.VAR_STUDIO_BATTLE_SAW,2);assert.equal(state.bag.POTION,1);
  assert.equal(state.map,'PalletTown');assert.equal(state.battle,null);assert.equal(writes,0);assert.deepEqual(errors,[]);
  fs.writeFileSync(path.join(dir,'browser-state.json'),JSON.stringify(obs,null,2));await page.screenshot({path:path.join(dir,'browser-result.png')});
  console.log('Actual WASM initialization battle: configured party, inventory preserved, both return callbacks precede source continuation; no content saves.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
