const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage(),errors=[];let writes=0;page.on('pageerror',e=>errors.push(e.message));page.on('request',r=>{if(r.method()!=='GET'&&r.url().includes('/api/studio/'))writes++;});
try{
 await page.goto('http://127.0.0.1:8080/studio/scene-preview.html?studio_scene_preview=1');await page.locator('#status').filter({hasText:'等待场景参数'}).waitFor({timeout:60000});
 const config={map:'PokemonTower_6F',script:'Studio_Field',x:12,y:15,variables:{VAR_MAP_SCENE_POKEMON_TOWER_6F:0},party:[{species:'SNORLAX',level:100,moves:['TACKLE']}],bag:{SILPH_SCOPE:1},draft:{statements:[['end',[]]]}};
 await page.evaluate(config=>window.postMessage({type:'studio-scene-preview',config},location.origin),config);await page.waitForFunction(()=>window.studioSceneObservation()?.state||window.studioSceneObservation()?.error);
 const observe=()=>page.evaluate(()=>window.studioSceneObservation());const stages=new Set();
 const advance=async()=>{const o=await observe();assert.equal(o.error,null);await page.locator('#seek').fill(String(o.state.frame+30));const b=(await observe()).state.battle;if(b?.ghost){stages.add(b.ghost.reveal_stage);if(b.ghost.reveal_stage===3){const form=b.ghost.ghost_art?'ghost':'marowak';await page.locator('canvas').screenshot({path:`/tmp/studio-native-scope-${form}.png`});}}};
 const walk=async direction=>{for(let i=0;i<24;i++)await page.locator('#'+direction).click();};
 const menu=async()=>{for(let i=0;i<160;i++){await advance();if((await observe()).state.battle?.phase==='menu')return;await page.locator('#a').click();}throw Error('No battle menu: '+JSON.stringify(await observe()));};
 await page.locator('#seek').fill('20');await walk('down');await menu();
 assert.equal((await observe()).state.watch.VAR_MAP_SCENE_POKEMON_TOWER_6F,0);await page.locator('canvas').screenshot({path:'/tmp/studio-native-scope-ready.png'});
 await page.locator('#right').click();await page.locator('#down').click();await page.locator('#a').click();
 for(let i=0;i<160;i++){await advance();if((await observe()).state.finished)break;await page.locator('#a').click();}
 let o=await observe();assert.equal(o.state.finished,true);assert.equal(o.state.watch.VAR_MAP_SCENE_POKEMON_TOWER_6F,0);assert.deepEqual(o.state.player,[192,240]);
 await walk('down');await menu();
 for(let i=0;i<650;i++){await page.locator('#a').click();await advance();o=await observe();if(o.state.finished)break;}
 assert.equal(o.error,null);assert.equal(o.state.finished,true,JSON.stringify(o));assert.equal(o.state.outcome,1);assert.equal(o.state.watch.VAR_MAP_SCENE_POKEMON_TOWER_6F,1);assert.equal(o.state.script_locked,false);assert.deepEqual(o.state.player,[192,256]);
 await walk('up');await walk('down');await advance();o=await observe();assert.equal(o.state.battle,null);assert.equal(o.state.finished,true);await page.locator('canvas').screenshot({path:'/tmp/studio-native-ghost-cleared.png'});
 assert(stages.has(1)&&stages.has(2)&&stages.has(3)&&stages.has(4),JSON.stringify([...stages]));assert.equal(writes,0);assert.deepEqual(errors,[]);console.log('Native Tower coordinate/WASM: Scope pages and mosaic, flee/retreat/retry, actual victory and spirit dialogue, scene flag only after victory, cleared tile does not retrigger; zero saves/errors.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
