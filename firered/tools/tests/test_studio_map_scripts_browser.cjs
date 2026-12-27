// Real HTTP/UI save roundtrip against a disposable text table, never project assets.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-text-browser-'));
 fs.mkdirSync(path.join(temp,'assets'));
 fs.symlinkSync(path.join(root,'crates'),path.join(temp,'crates'));
 for(const name of fs.readdirSync(path.join(root,'assets'))){
  const src=path.join(root,'assets',name),dst=path.join(temp,'assets',name);
  if(['text','scripts','editor','encounters.json','trainers.json','pokedex.json','move_anims.json','items.json','item_icons.json','growth.json','tmhm_learnsets.json','pokedex_entries.json','battle_fronts.json','battle_backs.json','dex_footprints.json','pokemon_icons.bin'].includes(name))fs.cpSync(src,dst,{recursive:true});else fs.symlinkSync(src,dst);
 }
 const python=`import sys\nfrom pathlib import Path\nfrom http.server import ThreadingHTTPServer\nimport firered_studio as studio\nimport studio_server as server\nstudio.ROOT=Path(sys.argv[1])\noriginal=studio.map_info\ninfo=dict(original('PalletTown'))\nevents=studio.ROOT/'assets/isolated-events.json'\nevents.write_bytes(info['events'].read_bytes())\ninfo['events']=events\nstudio.map_info=lambda name: info if name=='PalletTown' else original(name)\ns=ThreadingHTTPServer(('127.0.0.1',0),server.Handler)\nprint(s.server_port,flush=True)\ns.serve_forever()`;
 const proc=spawn('python3',['-u','-c',python,temp],{env:{...process.env,PYTHONPATH:tools},stdio:['ignore','pipe','pipe']});
 let stderr='';proc.stderr.on('data',d=>stderr+=d);
 let browser;
 try{
  const port=await new Promise((resolve,reject)=>{proc.stdout.once('data',d=>resolve(Number(String(d).trim())));proc.once('error',reject);proc.once('exit',c=>reject(Error('Server exited '+c+' '+stderr)));});
  browser=await chromium.launch();const page=await browser.newPage(),errors=[];page.on('pageerror',e=>{errors.push(e.message);console.error('pageerror:',e.message);});
  await page.goto(`http://127.0.0.1:${port}/studio/`);
  await page.locator('#activities button[data-id="maps"]').click();
  await page.locator('#search').fill('PalletTown');
  await page.getByRole('button',{name:'PalletTown',exact:true}).click();
  await page.getByRole('button',{name:'编辑地图入场脚本',exact:true}).click();
  const box=page.locator('.related-editor').filter({has:page.locator('summary',{hasText:'地图入场 · on_transition · PalletTown_OnTransition'})});
  await box.locator(':scope > summary').click();
  const fieldPath=JSON.stringify(['stmts','PalletTown_EventScript_SetSignLadyPos','1','1','1']);
  // Expand nested branches, then use the exact structured field path.
  await box.locator('details').evaluateAll(nodes=>nodes.forEach(n=>n.open=true));
  const locator=box.locator('[data-field-path='+JSON.stringify(fieldPath)+']');
  await locator.fill('7');await locator.press('Tab');
  const scriptFile=path.join(temp,'assets/scripts/map_scripts.json');
  const value=()=>JSON.parse(fs.readFileSync(scriptFile)).scripts.PalletTown_OnTransition.stmts.PalletTown_EventScript_SetSignLadyPos[1][1][1];
  assert.equal(value(),'5');
  await box.getByRole('button',{name:'保存地图入场',exact:true}).click();
  await box.getByText('关联内容已保存',{exact:true}).waitFor();assert.equal(value(),'7');
  await page.locator('#close-context').click();
  await page.getByRole('button',{name:'地图入场脚本',exact:true}).click();
  await page.locator('#search').fill('PalletTown_OnTransition');
  await page.getByRole('button',{name:'PalletTown_OnTransition',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#title').textContent==='PalletTown_OnTransition');
  await page.locator('#activities button[data-id="maps"]').click();
  await page.locator('#search').fill('PalletTown');await page.getByRole('button',{name:'PalletTown',exact:true}).click();
  await page.getByRole('button',{name:'新增告示牌 / 踩格事件 / 隐藏道具',exact:true}).click();
  await page.getByLabel('事件 X',{exact:true}).fill('9');await page.getByLabel('事件 Y',{exact:true}).fill('10');
  await page.getByLabel('执行脚本',{exact:true}).selectOption('PalletTown_EventScript_SignLady');
  await page.getByRole('button',{name:'预览新增事件',exact:true}).click();
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
  await page.getByRole('button',{name:'保存这组当前草稿',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('整组已保存'));
  assert.equal(JSON.parse(fs.readFileSync(path.join(temp,'assets/isolated-events.json'))).bg_events.at(-1).type,'studio_sign');
  await page.locator('#ai-close').click();
  await page.getByRole('button',{name:/^背景交互 \(9, 10\)/}).click();
  const eventBox=page.locator('.related-editor').filter({has:page.locator(':scope > summary',{hasText:'事件属性'})});
  await eventBox.getByLabel('执行脚本',{exact:true}).selectOption('PalletTown_EventScript_FatMan');
  await eventBox.getByRole('button',{name:'保存事件属性',exact:true}).click();
  await page.locator('#context-records').getByText('绑定脚本 · PalletTown_EventScript_FatMan',{exact:true}).waitFor();
  assert.equal(JSON.parse(fs.readFileSync(path.join(temp,'assets/isolated-events.json'))).bg_events.at(-1).script,'PalletTown_EventScript_FatMan');
  await page.locator('#close-context').click();
  const created=await page.request.post(`http://127.0.0.1:${port}/api/studio/create-map`,{data:{id:'Custom_WarpRoom',template:'PalletTown',width:12,height:10,fill:0x3001}});assert.equal(created.ok(),true);
  await page.reload();await page.locator('#activities button[data-id="maps"]').click();await page.locator('#search').fill('PalletTown');await page.getByRole('button',{name:'PalletTown',exact:true}).click();
  await page.getByRole('button',{name:'新增双向出口',exact:true}).click();
  await page.getByLabel('目标地图',{exact:true}).selectOption('Custom_WarpRoom');
  for(const [label,value] of [['本地图出口 X','9'],['本地图出口 Y','12'],['目标出口 X','3'],['目标出口 Y','4']])await page.getByLabel(label,{exact:true}).fill(value);
  await page.getByRole('button',{name:'预览双向出口',exact:true}).click();await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
  await page.getByRole('button',{name:'保存这组当前草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('整组已保存'));
  const source=JSON.parse(fs.readFileSync(path.join(temp,'assets/isolated-events.json'))).warps;
  const room=JSON.parse(JSON.parse(fs.readFileSync(path.join(temp,'assets/editor/map-layouts.json'))).maps.Custom_WarpRoom.events_json).warps;
  assert.equal(source.at(-1).dest_map_name,'Custom_WarpRoom');assert.equal(source.at(-1).dest_warp_id,0);assert.equal(room[0].dest_warp_id,source.length-1);
  assert.deepEqual(errors,[]);
  console.log('Map entry script browser: map context -> parameter draft -> saved source -> module page; new background interaction and reciprocal warp preview/apply/save passed.');
 }finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
