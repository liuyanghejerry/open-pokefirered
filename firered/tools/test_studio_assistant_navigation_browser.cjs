const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{const out='firered/examples/studio-navigation-audit',browser=await chromium.launch(),p=await browser.newPage({viewport:{width:1600,height:1100}}),errors=[],starts=[];p.on('pageerror',e=>errors.push(e.message));
 let holding=false,release,seen;const gate=new Promise(r=>release=r),requested=new Promise(r=>seen=r);
 await p.route('**/api/studio/record?*',async route=>{if(holding&&new URL(route.request().url()).searchParams.get('table')==='items'){seen();await gate;}await route.continue();});
 await p.route('**/api/studio/assistant-start',async route=>{starts.push(route.request().postDataJSON());await route.fulfill({json:{id:'navigation-check',running:true}});});
 await p.route('**/api/studio/assistant-job?*',route=>route.fulfill({json:{id:'navigation-check',running:false,phase:'检查完成',proposal:{summary:'只检查上下文',drafts:[],images:[],notes:[]}}}));
 const focus=()=>p.locator('#ai-focus');const expectFocus=async text=>p.waitForFunction(text=>document.querySelector('#ai-focus').textContent.includes(text),text);
 const activity=async id=>p.locator('#activities [data-id="'+id+'"]').click();
 const record=async(id,name)=>{await activity(id);await p.locator('#search').fill(name);await p.getByRole('button',{name,exact:true}).click();await p.waitForFunction(()=>!document.querySelector('#content').hidden&&document.querySelector('#status').textContent!=='载入中…');};
 try{
  await p.goto((process.env.STUDIO_URL||'http://127.0.0.1:8081')+'/studio/');await record('items','POTION');await p.locator('#assistant-open').click();await expectFocus('items · POTION');
  await record('moves','TACKLE');await expectFocus('moves · TACKLE');
  await record('species','BULBASAUR');await expectFocus('species · BULBASAUR');await p.locator('#species-tab-growth').click();await expectFocus('成长与进化');await p.locator('#species-tab-dex').click();await expectFocus('图鉴说明');
  await activity('items');await expectFocus('未选择内容');holding=true;await p.locator('#search').fill('POTION');await p.getByRole('button',{name:'POTION',exact:true}).click();await requested;await expectFocus('正在载入');await p.locator('#ai-prompt').fill('只检查当前对象');await p.locator('#ai-send').click();await p.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('载入完成后'));assert.equal(starts.length,0);holding=false;release();await expectFocus('items · POTION');
  await p.locator('#ai-send').click();await p.waitForFunction(()=>!document.querySelector('#ai-send').disabled);assert.equal(starts.length,1);assert.equal(starts[0].context.table,'items');assert.equal(starts[0].context.id,'POTION');
  await record('maps','PalletTown');await expectFocus('maps · PalletTown');await p.locator('#zoom').selectOption('1');const map=await p.locator('#map').boundingBox();await p.mouse.click(map.x+3*16+8,map.y+10*16+8);await p.locator('#context-panel').waitFor();await expectFocus('当前事件：PalletTown');
  await p.locator('#close-context').evaluate(b=>b.click());await expectFocus('当前内容：maps · PalletTown');
  await activity('regions');await expectFocus('regions · overview');await p.getByRole('tab',{name:'玩家地区大地图',exact:true}).click();await expectFocus('world-maps · overview');await p.locator('#ai-send').click();await p.waitForFunction(()=>!document.querySelector('#ai-send').disabled);assert.equal(starts[1].context.table,'world-maps');assert.equal(starts[1].context.region_id,'kanto');
  await activity('assets');await expectFocus('assets ·');assert(!await focus().textContent().then(t=>t.includes('PalletTown')));await p.screenshot({path:out+'/focus-current.png'});
  assert.deepEqual(errors,[]);fs.writeFileSync(out+'/focus-report.json',JSON.stringify({passed:true,real_model_calls:0,record_and_module_focus:true,species_tabs:true,npc_focus_and_close:true,region_modes:true,pixel_focus:true,loading_blocks_stale_context:true,sent_context_matches_focus:true,errors},null,2));
 }catch(e){await p.screenshot({path:out+'/focus-failure.png'});fs.writeFileSync(out+'/focus-failure.txt',await p.locator('body').innerText());throw e;}finally{release();await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
