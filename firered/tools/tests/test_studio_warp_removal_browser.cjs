// Real HTTP/UI save roundtrip against a disposable text table, never project assets.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const {spawn}=require('node:child_process');
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const tools=require('node:path').dirname(__dirname),root=path.dirname(tools),temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-warp-removal-'));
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

  const a='Custom_DeleteGateA',b='Custom_DeleteGateB';
  await page.evaluate(async({a,b})=>{
   const api=async(route,body)=>{const r=await fetch('/api/studio/'+route,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});const data=await r.json();if(!r.ok)throw Error(data.error);return data;};
   const op=(tool,target,args)=>({tool,target,args_json:JSON.stringify(args)});
   const operations=[a,b].map(name=>op('map.create',name,{template:'PalletTown',width:12,height:10,fill:0x3001}));
   for(const x of [2,4,6])operations.push(op('warp.connect',a,{destination:b,x,y:4,dest_x:x,dest_y:7}));
   const preview=await api('content-preview',{plan:{operations}});await api('content-save',{drafts:preview.drafts});
  },{a,b});
  await page.reload();await page.locator('#activities button[data-id="maps"]').click();await page.locator('#search').fill(a);await page.getByRole('button',{name:a,exact:true}).click();
  await page.getByRole('button',{name:'编辑出口 (4, 4)',exact:true}).click();await page.getByRole('button',{name:'删除此出口',exact:true}).click();
  await page.getByRole('button',{name:'预览出口删除',exact:true}).click();
  await page.locator('#remove-warp-dialog .hint').filter({hasText:'请指定替代出口'}).waitFor();
  await page.getByLabel('替代出口',{exact:true}).selectOption('2');await page.getByRole('button',{name:'预览出口删除',exact:true}).click();
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
  let layers=JSON.parse(fs.readFileSync(path.join(temp,'assets/editor/map-layouts.json')));assert.equal(JSON.parse(layers.maps[a].events_json).warps.length,3);
  await page.reload();
  await page.getByRole('button',{name:'保存这组当前草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('整组已保存'));
  layers=JSON.parse(fs.readFileSync(path.join(temp,'assets/editor/map-layouts.json')));const left=JSON.parse(layers.maps[a].events_json),right=JSON.parse(layers.maps[b].events_json);
  assert.deepEqual(left.warps.map(w=>w.x),[2,6]);assert.deepEqual(right.warps.map(w=>w.dest_warp_id),[0,1,1]);assert(!('_studio_warp_removal' in left));
  assert.deepEqual(errors,[]);console.log('Warp removal replacement, preview, refresh and grouped HTTP save passed.');
 }finally{if(browser)await browser.close();proc.kill('SIGTERM');await new Promise(r=>proc.exitCode!==null||proc.signalCode?r():proc.once('exit',r));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
