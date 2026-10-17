const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const dir=path.join(__dirname,'../examples/ai-johto-berry'),job=JSON.parse(fs.readFileSync(path.join(dir,'job.json'))),context=JSON.parse(fs.readFileSync(path.join(dir,'context.json')));
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');
 await page.evaluate(async c=>{await(await import('/studio/project-draft.js')).writeProjectDraft({value:c.value,revision:c.revision,undo:[],redo:[]});},context);
 await page.locator('[data-id="project"]').click();await page.locator('#assistant-open').click();await page.locator('#ai-history').click();await page.locator(`.ai-job[data-job-id="${job.id}"]`).getByRole('button',{name:'查看任务结果',exact:true}).click();await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用到本机草稿'));await page.locator('#ai-close').click();
 await page.reload();await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 const draft=await page.evaluate(async()=>(await(await import('/studio/project-draft.js')).readProjectDraft()).value);
 assert.deepEqual(draft.operations.slice(0,context.value.operations.length),context.value.operations);
 await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('Johto_Berry');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();
 await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();await page.getByLabel('场景预览地图',{exact:true}).selectOption('Johto_Route29');await page.getByLabel('场景起点 X',{exact:true}).fill('25');await page.getByLabel('场景起点 Y',{exact:true}).fill('7');await page.getByLabel('演出 NPC 标识（可留空）',{exact:true}).fill('');

 const script=draft.operations.find(o=>o.table==='scripts'&&o.id==='Johto_Berry');assert.ok(script);
 const flags=[...new Set(Object.values(script.value.stmts).flat().filter(s=>s[0]==='setflag').map(s=>s[1][0]))];assert.equal(flags.length,1);const claimed=flags[0];
 for(const {received,full} of [{received:false,full:false},{received:true,full:false},{received:false,full:true}]) {
  await page.getByLabel('初始剧情状态 JSON',{exact:true}).fill(JSON.stringify({flags:{[claimed]:received},bag:{POTION:full?999:3},party:[{species:'CHARMANDER',level:10,moves:['EMBER']}]}));
  await page.getByRole('button',{name:'预览当前脚本草稿',exact:true}).click();const frame=page.frameLocator('iframe[title="游戏场景预览"]');
  await frame.locator('#seek').waitFor({timeout:120000});await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<600;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
  if(full){await frame.locator('#seek').fill('300');await frame.locator('canvas').screenshot({path:path.join(dir,'full-message.png')});}
  const observe=()=>frame.locator('body').evaluate(()=>window.studioSceneObservation());
  async function finish(){let o;for(let i=0;i<100;i++){await frame.locator('#a').click();await frame.locator('#seek').fill(String(Number(await frame.locator('#seek').inputValue())+30));o=await observe();assert.equal(o.error,null);if(o.state.finished)break;}assert.equal(o.state.finished,true);assert.equal(o.state.script_locked,false);return o;}
  let o=await finish();assert.equal(o.state.bag.POTION,full?999:received?3:5);assert.equal(o.state.watch[claimed],!full);assert.equal(o.state.bag.ORAN_BERRY||0,0);
  // Interact with the real map tile after the initial draft script finishes.
  await frame.locator('#up').click();await frame.locator('#seek').fill(String(Number(await frame.locator('#seek').inputValue())+30));
  await frame.locator('#a').click();o=await finish();
  assert.equal(o.state.bag.POTION,full?999:received?3:5);assert.equal(o.state.bag.ORAN_BERRY||0,0);
  fs.writeFileSync(path.join(dir,full?'full.json':received?'repeat.json':'first.json'),JSON.stringify(o,null,2));await frame.locator('canvas').screenshot({path:path.join(dir,full?'full.png':received?'repeat.png':'first.png')});
  if(full){
   async function key(id){await frame.locator('#'+id).click();await frame.locator('#seek').fill(String(Number(await frame.locator('#seek').inputValue())+120));}
   await key('start');await key('down');await key('down');await key('a');
   assert.equal((await observe()).state.menu.state,'Bag');
   await key('a');await key('down');await key('down');await key('a');
   await key('up');await key('a');await key('a');await key('a');
   assert.equal((await observe()).state.bag.POTION,997,'real bag TOSS frees two spaces');
   await key('b');await key('b');assert.equal((await observe()).state.menu,null);
   await key('up');await key('a');o=await finish();
   assert.equal(o.state.bag.POTION,999);assert.equal(o.state.watch[claimed],true);assert.equal(o.state.bag.ORAN_BERRY||0,0);
   fs.writeFileSync(path.join(dir,'full-retry.json'),JSON.stringify(o,null,2));
  }
  await page.getByRole('button',{name:'关闭实际场景',exact:true}).click();
 }
 assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('Real AI berry proposal applied via history; first grant adds two potions; repeat and full bag add nothing, full bag does not mark claimed; actual map interaction repeats correctly; full bag frees two spaces through TOSS and retry succeeds; no legacy berry, saves or browser errors.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
