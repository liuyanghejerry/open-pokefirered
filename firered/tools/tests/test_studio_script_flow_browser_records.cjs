// Real HTTP/UI save roundtrip against a disposable text table, never project assets.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-flow-'));
 fs.mkdirSync(path.join(temp,'assets'));
 fs.symlinkSync(path.join(root,'crates'),path.join(temp,'crates'));
 for(const name of fs.readdirSync(path.join(root,'assets'))){
  const src=path.join(root,'assets',name),dst=path.join(temp,'assets',name);
  if(['text','scripts','editor','encounters.json','trainers.json','pokedex.json','move_anims.json','items.json','item_icons.json','growth.json','tmhm_learnsets.json','pokedex_entries.json','battle_fronts.json','battle_backs.json','dex_footprints.json','pokemon_icons.bin'].includes(name))fs.cpSync(src,dst,{recursive:true});else fs.symlinkSync(src,dst);
 }
 const python=`import sys\nfrom pathlib import Path\nfrom http.server import ThreadingHTTPServer\nimport firered_studio as studio\nimport studio_server as server\nstudio.ROOT=Path(sys.argv[1])\noriginal=studio.map_info\ninfo=dict(original('PalletTown'))\nevents=studio.ROOT/'assets/isolated-events.json'\nevents.write_bytes(info['events'].read_bytes())\ninfo['events']=events\nstudio.map_info=lambda name: info if name=='PalletTown' else original(name)\nimport json\np=studio.ROOT/'assets/scripts/objects.json'\nd=json.loads(p.read_text())\nd['scripts']['StudioFlowTest']={'gap':None,'runnable':True,'stmts':{'StudioFlowTest':[['goto',['StudioFlowDone']]],'StudioFlowDone':[['end',[]]],'StudioFlowOther':[['end',[]]]}}\np.write_text(json.dumps(d))\ns=ThreadingHTTPServer(('127.0.0.1',0),server.Handler)\nprint(s.server_port,flush=True)\ns.serve_forever()`;
 const proc=spawn('python3',['-u','-c',python,temp],{env:{...process.env,PYTHONPATH:tools},stdio:['ignore','pipe','pipe']});
 let stderr='';proc.stderr.on('data',d=>stderr+=d);
 let browser;
 try{
  const port=await new Promise((resolve,reject)=>{proc.stdout.once('data',d=>resolve(Number(String(d).trim())));proc.once('error',reject);proc.once('exit',c=>reject(Error('Server exited '+c+' '+stderr)));});
  browser=await chromium.launch();const page=await browser.newPage(),errors=[];page.on('pageerror',e=>{errors.push(e.message);console.error('pageerror:',e.message);});
  await page.goto(`http://127.0.0.1:${port}/studio/`);

  const name='StudioFlowTest';
  await page.locator('#activities button[data-id="scripts"]').click();await page.locator('#search').fill(name);await page.getByRole('button',{name,exact:true}).click();
  const flow=page.getByLabel('脚本流程',{exact:true});await flow.getByRole('button',{name:'跳转 → StudioFlowDone',exact:true}).click();
  assert(await flow.locator('details[data-label="StudioFlowDone"]').evaluate(e=>e.open));
  const source=()=>JSON.parse(fs.readFileSync(path.join(temp,'assets/scripts/objects.json'))).scripts[name];const before=source();
  const input=()=>flow.getByLabel('StudioFlowTest 指令 1 参数 1',{exact:true});
  await input().fill('MissingTarget');await input().press('Tab');
  let response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await page.locator('#save').click();let result=await response;assert.equal(result.status(),400);assert((await result.json()).error.includes('跳转目标不存在'));assert.deepEqual(source(),before);
  await input().fill('StudioFlowOther');await input().press('Tab');
  response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await page.locator('#save').click();assert.equal((await response).status(),200);
  assert.equal(source().stmts[name][0][1][0],'StudioFlowOther');
  await flow.getByRole('button',{name:'启用结构编辑',exact:true}).click();
  const root=()=>flow.locator('details[data-label="StudioFlowTest"]');
  await root().getByRole('button',{name:'插入指令',exact:true}).click();await root().getByRole('button',{name:'插入指令',exact:true}).click();
  await flow.getByLabel('StudioFlowTest 指令 1 参数 1',{exact:true}).fill('2');await flow.getByLabel('StudioFlowTest 指令 1 参数 1',{exact:true}).press('Tab');
  await root().locator('.script-command').nth(0).getByRole('button',{name:'下移',exact:true}).click();await root().locator('.script-command').nth(0).getByRole('button',{name:'删除指令',exact:true}).click();
  await flow.getByLabel('新分支标签',{exact:true}).fill('StudioFlowNew');await flow.getByRole('button',{name:'新增分支',exact:true}).click();
  response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await page.locator('#save').click();assert.equal((await response).status(),200);
  assert.equal(source().studio_flow,true);assert.deepEqual(source().stmts[name],[['delay',['2']],['goto',['StudioFlowOther']]]);assert.deepEqual(source().stmts.StudioFlowNew,[['end',[]]]);
  const unused=flow.locator('details[data-label="StudioFlowNew"]');await unused.locator('summary').click();await unused.getByRole('button',{name:'删除分支',exact:true}).click();
  response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await page.locator('#save').click();assert.equal((await response).status(),200);
  assert.equal(source().stmts.StudioFlowNew,undefined);
  const used=flow.locator('details[data-label="StudioFlowOther"]');await used.locator('summary').click();await used.getByRole('button',{name:'删除分支',exact:true}).click();
  const unchanged=source();response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await page.locator('#save').click();assert.equal((await response).status(),400);assert.deepEqual(source(),unchanged);
  await page.locator('#undo').click();
  await flow.locator('details[data-label="StudioFlowOther"] summary').click();
  await flow.getByLabel('StudioFlowOther 新标签名',{exact:true}).fill('StudioFlowRenamed');
  await flow.locator('details[data-label="StudioFlowOther"]').getByRole('button',{name:'重命名分支',exact:true}).click();
  assert.equal(await flow.getByLabel('StudioFlowTest 指令 2 参数 1',{exact:true}).inputValue(),'StudioFlowRenamed');
  response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await page.locator('#save').click();assert.equal((await response).status(),200);
  assert.equal(source().stmts.StudioFlowOther,undefined);assert.deepEqual(source().stmts.StudioFlowRenamed,[['end',[]]]);
  assert.equal(source().stmts[name][1][1][0],'StudioFlowRenamed');
  await page.getByRole('button',{name:'＋ 新建脚本',exact:true}).click();await page.getByLabel('新脚本标签',{exact:true}).fill('StudioFlowCreated');await page.getByRole('button',{name:'创建脚本草稿',exact:true}).click();
  await page.getByLabel('脚本流程',{exact:true}).getByRole('button',{name:'插入指令',exact:true}).click();
  response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await page.locator('#save').click();assert.equal((await response).status(),200);
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(temp,'assets/scripts/objects.json'))).scripts.StudioFlowCreated.stmts.StudioFlowCreated,[['delay',['1']],['end',[]]]);
  const created='StudioFlowCreated';
  await flow.getByLabel(`${created} 指令 1 类型`,{exact:true}).selectOption('giveitem');
  await flow.getByLabel(`${created} 指令 1 参数 1`,{exact:true}).fill('ITEM_POTION');await flow.getByLabel(`${created} 指令 1 参数 1`,{exact:true}).press('Tab');
  await flow.getByLabel(`${created} 指令 1 参数形式`,{exact:true}).selectOption('2');
  assert.equal(await flow.getByLabel(`${created} 指令 1 参数 1`,{exact:true}).inputValue(),'ITEM_POTION');
  await flow.getByLabel(`${created} 指令 1 参数 2`,{exact:true}).fill('3');await flow.getByLabel(`${created} 指令 1 参数 2`,{exact:true}).press('Tab');
  response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await page.locator('#save').click();assert.equal((await response).status(),200);
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(temp,'assets/scripts/objects.json'))).scripts[created].stmts[created][0],['giveitem',['ITEM_POTION','3']]);
  await page.reload();await page.locator('#activities button[data-id="scripts"]').click();await page.locator('#search').fill(created);await page.getByRole('button',{name:created,exact:true}).click();
  assert.equal(await flow.getByLabel(`${created} 指令 1 参数形式`,{exact:true}).inputValue(),'2');
  assert.equal(await flow.getByLabel(`${created} 指令 1 参数 2`,{exact:true}).inputValue(),'3');
  const transformed=await page.evaluate(async()=>{const {scriptArgumentsForForm:f}=await import('/studio/script-flow.js');return [f('warp',['MAP_TEST','7','9'],4,{}),f('warp',['MAP_TEST','255','7','9'],3,{})];});
  assert.deepEqual(transformed,[['MAP_TEST','255','7','9'],['MAP_TEST','7','9']]);
  for(const [table,file] of [['map-scripts','map_scripts.json'],['trigger-scripts','triggers.json']]){
   const created='StudioAuth_'+table.replaceAll('-','_');
   await page.locator(`#activities button[data-id="${table}"]`).click();
   await page.getByRole('button',{name:'＋ 新建脚本',exact:true}).click();await page.getByLabel('新脚本标签',{exact:true}).fill(created);await page.getByRole('button',{name:'创建脚本草稿',exact:true}).click();
   await flow.getByRole('button',{name:'插入指令',exact:true}).click();
   await page.reload();await page.locator(`#activities button[data-id="${table}"]`).click();await page.locator('#search').fill(created);await page.getByRole('button',{name:created,exact:true}).click();
   assert.equal(await flow.getByLabel(`${created} 指令 1 参数 1`,{exact:true}).inputValue(),'1');
   response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await page.locator('#save').click();assert.equal((await response).status(),200);
   assert.deepEqual(JSON.parse(fs.readFileSync(path.join(temp,'assets/scripts',file))).scripts[created].stmts[created],[['delay',['1']],['end',[]]]);
  }
  const options=await page.evaluate(async()=>{const r=await fetch('/api/studio/event-script-options');return r.json();});
  assert(options.some(r=>r.id==='StudioAuth_trigger_scripts'));assert(options.some(r=>r.id==='StudioAuth_map_scripts'));
  // Supported commands without a corpus sample must also be selectable and saved.
  const label='StudioAuth_map_scripts';await page.locator('#activities button[data-id="map-scripts"]').click();await page.locator('#search').fill(label);await page.getByRole('button',{name:label,exact:true}).click();
  const selector=flow.getByLabel(`${label} 指令 1 类型`,{exact:true});
  const expected=['addmoney','call_if_gt','checkflag','delayvar','fadeout','getgamestat','goto_if_gt','setmonmove','setorcopyvar'];
  await selector.waitFor({state:'visible'});const available=await selector.locator('option').evaluateAll(options=>options.map(o=>o.value));for(const op of expected)assert(available.includes(op),op);
  await selector.selectOption('checkflag');await flow.getByLabel(`${label} 指令 1 参数 1`,{exact:true}).fill('FLAG_STUDIO_READY');await flow.getByLabel(`${label} 指令 1 参数 1`,{exact:true}).press('Tab');
  response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await page.locator('#save').click();assert.equal((await response).status(),200);
  await page.reload();await page.locator('#activities button[data-id="map-scripts"]').click();await page.locator('#search').fill(label);await page.getByRole('button',{name:label,exact:true}).click();assert.equal(await flow.getByLabel(`${label} 指令 1 类型`,{exact:true}).inputValue(),'checkflag');assert.equal(await flow.getByLabel(`${label} 指令 1 参数 1`,{exact:true}).inputValue(),'FLAG_STUDIO_READY');
  if(process.env.STUDIO_SCRIPT_MONEY){
   const type=()=>flow.getByLabel(`${label} 指令 1 类型`,{exact:true}),amount=()=>flow.getByLabel(`${label} 指令 1 参数 1`,{exact:true});
   await type().selectOption('addmoney');await flow.getByLabel(`${label} 指令 1 参数形式`,{exact:true}).selectOption('1');await amount().fill('100000');await amount().press('Tab');
   response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await page.locator('#save').click();assert.equal((await response).status(),200);
   const saved=()=>JSON.parse(fs.readFileSync(path.join(temp,'assets/scripts/map_scripts.json'))).scripts[label];assert.deepEqual(saved().stmts[label][0],['addmoney',['100000']]);const baseline=saved();
   await amount().fill('4294967296');await amount().press('Tab');response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await page.locator('#save').click();let invalid=await response;assert.equal(invalid.status(),400);assert((await invalid.json()).error.includes('金钱'));assert.deepEqual(saved(),baseline);await page.locator('#undo').click();assert.equal(await amount().inputValue(),'100000');
   await amount().fill('0xFFFFFFFF');await amount().press('Tab');await flow.getByLabel(`${label} 指令 1 参数形式`,{exact:true}).selectOption('2');const ignore=flow.getByLabel(`${label} 指令 1 参数 2`,{exact:true});await ignore.fill('TRUE');await ignore.press('Tab');
   response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await page.locator('#save').click();assert.equal((await response).status(),200);await page.reload();await page.locator('#activities button[data-id="map-scripts"]').click();await page.locator('#search').fill(label);await page.getByRole('button',{name:label,exact:true}).click();assert.equal(await amount().inputValue(),'0xFFFFFFFF');assert.equal(await flow.getByLabel(`${label} 指令 1 参数 2`,{exact:true}).inputValue(),'TRUE');assert.deepEqual(saved().stmts[label][0],['addmoney',['0xFFFFFFFF','TRUE']]);
  }
  if(process.env.STUDIO_SCRIPT_OUTPUT){fs.mkdirSync(process.env.STUDIO_SCRIPT_OUTPUT,{recursive:true});await page.screenshot({path:path.join(process.env.STUDIO_SCRIPT_OUTPUT,'script-editor.png')});fs.writeFileSync(path.join(process.env.STUDIO_SCRIPT_OUTPUT,'report.json'),JSON.stringify({passed:true,errors,currency_operands_verified:Boolean(process.env.STUDIO_SCRIPT_MONEY),omitted_commands:expected,scope:'Manual script creation/structural editing/reference guards plus all nine omitted choices and checkflag save/reload against isolated backend.'},null,2));}
  assert.deepEqual(errors,[]);console.log('Script flow references, conversion, insert/delete/reorder, new branch and manual new script save passed.');
 }catch(e){console.error(stderr);if(browser)console.error(await browser.contexts()[0].pages()[0].locator('body').innerText());throw e;}finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
