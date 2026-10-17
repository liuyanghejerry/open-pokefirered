const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
const fs=require('node:fs');
(async()=>{
 const browser=await chromium.launch({headless:true});const context=await browser.newContext({viewport:{width:1680,height:1150}});const page=await context.newPage();const errors=[];page.on('pageerror',e=>errors.push(e.message));
 const out='/tmp/firered-studio-authoring';fs.mkdirSync(out,{recursive:true});
 const openMap=async()=>{await page.getByRole('button',{name:'地图制作',exact:true}).click();await page.locator('#search').fill('PalletTown');await page.getByRole('button',{name:'PalletTown',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#map').width===384);await page.locator('#zoom').selectOption('1');};
 const rect=async(x0,y0,x1,y1)=>{const b=await page.locator('#map').boundingBox();await page.mouse.move(b.x+x0*16+8,b.y+y0*16+8);await page.mouse.down();await page.mouse.move(b.x+x1*16+8,b.y+y1*16+8,{steps:5});await page.mouse.up();};
 try{
  await page.goto((process.env.STUDIO_URL||'http://127.0.0.1:8080')+'/studio/');await openMap();
  const expanded=await page.locator('.map-scroll').boundingBox();assert(expanded.y<220,'canvas remains near top');
  await page.locator('#toggle-nav').click();assert.equal(await page.locator('#activities').isVisible(),false);await page.locator('#toggle-browser').click();assert.equal(await page.locator('#browser').isVisible(),false);
  const collapsed=await page.locator('.map-scroll').boundingBox();assert(collapsed.width>expanded.width+300);
  await page.reload();assert.equal(await page.locator('#toggle-nav').getAttribute('aria-expanded'),'false');assert.equal(await page.locator('#toggle-browser').getAttribute('aria-expanded'),'false');
  await page.locator('#toggle-nav').click();await page.locator('#toggle-browser').click();await openMap();
  await page.getByRole('tab',{name:'全部素材',exact:true}).focus();await page.keyboard.press('ArrowRight');assert.equal(await page.getByRole('tab',{name:'地面与道路',exact:true}).getAttribute('aria-selected'),'true');

  await page.getByRole('tab',{name:'水域与岸线',exact:true}).click();
  assert.equal(await page.locator('#atlas').getAttribute('height'),'64');
  const atlasBox=await page.locator('#atlas').boundingBox();
  await page.mouse.click(atlasBox.x+11*16+8,atlasBox.y+2*16+8);
  assert(await page.evaluate(async()=>{const d=await(await fetch('/api/studio/map?id=PalletTown')).json();const im=new Image();im.src=d.atlas;await im.decode();const c=document.createElement('canvas');c.width=c.height=16;c.getContext('2d').drawImage(im,299%16*16,Math.floor(299/16)*16,16,16,0,0,16,16);return c.toDataURL()===document.querySelector('#selection').toDataURL();}),'category selection resolves original tile 299');
  await page.getByRole('tab',{name:'全部素材',exact:true}).click();
  const allBox=await page.locator('#atlas').boundingBox();await page.mouse.click(allBox.x+24,allBox.y+8);
  await page.locator('.tool-popover summary').click();await page.locator('#map-width').fill('32');await page.locator('#map-height').fill('32');await page.locator('#resize-map').click();await page.waitForFunction(()=>document.querySelector('#map').width===512);await page.locator('.tool-popover summary').click();
  await page.locator('#terrain-brush').selectOption('pond');await page.locator('#tool').selectOption('rect');await rect(18,21,26,28);await rect(14,25,21,28);
  const snapshot=()=>page.evaluate(async()=>JSON.stringify((await(await import('/studio/project-draft.js')).readEditorDraft('firered.studio.draft.v1.maps.PalletTown',{observe:false})).value));const pond=await snapshot();
  await page.locator('#undo').click();assert((await snapshot())!==pond);await page.locator('#redo').click();assert((await snapshot())===pond);
  await page.locator('#terrain-brush').selectOption('forest');await page.locator('#tool').selectOption('rect');await rect(2,22,10,29);
  await page.screenshot({path:out+'/terrain.png'});
  const draft=await page.evaluate(async()=>(await import('/studio/project-draft.js')).readEditorDraft('firered.studio.draft.v1.maps.PalletTown',{observe:false}));assert.equal(draft.value.width,32);assert(draft.value.extra.length>0);
  await page.reload();await page.getByRole('button',{name:'地图制作',exact:true}).click();await page.locator('#search').fill('PalletTown');await page.getByRole('button',{name:'PalletTown',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#map').width===512);await page.locator('#zoom').selectOption('1');assert.equal(await page.locator('#map-width').inputValue(),'32');
  await page.locator('.tool-popover summary').click();await page.locator('#map-width').fill('2');await page.locator('#map-height').fill('2');await page.locator('#resize-map').click();assert.match(await page.locator('#status').innerText(),/裁掉/);assert.equal(await page.locator('#map').getAttribute('width'),'512');await page.locator('.tool-popover summary').click();
  await page.locator('#tool').selectOption('inspect');await rect(3,10,3,10);await page.locator('#context-panel').waitFor();await page.getByText('地图事件与对话',{exact:true}).waitFor();await page.locator('#context-records textarea').first().waitFor();assert(await page.locator('#context-records textarea').count()>0);await page.screenshot({path:out+'/context.png'});await page.locator('#close-context').click();
  await page.locator('#terrain-brush').selectOption('path');await page.locator('#tool').selectOption('rect');await rect(25,10,30,15);await page.locator('#terrain-brush').selectOption('grass');await page.locator('#tool').selectOption('rect');await rect(27,12,28,13);
  await page.locator('.selection-panel summary').click();await page.locator('#prefabs').selectOption({label:'真新镇住宅'});await page.locator('#tool').selectOption('building');await rect(20,2,28,8);await page.screenshot({path:out+'/building.png'});

  await page.locator('#terrain-brush').selectOption('forest');await page.locator('#tool').selectOption('maze');const beforeMaze=await snapshot();await rect(1,20,14,31);assert.match(await page.locator('#status').innerText(),/偶数/);assert.equal(await snapshot(),beforeMaze,'invalid maze must preserve draft');
  await rect(2,20,15,29);await page.waitForFunction(async previous=>JSON.stringify((await(await import('/studio/project-draft.js')).readEditorDraft('firered.studio.draft.v1.maps.PalletTown',{observe:false})).value)!==previous,beforeMaze);const mazeDraft=await snapshot();
  await page.locator('#undo').click();assert.equal(await snapshot(),beforeMaze);await page.locator('#redo').click();assert.equal(await snapshot(),mazeDraft);await page.screenshot({path:out+'/maze.png'});
  await page.getByRole('button',{name:'宝可梦',exact:true}).click();await page.getByRole('button',{name:'BULBASAUR',exact:true}).click();await page.locator('summary').filter({hasText:'图鉴说明'}).waitFor();assert.equal(await page.getByRole('button',{name:'图鉴说明',exact:true}).count(),0);
  await page.getByRole('button',{name:'训练师',exact:true}).click();await page.getByRole('button',{name:'BEN · YOUNGSTER_BEN',exact:true}).waitFor();assert.equal(await page.getByRole('button',{name:/TRAINER_MAGMA_GRUNT_M/}).count(),0);await page.locator('#search').fill('MAGMA_GRUNT_M');await page.getByRole('button',{name:/TRAINER_MAGMA_GRUNT_M/}).click();await page.waitForFunction(()=>document.querySelector('#notice').textContent.includes('占位格式'));
  assert.deepEqual(errors,[]);console.log('Authoring browser passed: terrain, resize, undo, draft recovery, event context, species/dex, trainer placeholders');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
