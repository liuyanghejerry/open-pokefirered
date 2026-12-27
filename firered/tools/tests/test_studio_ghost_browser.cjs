const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage(),errors=[];let writes=0;
page.on('pageerror',e=>errors.push(e.message));page.on('request',r=>{if(r.method()!=='GET'&&r.url().includes('/api/studio/'))writes++;});
try{for(const scope of [false,true]){
 await page.goto('http://127.0.0.1:8080/studio/scene-preview.html?studio_scene_preview=1');await page.locator('#status').filter({hasText:'等待场景参数'}).waitFor({timeout:60000});
 const config={map:'PalletTown',script:'Studio_Ghost',x:8,y:8,party:[{species:'SNORLAX',level:100,moves:['TACKLE']}],bag:{MASTER_BALL:1,...(scope?{SILPH_SCOPE:1}:{})},draft:{entry:'Studio_Ghost',branches:{Studio_Ghost:[['lockall',[]],['setwildbattle',['SPECIES_MAROWAK','30']],['special',['StartMarowakBattle']],['copyvar',['VAR_STUDIO_GHOST_RESULT','VAR_RESULT']],['releaseall',[]],['end',[]]]}}};
 await page.evaluate(config=>window.postMessage({type:'studio-scene-preview',config},location.origin),config);await page.waitForFunction(()=>window.studioSceneObservation()?.state||window.studioSceneObservation()?.error);
 const observe=()=>page.evaluate(()=>window.studioSceneObservation());
 const advance=async()=>{const o=await observe();assert.equal(o.error,null);await page.locator('#seek').fill(String(o.state.frame+30));};
 const menu=async()=>{for(let i=0;i<150;i++){await advance();if((await observe()).state.battle?.phase==='menu')return;await page.locator('#a').click();}throw Error('Battle did not return to menu: '+JSON.stringify(await observe()));};
 await menu();const before=(await observe()).state.battle;
 await page.locator('canvas').screenshot({path:`/tmp/studio-ghost-${scope?'revealed':'concealed'}.png`});
 if(!scope){await page.locator('#a').click();await page.locator('#a').click();await menu();const after=(await observe()).state.battle;assert.deepEqual(after.moves,before.moves);assert.equal(after.player_hp,before.player_hp);assert.equal(after.enemy_hp,before.enemy_hp);}
 await page.locator('#right').click();await page.locator('#a').click();assert.equal((await observe()).state.battle.phase,'bag');
 await page.locator('#right').click();await page.locator('#a').click();await page.locator('#a').click();await menu();
 assert.equal((await observe()).state.battle.enemy,'MAROWAK');
 // RUN is bottom-right. Bag returns with the menu cursor on BAG.
 await page.locator('#down').click();await page.locator('#a').click();
 for(let i=0;i<150;i++){await advance();if((await observe()).state.finished)break;await page.locator('#a').click();}
 const result=await observe();assert.equal(result.error,null);assert.equal(result.state.finished,true,JSON.stringify(result));assert.equal(result.state.watch.VAR_STUDIO_GHOST_RESULT,1);assert.equal(result.state.bag.MASTER_BALL,undefined);assert.equal(result.state.party.length,1);assert.equal(result.state.script_locked,false);
 }assert.equal(writes,0);assert.deepEqual(errors,[]);console.log('WASM ghost drafts: concealed attack preserves HP/PP; both Scope states dodge/consume Master Ball, escape returns Boolean 1 and releases script; no saves/errors.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
