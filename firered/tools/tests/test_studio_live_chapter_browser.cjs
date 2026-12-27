// Explicit real-provider chapter proposal generation/application; never saves content.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const fs=require('node:fs');
const path=require('node:path');
const assert=require('node:assert/strict');
if(process.env.STUDIO_LIVE_CODEX!=='1')throw Error('Set STUDIO_LIVE_CODEX=1 for a real provider request');
const prompt=fs.readFileSync(process.env.STUDIO_CHAPTER_PROMPT,'utf8');
const output=process.env.STUDIO_CHAPTER_OUTPUT;
if(!output)throw Error('Set STUDIO_CHAPTER_OUTPUT to a new output directory');
fs.mkdirSync(output,{recursive:false});
(async()=>{
 const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1450,height:1000}});
 const errors=[],writes=[];page.on('pageerror',e=>errors.push(e.message));
 let jobId=process.env.STUDIO_CHAPTER_RESTORE_ID,result=null;
 await page.route('**/api/studio/**',async route=>{
  const url=new URL(route.request().url());
  if(route.request().method()==='POST' && /save/.test(url.pathname)){writes.push(url.pathname);await route.abort();return;}
  await route.continue();
 });
 page.on('response',async response=>{
  if(response.url().includes('/api/studio/assistant-job?')){
   try{const value=await response.json();if(!value.running){result=value;fs.writeFileSync(path.join(output,'job.json'),JSON.stringify(value,null,2));}}catch{}
  }
 });
 try{
  await page.goto('http://127.0.0.1:8080/studio/');
  await page.locator('[data-id="project"]').click();
  await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
  await page.locator('#assistant-open').click();
  await page.locator('#ai-prompt').fill(prompt);
  if(jobId){await page.evaluate(id=>sessionStorage.setItem('firered.studio.assistant-job.v1',JSON.stringify({id,prompt:'恢复章节提案验收',history:[]})),jobId);}
  else{
   const response=page.waitForResponse(r=>r.url().endsWith('/api/studio/assistant-start'));
   await page.locator('#ai-send').click();jobId=(await (await response).json()).id;
  }
  fs.writeFileSync(path.join(output,'job-id.json'),JSON.stringify({id:jobId}));
  await page.reload();await page.locator('[data-id="project"]').click();
  await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
  await page.locator('#assistant-open').click();
  await page.waitForFunction(()=>!document.querySelector('#ai-send').disabled,null,{timeout:920000});
  assert(result?.proposal,JSON.stringify(result?.error||'No real proposal'));assert.equal(result.id,jobId);assert.equal(result.exit_code,0);
  const ops=result.proposal.drafts.find(d=>d.table==='project')?.value.operations;
  assert(ops?.length>0);assert(ops.some(o=>o.table==='maps'&&o.action==='create'));
  assert(ops.some(o=>o.table==='events'));assert(ops.some(o=>o.table==='scripts'&&o.action==='create'));
  fs.writeFileSync(path.join(output,'plan.json'),JSON.stringify(result.plan,null,2));
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();
  await page.waitForFunction(n=>document.querySelectorAll('.authoring-operation').length===n,ops.length);
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用到本机草稿'));
  await page.screenshot({path:path.join(output,'applied.png')});
  await page.getByRole('button',{name:'撤销整组应用',exact:true}).click();
  await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===0);
  assert.deepEqual(errors,[]);assert.deepEqual(writes,[],'Chapter acceptance must not save user content');
  console.log(JSON.stringify({passed:true,jobId,operations:ops.map(o=>({table:o.table,id:o.id})),usage:result.usage}));
 }catch(e){await page.screenshot({path:path.join(output,'failure.png')});throw e;}
 finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
