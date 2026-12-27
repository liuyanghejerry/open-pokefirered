// Movement authoring through real HTTP/UI against isolated runtime resources.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-movement-'));
 fs.mkdirSync(path.join(temp,'assets'));
 fs.symlinkSync(path.join(root,'crates'),path.join(temp,'crates'));
 for(const name of fs.readdirSync(path.join(root,'assets'))){
  const src=path.join(root,'assets',name),dst=path.join(temp,'assets',name);
  if(['text','scripts','editor','encounters.json','trainers.json','movements.json','pokedex.json','move_anims.json','items.json','item_icons.json','growth.json','tmhm_learnsets.json','pokedex_entries.json','battle_fronts.json','battle_backs.json','dex_footprints.json','pokemon_icons.bin'].includes(name))fs.cpSync(src,dst,{recursive:true});else fs.symlinkSync(src,dst);
 }
 const python=`import sys\nfrom pathlib import Path\nfrom http.server import ThreadingHTTPServer\nimport firered_studio as studio\nimport studio_server as server\nstudio.ROOT=Path(sys.argv[1])\nstudio.save_record('movements','common/Studio_Existing_Sequence',['face_up','step_end'],'new')\nstudio.save_record('scripts','Studio_Movement_Link',{'gap':None,'runnable':True,'studio_flow':True,'stmts':{'Studio_Movement_Link':[['applymovement',['LOCALID_PLAYER','Studio_Existing_Sequence']],['waitmovement',['LOCALID_PLAYER']],['end',[]]]}},'new')\ns=ThreadingHTTPServer(('127.0.0.1',0),server.Handler)\nprint(s.server_port,flush=True)\ns.serve_forever()`;
 const proc=spawn('python3',['-u','-c',python,temp],{env:{...process.env,PYTHONPATH:tools},stdio:['ignore','pipe','pipe']});
 let stderr='';proc.stderr.on('data',d=>stderr+=d);
 let browser;
 try{
  const port=await new Promise((resolve,reject)=>{proc.stdout.once('data',d=>resolve(Number(String(d).trim())));proc.once('error',reject);proc.once('exit',c=>reject(Error('Server exited '+c+' '+stderr)));});
  browser=await chromium.launch();const page=await browser.newPage(),errors=[];page.on('pageerror',e=>{errors.push(e.message);console.error('pageerror:',e.message);});
  await page.goto(`http://127.0.0.1:${port}/studio/`);

  await page.locator('#activities button[data-id="movements"]').click();await page.locator('#new-movement').click();
  await page.getByLabel('动作标签',{exact:true}).fill('Studio_Browser_Movement');await page.getByRole('button',{name:'创建动作草稿',exact:true}).click();
  await page.getByLabel('动作 1',{exact:true}).selectOption('walk_right');await page.getByRole('button',{name:'添加动作',exact:true}).click();
  await page.getByLabel('动作 2',{exact:true}).selectOption('delay_8');
  const source=()=>JSON.parse(fs.readFileSync(path.join(temp,'assets/movements.json'))).common;
  assert.equal(source().Studio_Browser_Movement,undefined);
  await page.reload();await page.locator('#activities button[data-id="movements"]').click();await page.locator('#search').fill('Studio_Browser_Movement');
  await page.getByRole('button',{name:/common\/Studio_Browser_Movement/}).click();await page.waitForFunction(()=>document.querySelector('#title').textContent==='common/Studio_Browser_Movement');
  assert.equal(await page.getByLabel('动作 1',{exact:true}).inputValue(),'walk_right');assert.equal(await page.getByLabel('动作 2',{exact:true}).inputValue(),'delay_8');
  await page.locator('#save').click();await page.waitForFunction(()=>document.querySelector('#dirty').textContent==='已保存');
  assert.deepEqual(source().Studio_Browser_Movement,['walk_right','delay_8','step_end']);
  await page.locator('#activities button[data-id="scripts"]').click();await page.locator('#search').fill('Studio_Movement_Link');await page.getByRole('button',{name:'Studio_Movement_Link',exact:true}).click();
  await page.getByRole('button',{name:'编辑动作 → common/Studio_Existing_Sequence',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#title').textContent.includes('Studio_Existing_Sequence'));
  assert.equal(await page.getByLabel('动作 1',{exact:true}).inputValue(),'face_up');
  let response=page.waitForResponse(r=>r.url().endsWith('/api/studio/content-preview'));
  await page.locator('#remove-record').click();assert.equal((await response).status(),400);assert(source().Studio_Existing_Sequence);
  await page.locator('#search').fill('Studio_Browser_Movement');await page.getByRole('button',{name:/common\/Studio_Browser_Movement/}).click();await page.waitForFunction(()=>document.querySelector('#title').textContent==='common/Studio_Browser_Movement');
  await page.locator('#remove-record').click();await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#form').textContent.includes('此记录待删除'));
  await page.getByRole('button',{name:'撤销整组应用',exact:true}).click();await page.getByLabel('动作 1',{exact:true}).waitFor();
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#form').textContent.includes('此记录待删除'));
  await page.reload();await page.locator('#activities button[data-id="movements"]').click();await page.locator('#search').fill('Studio_Browser_Movement');await page.getByRole('button',{name:/common\/Studio_Browser_Movement/}).click();await page.waitForFunction(()=>document.querySelector('#title').textContent==='common/Studio_Browser_Movement');
  await page.waitForFunction(()=>document.querySelector('#form').textContent.includes('此记录待删除'));
  if(!await page.locator('#assistant-panel').isVisible())await page.locator('#assistant-open').click();
  response=page.waitForResponse(r=>r.url().endsWith('/api/studio/content-save'));await page.getByRole('button',{name:'保存这组当前草稿',exact:true}).click();assert.equal((await response).status(),200);
  assert.equal(source().Studio_Browser_Movement,undefined);assert(source().Studio_Existing_Sequence);
  if(process.env.STUDIO_SCREENSHOT)await page.screenshot({path:process.env.STUDIO_SCREENSHOT,fullPage:true});
  assert.deepEqual(errors,[]);console.log('Movement creation, editing, refreshed recovery, save and script-to-movement navigation passed.');
 }catch(e){console.error(stderr.slice(-2500));throw e;}finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
