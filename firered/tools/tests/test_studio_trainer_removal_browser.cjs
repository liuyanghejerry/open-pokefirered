// Trainer retirement through the real review/draft/save UI against isolated assets.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-trainer-removal-'));
 fs.mkdirSync(path.join(temp,'assets'));
 fs.symlinkSync(path.join(root,'crates'),path.join(temp,'crates'));
 for(const name of fs.readdirSync(path.join(root,'assets'))){
  const src=path.join(root,'assets',name),dst=path.join(temp,'assets',name);
  if(['text','scripts','editor','encounters.json','trainers.json','pokedex.json','move_anims.json','items.json','item_icons.json','growth.json','tmhm_learnsets.json','pokedex_entries.json','battle_fronts.json','battle_backs.json','dex_footprints.json','pokemon_icons.bin'].includes(name))fs.cpSync(src,dst,{recursive:true});else fs.symlinkSync(src,dst);
 }
 const python=`import sys\nfrom pathlib import Path\nfrom http.server import ThreadingHTTPServer\nimport firered_studio as studio\nimport studio_server as server\nstudio.ROOT=Path(sys.argv[1])\nstudio.save_record('trainers','STUDIO_DELETE_BROWSER',studio.create_trainer('STUDIO_DELETE_BROWSER','YOUNGSTER_BEN',name='Delete Browser'),'new')\nstudio.save_record('trainers','STUDIO_KEEP_BROWSER',studio.create_trainer('STUDIO_KEEP_BROWSER','YOUNGSTER_BEN',name='Keep Browser'),'new')\ns=ThreadingHTTPServer(('127.0.0.1',0),server.Handler)\nprint(s.server_port,flush=True)\ns.serve_forever()`;
 const proc=spawn('python3',['-u','-c',python,temp],{env:{...process.env,PYTHONPATH:tools},stdio:['ignore','pipe','pipe']});
 let stderr='';proc.stderr.on('data',d=>stderr+=d);
 let browser;
 try{
  const port=await new Promise((resolve,reject)=>{proc.stdout.once('data',d=>resolve(Number(String(d).trim())));proc.once('error',reject);proc.once('exit',c=>reject(Error('Server exited '+c+' '+stderr)));});
  browser=await chromium.launch();const page=await browser.newPage(),errors=[];page.on('pageerror',e=>{errors.push(e.message);console.error('pageerror:',e.message);});
  await page.goto(`http://127.0.0.1:${port}/studio/`);

  const name='Delete Browser · STUDIO_DELETE_BROWSER';
  const open=async()=>{await page.locator('#activities button[data-id="trainers"]').click();await page.locator('#search').fill(name);await page.getByRole('button',{name,exact:true}).click();};
  const source=()=>JSON.parse(fs.readFileSync(path.join(temp,'assets/trainers.json')));
  const index=source().findIndex(r=>r.id==='STUDIO_DELETE_BROWSER'),keepIndex=index+1,keep=source()[keepIndex];
  await open();const before=source()[index];
  await page.locator('#remove-record').click();await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#form').textContent.includes('此记录待删除'));
  assert.deepEqual(source()[index],before);
  await page.getByRole('button',{name:'撤销整组应用',exact:true}).click();
  await page.waitForFunction(()=>!document.querySelector('#form').textContent.includes('此记录待删除'));
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();
  await page.reload();await open();
  await page.waitForFunction(()=>document.querySelector('#form').textContent.includes('此记录待删除'));
  assert.deepEqual(source()[index],before);
  if(!await page.locator('#assistant-panel').isVisible())await page.locator('#assistant-open').click();
  await page.getByRole('button',{name:'保存这组当前草稿',exact:true}).click();
  await page.waitForFunction(()=>document.body.textContent.includes('整组已保存'));
  assert.equal(source()[index].studio_retired,true);assert.deepEqual(source()[keepIndex],keep);
  const records=await (await page.request.get(`http://127.0.0.1:${port}/api/studio/records?table=trainers`)).json();
  assert.ok(!records.some(r=>r.id===String(index)));assert.ok(records.some(r=>r.id===String(keepIndex)&&r.label.includes('STUDIO_KEEP_BROWSER')));
  await page.locator('#search').fill(name);assert.equal(await page.getByRole('button',{name,exact:true}).count(),0);
  await page.locator('#search').fill('STUDIO_KEEP_BROWSER');await page.getByRole('button',{name:'Keep Browser · STUDIO_KEEP_BROWSER',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#form').textContent.includes('资源预览'));
  if(process.env.STUDIO_SCREENSHOT)await page.screenshot({path:process.env.STUDIO_SCREENSHOT,fullPage:true});
  assert.deepEqual(errors,[]);console.log('Trainer retirement preview, group undo, refreshed tombstone recovery and isolated save passed.');
 }catch(e){console.error(stderr);if(browser)console.error(await browser.contexts()[0].pages()[0].locator('body').innerText());throw e;}finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
