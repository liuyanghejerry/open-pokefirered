const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');

(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');
 await page.evaluate(async()=>{
  const fresh=await (await fetch('/api/studio/content?table=project&id=content')).json();
  const schema=await(await fetch('/api/studio/authoring-schema')).json();
  const template=schema.trainer_card_tile_templates.BLUE_0;
  const value={version:1,id:'card-preview-proof',name:'Card preview proof',palette:['#000000',...Array(15).fill('#FF00FF')],tiles:[],metatiles:[],prefabs:[],sprites:[{...template.sprite,resource:{kind:'trainer_card_tiles',target:'BLUE_0'}}]};
  await (await import('/studio/project-draft.js')).writeProjectDraft({revision:fresh.revision,value:{operations:[{action:'create',table:'assets',id:value.id,value}]},undo:[],redo:[]});
 });
 await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('FourIsland_House2_EventScript_StickerMan');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();

 await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();
 await page.getByLabel('场景预览地图',{exact:true}).selectOption('FourIsland_House2');await page.getByLabel('场景起点 X',{exact:true}).fill('4');await page.getByLabel('场景起点 Y',{exact:true}).fill('5');await page.getByLabel('演出 NPC 标识（可留空）',{exact:true}).fill('LOCALID_STICKER_MAN');
 for(const source of ['built','draft']) {const met=true;
  await page.getByLabel('初始剧情状态 JSON',{exact:true}).fill(JSON.stringify({flags:{FLAG_MET_STICKER_MAN:met},variables:{VAR_HOF_BRAG_STATE:1,VAR_EGG_BRAG_STATE:2,VAR_LINK_WIN_BRAG_STATE:4}}));
  const before=await page.evaluate(()=>JSON.stringify({...localStorage}));await page.getByRole('button',{name:source==='draft'?'预览当前脚本草稿':'打开 / 刷新实际场景',exact:true}).click();
  const frame=page.frameLocator('iframe[title="游戏场景预览"]');await frame.locator('#seek').waitFor({timeout:30000}).catch(async e=>{throw Error((await page.locator('#status').textContent())+'; '+e.message);});await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<300;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
  let ready=false;for(let i=0;i<600;i++){try{ready=await frame.locator('body').evaluate((body,source)=>window.studioSceneObservation?.().state?.source===source&&!document.querySelector('#seek')?.disabled,source);}catch(e){if(!/context was destroyed|detached|navigation/i.test(e.message))throw e;}if(ready)break;await new Promise(r=>setTimeout(r,100));}assert.ok(ready,'new scene source did not become ready');
  let o;
  for(let tick=60;tick<5800;tick+=30){await frame.locator('#seek').fill(String(tick));o=await frame.locator('body').evaluate(()=>window.studioSceneObservation());assert.equal(o.error,null);assert.equal(o.state.source,source);if(o.state.finished)break;await frame.locator('#a').click();}
  assert.equal(o.state.finished,true,JSON.stringify(o.state));assert.equal(o.state.script_locked,false);assert.equal(o.state.watch.FLAG_MET_STICKER_MAN,true);assert.deepEqual(['VAR_HOF_BRAG_STATE','VAR_EGG_BRAG_STATE','VAR_LINK_WIN_BRAG_STATE'].map(id=>o.state.watch[id]),[1,2,4]);

  const observe=()=>frame.locator('body').evaluate(()=>window.studioSceneObservation());
  async function advance(n=30){const state=await observe();await frame.locator('#seek').fill(String(state.frame+n));}
  async function key(id){await frame.locator('#'+id).click();await advance();}
  await key('start');
  for(let i=0;i<3;i++)await key('down');
  assert.equal((await observe()).state.menu.cursor,3);
  await key('a');await advance(120);
  assert.equal((await observe()).state.menu.trainer_card.side,'front');
  for(const side of ['front','back']) {
   if(side==='back')await key('a');
   assert.equal((await observe()).state.menu.trainer_card.side,side);
   const count=await frame.locator('canvas').evaluate(c=>{const p=c.getContext('2d').getImageData(0,0,240,160).data;let n=0;for(let i=0;i<p.length;i+=4)if(p[i]===255&&p[i+1]===0&&p[i+2]===255)n++;return n;});
   if(source==='draft')assert.ok(count>100,`draft ${side} bound card palette missing: ${count}`);else assert.equal(count,0);
   await frame.locator('canvas').screenshot({path:`firered/examples/card-background-assets/${source}-${side}.png`});
  }
  assert.equal(await page.evaluate(()=>JSON.stringify({...localStorage})),before);
 }
 assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Built/draft card front and back use bound palette; no source saves or local storage changes.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
