// Run after `make ... serve`. Uses an isolated browser context and never saves
// edits to game assets. Set PLAYWRIGHT_MODULE to an external installation if needed.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
const path=require('node:path');
const fs=require('node:fs');
(async()=>{
 const browser=await chromium.launch({headless:true});
 const context=await browser.newContext({viewport:{width:1600,height:1000}});
 const page=await context.newPage();
 const errors=[];page.on('pageerror',e=>errors.push(e.message));
 const output=process.env.STUDIO_SCREENSHOTS||'/tmp/firered-studio-review';fs.mkdirSync(output,{recursive:true});
 try{
  await page.goto('http://127.0.0.1:8080/studio/');
  await page.getByRole('button',{name:'宝可梦',exact:true}).click();
  await page.getByRole('button',{name:'BULBASAUR',exact:true}).click();
  await page.locator('.resource-cards img').first().waitFor();assert.equal(await page.locator('.resource-cards img').count(),4);
  assert(await page.locator('audio').evaluate(async a=>{a.load();await a.play();a.pause();return a.duration>0;}));
  await page.locator('summary').filter({hasText:'图鉴说明'}).waitFor();
  const hp=page.getByLabel('HP',{exact:true});await hp.waitFor();assert.equal(await hp.inputValue(),'45');
  await hp.fill('46');await hp.press('Tab');assert.match(await page.locator('#dirty').innerText(),/未保存/);
  await page.getByRole('button',{name:'撤销',exact:true}).click();assert.equal(await hp.inputValue(),'45');
  await page.getByRole('button',{name:'重做',exact:true}).click();assert.equal(await hp.inputValue(),'46');
  await page.reload();await page.getByRole('button',{name:'宝可梦',exact:true}).click();await page.getByRole('button',{name:'BULBASAUR',exact:true}).click();await hp.waitFor();assert.equal(await hp.inputValue(),'46');
  page.once('dialog',d=>d.accept());await page.getByRole('button',{name:'重新载入',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#dirty').textContent==='已保存');assert.equal(await hp.inputValue(),'45');
  await page.screenshot({path:path.join(output,'studio-species.png')});
  for(const [module,record,count] of [['道具','MASTER_BALL',1]]){
   await page.getByRole('button',{name:module,exact:true}).click();await page.locator('#search').fill(record);await page.getByRole('button',{name:record,exact:true}).click();
   await page.locator('.resource-cards img').first().waitFor();assert.equal(await page.locator('.resource-cards img').count(),count);
   assert(await page.locator('.resource-cards img').evaluateAll(imgs=>imgs.every(i=>i.complete&&i.naturalWidth>0)));
  }
  await page.getByRole('button',{name:'招式',exact:true}).click();await page.locator('#search').fill('TACKLE');await page.getByRole('button',{name:'TACKLE',exact:true}).click();await page.getByRole('combobox',{name:'move_type',exact:true}).waitFor();
  await page.getByRole('combobox',{name:'move_type',exact:true}).selectOption('TYPE_FIRE');assert.equal(await page.getByRole('spinbutton',{name:'type_id',exact:true}).inputValue(),'10');
  await page.getByRole('button',{name:'撤销',exact:true}).click();
  await page.getByRole('button',{name:'地图制作',exact:true}).click();await page.locator('#search').fill('PalletTown');await page.getByRole('button',{name:'PalletTown',exact:true}).click();await page.locator('#atlas').waitFor();await page.waitForFunction(()=>document.querySelector('#map').width===384);
  await page.waitForFunction(()=>Number(document.querySelector('#map').dataset.npcCount)>0);
  await page.locator('#tool').selectOption('paint');await page.locator('#layer').selectOption('collision');await page.locator('#collision').selectOption('3');
  const canvas=await page.locator('#map').boundingBox();await page.mouse.move(canvas.x+7*32+16,canvas.y+2*32+16);await page.mouse.down();await page.mouse.move(canvas.x+10*32+16,canvas.y+2*32+16,{steps:8});await page.mouse.up();assert.match(await page.locator('#dirty').innerText(),/未保存/);
  await page.getByRole('button',{name:'撤销',exact:true}).click();assert.equal(await page.locator('#dirty').innerText(),'已保存');
  // Select a 2x2 atlas region and stamp it as a single undoable gesture.
  await page.locator('#layer').selectOption('tiles');await page.locator('.material-scroll').evaluate(el=>el.scrollTop=0);
  let atlasBox=await page.locator('#atlas').boundingBox();
  await page.mouse.move(atlasBox.x+24,atlasBox.y+8);await page.mouse.down();await page.mouse.move(atlasBox.x+40,atlasBox.y+24);await page.mouse.up();
  assert.equal(await page.locator('#selection').getAttribute('width'),'32');assert.equal(await page.locator('#selection').getAttribute('height'),'32');
  await page.locator('#map').scrollIntoViewIfNeeded();let mapBox=await page.locator('#map').boundingBox();
  await page.mouse.click(mapBox.x+6*32+16,mapBox.y+3*32+16);assert.match(await page.locator('#dirty').innerText(),/未保存/);
  await page.keyboard.press('Control+z');assert.equal(await page.locator('#dirty').innerText(),'已保存');
  // Right drag copies a rectangular selection without changing the map.
  await page.mouse.move(mapBox.x+6*32+16,mapBox.y+3*32+16);await page.mouse.down({button:'right'});await page.mouse.move(mapBox.x+8*32+16,mapBox.y+4*32+16);await page.mouse.up({button:'right'});
  assert.equal(await page.locator('#selection').getAttribute('width'),'48');assert.equal(await page.locator('#selection').getAttribute('height'),'32');assert.equal(await page.locator('#dirty').innerText(),'已保存');
  await page.keyboard.press('r');assert.equal(await page.locator('#tool').inputValue(),'rect');
  await page.mouse.move(mapBox.x+4*32+16,mapBox.y+2*32+16);await page.mouse.down();await page.mouse.move(mapBox.x+9*32+16,mapBox.y+3*32+16);assert.equal(await page.locator('#dirty').innerText(),'已保存');await page.mouse.up();assert.match(await page.locator('#dirty').innerText(),/未保存/);
  await page.keyboard.press('Control+z');assert.equal(await page.locator('#dirty').innerText(),'已保存');
  await page.keyboard.press('Control+y');assert.match(await page.locator('#dirty').innerText(),/未保存/);await page.keyboard.press('Control+z');
  // Saved prefab selection is filtered to this map's compatible tileset.
  await page.locator('.selection-panel summary').click();await page.locator('#prefabs').selectOption({label:'真新镇住宅'});assert.equal(await page.locator('#selection').getAttribute('width'),'80');
  // Select a complete 3x3 stencil and exercise the smart brush and global fill.
  await page.locator('.material-scroll').evaluate(el=>el.scrollTop=0);atlasBox=await page.locator('#atlas').boundingBox();
  await page.mouse.move(atlasBox.x+24,atlasBox.y+24);await page.mouse.down();await page.mouse.move(atlasBox.x+56,atlasBox.y+56);await page.mouse.up();
  await page.locator('#smart-path').check();await page.locator('#tool').selectOption('paint');await page.locator('#map').scrollIntoViewIfNeeded();mapBox=await page.locator('#map').boundingBox();
  await page.mouse.click(mapBox.x+7*32+16,mapBox.y+2*32+16);assert.match(await page.locator('#dirty').innerText(),/未保存/);await page.keyboard.press('Control+z');
  await page.locator('#smart-path').uncheck();await page.locator('#tool').selectOption('fill');await page.keyboard.down('Control');await page.mouse.click(mapBox.x+7*32+16,mapBox.y+2*32+16);await page.keyboard.up('Control');assert.match(await page.locator('#dirty').innerText(),/未保存/);await page.keyboard.press('Control+z');assert.equal(await page.locator('#dirty').innerText(),'已保存');
  await page.locator('#prefabs').selectOption({label:'真新镇住宅'});
  await page.locator('#grid-map').check();await page.locator('.material-scroll').evaluate(el=>el.scrollTop=0);await page.screenshot({path:path.join(output,'studio-map.png')});

  await page.getByRole('button',{name:'编辑本地图的 NPC 与出口',exact:true}).click();await page.locator('#form').waitFor();assert.equal(await page.locator('#title').innerText(),'PalletTown');assert.match(await page.locator('#form').innerText(),/warps/);

  await page.getByRole('button',{name:'打开试玩',exact:true}).click();const game=page.frameLocator('#game');await game.locator('#game-canvas').waitFor({timeout:60000});await game.locator('#loading').waitFor({state:'hidden',timeout:60000});
  await page.waitForFunction(()=>localStorage.getItem('firered.johto.review.v1'));
  const before=await page.evaluate(()=>localStorage.getItem('firered.johto.review.v1'));
  await game.locator('#game-canvas').click();await page.keyboard.down('ArrowDown');await page.waitForTimeout(350);await page.keyboard.up('ArrowDown');
  await page.waitForFunction(before=>localStorage.getItem('firered.johto.review.v1')!==before,before);
  const moved=await page.evaluate(()=>JSON.parse(localStorage.getItem('firered.johto.review.v1')));
  await page.getByRole('button',{name:'刷新试玩',exact:true}).click();await game.locator('#loading').waitFor({state:'hidden',timeout:60000});
  const restored=await page.evaluate(()=>JSON.parse(localStorage.getItem('firered.johto.review.v1')));assert.equal(restored.x,moved.x);assert.equal(restored.y,moved.y);
  await page.screenshot({path:path.join(output,'studio-play.png')});
  await page.getByRole('button',{name:'关闭',exact:true}).click();
  await page.getByRole('button',{name:'构建试玩',exact:true}).click();await page.locator('#status').filter({hasText:'试玩已更新'}).waitFor({timeout:60000});
  assert.deepEqual(errors,[]);
  console.log('Browser passed: modules, typed edits, undo/redo, refresh drafts, map drag, events, integrated map tools, game keyboard and refresh position. Screenshots:',output);
 }finally{await context.close();await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
