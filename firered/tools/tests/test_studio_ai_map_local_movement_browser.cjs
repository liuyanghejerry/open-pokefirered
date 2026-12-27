const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const dir=path.join(require('node:path').dirname(__dirname),'../examples/ai-map-local-movement'),job=JSON.parse(fs.readFileSync(path.join(dir,'job.json'))),context=JSON.parse(fs.readFileSync(path.join(dir,'context.json')));
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');
 await page.evaluate(async c=>{await(await import('/studio/project-draft.js')).writeProjectDraft({value:c.value,revision:c.revision,undo:[],redo:[]});},context);
 await page.locator('[data-id="project"]').click();await page.locator('#assistant-open').click();await page.locator('#ai-history').click();await page.locator(`.ai-job[data-job-id="${job.id}"]`).getByRole('button',{name:'查看任务结果',exact:true}).click();await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用到本机草稿'));await page.locator('#ai-close').click();
 await page.reload();await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 const draft=await page.evaluate(async()=>(await(await import('/studio/project-draft.js')).readProjectDraft()).value);
 assert.deepEqual(draft.operations.slice(0,context.value.operations.length),context.value.operations);
 await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('Studio_AI_SpringQuest');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();
 await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();await page.getByLabel('场景预览地图',{exact:true}).selectOption('Studio_AI_SpringGarden');await page.getByLabel('场景起点 X',{exact:true}).fill('3');await page.getByLabel('场景起点 Y',{exact:true}).fill('5');await page.getByLabel('演出 NPC 标识（可留空）',{exact:true}).fill('STUDIO_SPRING_KEEPER');
 for(const received of [false,true]){
  await page.getByLabel('初始剧情状态 JSON',{exact:true}).fill(JSON.stringify({flags:{FLAG_STUDIO_SPRING_DONE:true,FLAG_STUDIO_SPRING_EGG_RECEIVED:received},party:[{species:'CHARMANDER',level:20,moves:['EMBER']}],bag:{STUDIO_SPRING_TONIC:2}}));
  await page.getByRole('button',{name:'预览当前脚本草稿',exact:true}).click();const frame=page.frameLocator('iframe[title="游戏场景预览"]');await frame.locator('#seek').waitFor({timeout:120000});await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<600;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
  if(!received){for(const tick of [4,14]){await frame.locator('#seek').fill(String(tick));await frame.locator('canvas').screenshot({path:path.join(dir,'greeting-'+tick+'.png')});}}
  let o;for(let i=0;i<90;i++){await frame.locator('#a').click();await frame.locator('#seek').fill(String(Number(await frame.locator('#seek').inputValue())+30));o=await frame.locator('body').evaluate(()=>window.studioSceneObservation());assert.equal(o.error,null);if(o.state.finished)break;}
  assert.equal(o.state.finished,true);assert.equal(o.state.script_locked,false);assert.equal(o.state.watch.FLAG_STUDIO_SPRING_EGG_RECEIVED,true);assert.equal(o.state.bag.STUDIO_SPRING_TONIC,2);assert.equal(o.state.party.length,received?1:2);
  if(!received){assert.equal(o.state.party[1].species,'STUDIO_SPRING_FINCH');assert.equal(o.state.party[1].is_egg,true);}
  fs.writeFileSync(path.join(dir,received?'already-received.json':'received.json'),JSON.stringify(o,null,2));await page.getByRole('button',{name:'关闭实际场景',exact:true}).click();
 }
 assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Real AI map-local greeting applied through history, prior chapter operations retained, greeting screenshots captured, egg/repeat/tonic behavior preserved; no source saves.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
