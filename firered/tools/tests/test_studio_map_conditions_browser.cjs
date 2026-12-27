// Real HTTP/UI save roundtrip against a disposable text table, never project assets.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-conditions-'));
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

  const open=async()=>{await page.locator('#activities button[data-id="maps"]').click();await page.locator('#search').fill('PalletTown');await page.getByRole('button',{name:'PalletTown',exact:true}).click();await page.getByRole('button',{name:'编辑地图入场脚本',exact:true}).click();};await open();
  const box=()=>page.locator('.related-editor').filter({has:page.locator(':scope > summary',{hasText:'地图剧情绑定'})});const group=()=>box().getByRole('group',{name:'每帧检查',exact:true});
  const source=()=>JSON.parse(fs.readFileSync(path.join(temp,'assets/scripts/map_scripts.json')));const native=source().scripts.PalletTown_OnFrame;
  await group().getByRole('button',{name:'新建替代条件表',exact:true}).click();
  for(let i=1;i<=2;i++){await group().getByRole('button',{name:'添加每帧检查条件',exact:true}).click();await group().getByLabel(`每帧检查 条件 ${i} 条件右值`,{exact:true}).fill(String(41+i));await group().getByLabel(`每帧检查 条件 ${i} 条件右值`,{exact:true}).press('Tab');await group().getByLabel(`每帧检查 条件 ${i} 目标脚本`,{exact:true}).selectOption('StudioFlowTest');}
  await group().getByRole('button',{name:'上移条件',exact:true}).nth(1).click();
  assert.equal(source().maps.PalletTown.on_frame,'PalletTown_OnFrame');await page.reload();await open();assert.equal(await group().getByLabel('每帧检查 条件 1 条件右值',{exact:true}).inputValue(),'43');
  let response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await box().getByRole('button',{name:'保存地图剧情绑定',exact:true}).click();assert.equal((await response).status(),200);
  const label=source().maps.PalletTown.on_frame;assert.deepEqual(source().studio_conditions[label].map(r=>r.value),['43','42']);assert.deepEqual(source().scripts.PalletTown_OnFrame,native);
  await group().getByRole('button',{name:'移除每帧检查条件表',exact:true}).click();response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await box().getByRole('button',{name:'保存地图剧情绑定',exact:true}).click();assert.equal((await response).status(),200);assert.equal(source().maps.PalletTown.on_frame,undefined);assert.equal(source().studio_conditions[label],undefined);
  await group().getByLabel('每帧检查 原作条件表',{exact:true}).selectOption('PalletTown_OnFrame');response=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await box().getByRole('button',{name:'保存地图剧情绑定',exact:true}).click();assert.equal((await response).status(),200);assert.equal(source().maps.PalletTown.on_frame,'PalletTown_OnFrame');assert(!source().studio_bindings.PalletTown.includes('on_frame'));
  assert.deepEqual(errors,[]);console.log('Conditional table create, edit, reorder, refresh recovery, save and remove passed; native script retained.');
 }catch(e){console.error(stderr.slice(-3000));if(browser)console.error((await browser.contexts()[0].pages()[0].locator('body').innerText()).slice(-2000));throw e;}finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
