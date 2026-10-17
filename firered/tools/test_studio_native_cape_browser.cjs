const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');
 await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('TwoIsland_CapeBrink_House_EventScript_StarterTutor');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();

 await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();
 await page.getByLabel('场景预览地图',{exact:true}).selectOption('TwoIsland_CapeBrink_House');await page.getByLabel('场景起点 X',{exact:true}).fill('4');await page.getByLabel('场景起点 Y',{exact:true}).fill('5');await page.getByLabel('演出 NPC 标识（可留空）',{exact:true}).fill('LOCALID_CAPE_BRINK_TUTOR');
 await page.getByLabel('初始剧情状态 JSON',{exact:true}).fill(JSON.stringify({flags:{FLAG_TUTOR_BLAST_BURN:false},party:[{species:'CHARIZARD',level:50,friendship:255,moves:['FLAMETHROWER']}],bag:{MASTER_BALL:1}}));
 const before=await page.evaluate(()=>JSON.stringify({...localStorage}));await page.getByRole('button',{name:'打开 / 刷新实际场景',exact:true}).click();
 const frame=page.frameLocator('iframe[title="游戏场景预览"]');await frame.locator('#seek').waitFor({timeout:120000});await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<300;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
 let observed;
 for(let tick=60;tick<5900;tick+=30){await frame.locator('#seek').fill(String(tick));observed=await frame.locator('body').evaluate(()=>window.studioSceneObservation());assert.equal(observed.error,null);if(observed.state.finished)break;await frame.locator('#a').click();}
 assert.equal(observed.state.finished,true);assert.equal(observed.state.script_locked,false);assert.equal(observed.state.watch.FLAG_TUTOR_BLAST_BURN,true);
 assert(await frame.locator('canvas').evaluate(c=>{const p=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let n=0;for(let i=0;i<p.length;i+=4)if(p[i]+p[i+1]+p[i+2]>30)n++;return n>c.width*c.height/4;}),'field must be visible after teaching');
 await frame.locator('canvas').screenshot({path:'/tmp/studio-native-cape-finished.png'});
 assert.equal(await page.evaluate(()=>JSON.stringify({...localStorage})),before);assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Native Cape Brink built/WASM lesson: bonded Charizard, native lesson flag, released lock, unchanged storage, zero saves/errors.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
