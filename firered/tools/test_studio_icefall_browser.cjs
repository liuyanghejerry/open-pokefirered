const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage(),errors=[];page.on('pageerror',e=>errors.push(e.message));
try{
 await page.goto('http://127.0.0.1:8080/studio/scene-preview.html?studio_scene_preview=1');await page.locator('#status').filter({hasText:'等待场景参数'}).waitFor({timeout:60000});
 const config={map:'FourIsland_IcefallCave_1F',script:'Studio_Ice',x:8,y:4,variables:{VAR_TEMP_1:0},flags:{FLAG_TEMP_1:false},draft:{statements:[['end',[]]]}};
 await page.evaluate(config=>window.postMessage({type:'studio-scene-preview',config},location.origin),config);await page.waitForFunction(()=>window.studioSceneObservation()?.state||window.studioSceneObservation()?.error);
 await page.locator('#seek').fill('20');for(let i=0;i<24;i++)await page.locator('#up').click();
 await page.locator('#seek').fill('60');let o=await page.evaluate(()=>window.studioSceneObservation());assert.equal(o.error,null);assert.equal(o.state.map,'FourIsland_IcefallCave_1F');assert.equal(o.state.watch.FLAG_TEMP_1,true,JSON.stringify(o));assert.equal(o.state.watch.VAR_TEMP_1,0);await page.locator('canvas').screenshot({path:'/tmp/studio-ice-cracked.png'});
 await page.locator('#seek').fill('80');for(let i=0;i<24;i++)await page.locator('#down').click();
 await page.locator('#seek').fill('140');for(let i=0;i<24;i++)await page.locator('#up').click();
 await page.locator('#seek').fill('210');await page.locator('canvas').screenshot({path:'/tmp/studio-ice-falling.png'});
 await page.locator('#seek').fill('400');o=await page.evaluate(()=>window.studioSceneObservation());assert.equal(o.error,null);assert.equal(o.state.map,'FourIsland_IcefallCave_B1F');assert.deepEqual(o.state.player,[128,48]);assert.equal(o.state.script_locked,false);assert.equal(o.state.finished,true);assert.deepEqual(errors,[]);await page.locator('canvas').screenshot({path:'/tmp/studio-ice-landed.png'});fs.writeFileSync('/tmp/studio-ice-browser-state.json',JSON.stringify(o,null,2));console.log('Native Icefall WASM inputs: first crack, second fall, same-coordinate landing, controls released; no content writes.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
