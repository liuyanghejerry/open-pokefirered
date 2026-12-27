// Real HTTP/UI save roundtrip against a disposable text table, never project assets.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-hidden-browser-'));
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

  await page.locator('#activities button[data-id="maps"]').click();await page.locator('#search').fill('PalletTown');await page.getByRole('button',{name:'PalletTown',exact:true}).click();
  await page.getByRole('button',{name:'新增告示牌 / 踩格事件 / 隐藏道具',exact:true}).click();
  const form=page.locator('#new-map-interaction');await form.getByLabel('事件类型',{exact:true}).selectOption('hidden_item');
  await form.getByLabel('拾取标识',{exact:true}).fill('BROWSER_LOOT');await form.getByLabel('隐藏道具',{exact:true}).selectOption('POTION');
  assert((await form.getByAltText('隐藏道具预览').getAttribute('src')).startsWith('data:image/png'));
  await form.getByLabel('道具数量',{exact:true}).fill('2');await form.getByLabel('事件 X',{exact:true}).fill('4');await form.getByLabel('事件 Y',{exact:true}).fill('11');
  await form.getByLabel('必须站在该格拾取',{exact:true}).check();await form.getByRole('button',{name:'预览新增事件',exact:true}).click();
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
  await page.getByRole('button',{name:'保存这组当前草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('整组已保存'));
  const eventsPath=path.join(temp,'assets/isolated-events.json');let doc=JSON.parse(fs.readFileSync(eventsPath)),event=doc.bg_events.at(-1);assert.equal(event.type,'hidden_item');assert.equal(event.quantity,2);assert.equal(event.underfoot,true);const flag=event.flag;
  await page.locator('#ai-close').click();await page.getByRole('button',{name:/隐藏道具 \(4, 11\)/}).click();
  const related=page.locator('.related-editor').filter({has:page.locator('summary',{hasText:'事件属性'})});
  await related.getByLabel('道具数量',{exact:true}).fill('3');await related.getByLabel('道具数量',{exact:true}).press('Tab');
  let saved=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await related.getByRole('button',{name:'保存事件属性',exact:true}).click();assert.equal((await saved).status(),200);
  doc=JSON.parse(fs.readFileSync(eventsPath));assert.equal(doc.bg_events.at(-1).quantity,3);assert.equal(doc.bg_events.at(-1).flag,flag);
  await related.getByRole('button',{name:'删除此事件',exact:true}).click();await related.getByText('此事件已从草稿移除。保存后生效；可以撤销。关联脚本和对话保留。',{exact:true}).waitFor();
  saved=page.waitForResponse(r=>r.url().includes('/api/studio/save-record')&&r.request().method()==='POST');await related.getByRole('button',{name:'保存事件属性',exact:true}).click();assert.equal((await saved).status(),200);
  doc=JSON.parse(fs.readFileSync(eventsPath));assert(!doc.bg_events.some(e=>e.flag===flag));assert(doc.retired_hidden_flags.includes(flag));
  assert.deepEqual(errors,[]);console.log('Hidden item image preview, create, update and removal browser flow passed.');
 }finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
