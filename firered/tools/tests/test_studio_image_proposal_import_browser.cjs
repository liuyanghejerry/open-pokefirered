// Mock model proposal; actual image validation/storage runs in an isolated directory.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os'),path=require('node:path'),{spawnSync}=require('node:child_process');
(async()=>{
 const root=fs.mkdtempSync(path.join(os.tmpdir(),'studio-image-proposal-')),browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[],imports=[];let saves=0,generations=0;
 const requests=[{name:'园丁行走图',prompt:'Three rows: down, up, left; stand and two steps.',kind:'ow',columns:3,rows:3,frame_width:16,frame_height:32},{name:'苔藓砖',prompt:'Two distinct moss tiles.',kind:'tile',columns:2,rows:1,frame_width:16,frame_height:16}];
 page.on('pageerror',e=>errors.push(e.message));
 await page.route('**/api/studio/assistant-start',r=>r.fulfill({json:{id:'image-proposal-fixture'}}));
 await page.route('**/api/studio/assistant-job?*',r=>r.fulfill({json:{running:false,phase:'方案就绪',proposal:{summary:'制作两项素材',drafts:[],images:requests,notes:[]}}}));
 await page.route('**/api/studio/image-generate',r=>{generations++;return r.abort();});
 await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
 await page.route('**/api/studio/save-asset',r=>{saves++;return r.abort();});
 await page.route('**/api/studio/image-import',async r=>{
  const value=r.request().postDataJSON();imports.push(value);
  const result=spawnSync('python3',['-c',"import sys,json;from pathlib import Path;import studio_images;v=json.load(sys.stdin);print(json.dumps(studio_images.import_draft(Path(sys.argv[1]),v['request'],v['image'])))",root],{input:JSON.stringify(value),encoding:'utf8',env:{...process.env,PYTHONPATH:path.resolve('firered/tools')}});
  if(result.status!==0)return r.fulfill({status:400,json:{error:'无效 PNG'}});
  return r.fulfill({json:JSON.parse(result.stdout)});
 });
 try{
  await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
  await page.locator('#assistant-open').click();await page.locator('#ai-prompt').fill('制作园丁和砖');await page.locator('#ai-send').click();
  const cards=page.locator('.ai-image-request');await cards.nth(1).waitFor();assert.equal(await cards.nth(0).getByRole('button',{name:'按此规格导入草稿',exact:true}).isDisabled(),true);
  const png=await page.evaluate(()=>{const c=document.createElement('canvas');c.width=48;c.height=96;const x=c.getContext('2d');x.fillStyle='#53876e';x.fillRect(5,5,32,80);return c.toDataURL();});
  const file={name:'draft.png',mimeType:'image/png',buffer:Buffer.from(png.split(',')[1],'base64')};
  await cards.nth(0).locator('input').setInputFiles({name:'bad.png',mimeType:'image/png',buffer:Buffer.from('not png')});await cards.nth(0).getByRole('button',{name:'按此规格导入草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('无效 PNG'));assert.equal(fs.existsSync(path.join(root,'assets/editor/image-drafts')),false);
  for(let i=0;i<2;i++){
   await cards.nth(i).locator('input').setInputFiles(file);await cards.nth(i).getByRole('button',{name:'按此规格导入草稿',exact:true}).click();await cards.nth(i).getByRole('status').filter({hasText:'帧规格和描述已保留'}).waitFor();assert.deepEqual(imports.at(-1).request,requests[i]);
  }
  assert.equal(await page.locator('.ai-image').count(),2,'both imported proposal drafts must remain available');
  const dir=path.join(root,'assets/editor/image-drafts'),meta=fs.readdirSync(dir).filter(f=>f.endsWith('.json')).map(f=>JSON.parse(fs.readFileSync(path.join(dir,f),'utf8')));assert.equal(meta.length,2);for(const request of requests){const saved=meta.find(v=>v.name===request.name);for(const k of Object.keys(request))assert.deepEqual(saved[k],request[k]);assert.equal(saved.provider,'upload');assert.equal(saved.status,'draft');}
  await page.locator('#ai-proposal').screenshot({path:'/tmp/studio-image-proposal-cards.png'});
  // Reimport OW as another version; then continue through the real pixel import UI.
  await cards.nth(0).getByRole('button',{name:'按此规格导入草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelectorAll('.ai-image').length===3);const versions=page.locator('.ai-image').filter({has:page.getByRole('heading',{name:'园丁行走图 · 草稿',exact:true})});assert.equal(await versions.count(),2);await page.locator('#ai-images').screenshot({path:'/tmp/studio-image-proposal-batch.png'});await versions.last().getByRole('button',{name:'进入像素编辑器精修',exact:true}).click();await page.locator('#px-import-dialog').waitFor();await page.locator('#px-confirm-import').click();
  const drafts=await page.evaluate(async()=>{const s=await import('/studio/project-draft.js');return (await s.pixelDrafts()).map(d=>d.value);});const asset=drafts.find(d=>d.source_draft);assert(asset);assert.equal(asset.sprites[0].frames.length,9);assert.equal(asset.sprites[0].frames[0].length,16*32);
  assert.equal(saves,0);assert.equal(generations,0);assert.deepEqual(errors,[]);await page.screenshot({path:'/tmp/studio-image-proposal-import.png'});console.log(JSON.stringify({checks:['per-request metadata preserved','invalid PNG rejected without files','two independent image drafts retained together','reimport keeps both original and new versions','OW imports as nine 16x32 frames','no generation or content save'],saves,generations,errors}));
 }finally{await browser.close();fs.rmSync(root,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exit(1);});
