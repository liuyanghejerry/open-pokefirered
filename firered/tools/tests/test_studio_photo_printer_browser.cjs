const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');

(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');
 await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('CeladonCity_GameCorner_EventScript_PhotoPrinter');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();

 await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();
 await page.getByLabel('场景预览地图',{exact:true}).selectOption('CeladonCity_GameCorner');await page.getByLabel('场景起点 X',{exact:true}).fill('16');await page.getByLabel('场景起点 Y',{exact:true}).fill('13');await page.getByLabel('演出 NPC 标识（可留空）',{exact:true}).fill('');
 for(const source of ['built','draft']) {const met=true;
  await page.getByLabel('初始剧情状态 JSON',{exact:true}).fill(JSON.stringify({party:[{species:"PIKACHU",level:20,moves:["THUNDER_SHOCK"]},{species:"BULBASAUR",level:10,moves:["TACKLE"]}],variables:{VAR_HOF_BRAG_STATE:1,VAR_EGG_BRAG_STATE:2,VAR_LINK_WIN_BRAG_STATE:4,VAR_TRAINER_CARD_MON_ICON_1:0,VAR_TRAINER_CARD_MON_ICON_TINT_IDX:0}}));
  const before=await page.evaluate(()=>JSON.stringify({...localStorage}));await page.getByRole('button',{name:source==='draft'?'预览当前脚本草稿':'打开 / 刷新实际场景',exact:true}).click();
  const frame=page.frameLocator('iframe[title="游戏场景预览"]');await frame.locator('#seek').waitFor({timeout:30000}).catch(async e=>{throw Error((await page.locator('#status').textContent())+'; '+e.message);});await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<300;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
  let o,picked=false;const initialMoney=(await frame.locator("body").evaluate(()=>window.studioSceneObservation())).state.money;
  for(let tick=60;tick<5800;tick+=30){await frame.locator('#seek').fill(String(tick));o=await frame.locator('body').evaluate(()=>window.studioSceneObservation());assert.equal(o.error,null);assert.equal(o.state.source,source);if(o.state.finished)break;
   if(o.state.choices&&!picked){
    await frame.locator('#down').click();await frame.locator('#down').click();
    assert.equal((await frame.locator('body').evaluate(()=>window.studioSceneObservation())).state.choices.cursor,2);
    await frame.locator('#b').click();assert.ok((await frame.locator('body').evaluate(()=>window.studioSceneObservation())).state.choices);
    picked=true;
   }
   await frame.locator('#a').click();}
  assert.equal(o.state.finished,true,JSON.stringify(o.state));assert.equal(o.state.script_locked,false);assert.ok(picked);assert.equal(o.state.money,initialMoney-50);assert.equal(o.state.watch.VAR_TRAINER_CARD_MON_ICON_1,25);assert.equal(o.state.watch.VAR_TRAINER_CARD_MON_ICON_TINT_IDX,2);assert.deepEqual(['VAR_HOF_BRAG_STATE','VAR_EGG_BRAG_STATE','VAR_LINK_WIN_BRAG_STATE'].map(id=>o.state.watch[id]),[1,2,4]);

  const observe=()=>frame.locator('body').evaluate(()=>window.studioSceneObservation());
  async function advance(n=30){const state=await observe();await frame.locator('#seek').fill(String(state.frame+n));}
  async function key(id){await frame.locator('#'+id).click();await advance();}
  await key('start');
  for(let i=0;i<3;i++)await key('down');
  assert.equal((await observe()).state.menu.cursor,3);
  await key('a');await advance(120);
  assert.equal((await observe()).state.menu.trainer_card.side,'front');
  await key('a');
  let card=(await observe()).state.menu.trainer_card;
  assert.deepEqual(card,{side:'back',stickers:[1,2,4]});
  const pixels=await frame.locator('canvas').evaluate(c=>Array.from(c.getContext('2d').getImageData(0,0,240,160).data));
  const fs=require('node:fs'),path=require('node:path'),dir=path.join(require('node:path').dirname(__dirname),'../assets/trainer_card');
  const motifs=fs.readFileSync(path.join(dir,'stickers.bin'));
  for(let kind=0;kind<3;kind++){
    const palette=fs.readFileSync(path.join(dir,'stickers'+[1,2,4][kind]+'_pal.bin'));
    for(let y=0;y<16;y++)for(let x=0;x<16;x++){
      const tile=kind*4+Math.floor(y/8)*2+Math.floor(x/8),b=motifs[tile*32+(y%8)*4+Math.floor((x%8)/2)],color=x%2?b&15:b>>4;
      if(!color)continue;const offset=((16+y)*240+16+kind*24+x)*4;
      assert.deepEqual(pixels.slice(offset,offset+3),Array.from(palette.slice(color*3,color*3+3)));
    }
  }
  await frame.locator('canvas').screenshot({path:`/tmp/studio-printer-browser-${source}.png`});
  await key('b');assert.equal((await observe()).state.menu.trainer_card.side,'front');
  await key('a');await key('a');assert.equal((await observe()).state.menu.state,'Root');
  await key('b');assert.equal((await observe()).state.menu,null);
  await frame.locator('canvas').screenshot({path:`/tmp/studio-sticker-${source}-${met?'repeat':'first'}.png`});assert.equal(await page.evaluate(()=>JSON.stringify({...localStorage})),before);await page.getByRole('button',{name:'关闭实际场景',exact:true}).click();
 }
 assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('PhotoPrinter catalog built/draft WASM: full original closure, pink selection/B ignored, charge exactly 50, printed species/tint persisted, card back visible, zero saves/errors/storage mutation.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
