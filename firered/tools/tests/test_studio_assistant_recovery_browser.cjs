// Exercise the real assistant UI with deterministic transport failures; no model calls.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
(async()=>{
 const browser=await chromium.launch();
 try{
  const page=await browser.newPage(),errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  await page.route('http://studio.test/**',route=>{const file=new URL(route.request().url()).pathname;return route.fulfill(file.endsWith('.js')?{contentType:'text/javascript',body:fs.readFileSync(path.join(require('node:path').dirname(__dirname),'../crates/firered-web/web/studio',path.basename(file)),'utf8')}:{contentType:'text/html',body:'<!doctype html><body></body>'});});
  async function mount(){
   await page.evaluate(async()=>{
    window.calls=[];window.failures=0;window.terminal=false;window.missing=false;window.cancelled=false;window.applied=0;
    const {createAssistant}=await import('/assistant.js');
    const ui=createAssistant({
     api:async(url,body)=>{
      calls.push({url,body});
      if(url==='assistant-status')return {codex:true,imagegen:false};
      if(url==='assistant-start')return {id:'stable-job'};
      if(url==='assistant-cancel'){cancelled=true;terminal=true;return {};}
      if(url.startsWith('assistant-job?')){
       if(missing)throw Error('未知助手任务');
       if(failures-->0)throw Error('Failed to fetch');
       return terminal?{running:false,phase:cancelled?'已停止':'方案就绪',...(cancelled?{}:{proposal:{summary:'恢复的方案',drafts:[],notes:[],images:[]}})}:{running:true,phase:'任务继续执行'};
      }
      throw Error('Unexpected API '+url);
     },context:async()=>({}),apply:async()=>{applied++;},undo:async()=>{},save:async()=>{},openTarget:async()=>{},importImage:async()=>{},message:()=>{}
    });ui.toggle();
   });
  }
  await page.goto('http://studio.test/');await mount();
  await page.evaluate(()=>{failures=1;});
  await page.locator('#ai-prompt').fill('编辑当前内容');await page.locator('#ai-send').click();
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('继续查询同一任务'));
  assert.equal(await page.locator('#ai-send').isDisabled(),true);
  assert.equal(await page.evaluate(()=>sessionStorage.getItem('firered.studio.assistant-job.v1')),'stable-job');
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent==='任务继续执行');
  assert.equal(await page.evaluate(()=>calls.filter(c=>c.url==='assistant-start').length),1);
  assert(await page.evaluate(()=>calls.filter(c=>c.url.startsWith('assistant-job?')).every(c=>c.url.endsWith('stable-job'))));
  // Refresh while running reconnects without submitting another model request.
  await page.reload();await mount();
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent==='任务继续执行');
  assert.equal(await page.evaluate(()=>calls.filter(c=>c.url==='assistant-start').length),0);
  await page.evaluate(()=>{terminal=true;});
  await page.getByRole('heading',{name:'恢复的方案'}).waitFor();
  assert.equal(await page.locator('#ai-send').isDisabled(),false);
  assert.equal(await page.evaluate(()=>applied),0);
  // Explicit cancellation polls the original task through its terminal state.
  await page.evaluate(()=>{terminal=false;});
  await page.locator('#ai-prompt').fill('下一项编辑');await page.locator('#ai-send').click();
  await page.locator('#ai-stop').click();
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent==='已停止');
  assert.equal(await page.evaluate(()=>calls.find(c=>c.url==='assistant-cancel').body.id),'stable-job');
  // An authoritative missing-job response clears only the task handle.
  await page.evaluate(()=>sessionStorage.setItem('editor-test-draft','keep'));
  await page.reload();
  // Block the initial query briefly so missing can be set before its next attempt.
  await mount();await page.evaluate(()=>{missing=true;});
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('原助手任务已不可用'));
  assert.equal(await page.evaluate(()=>sessionStorage.getItem('firered.studio.assistant-job.v1')),null);
  assert.equal(await page.evaluate(()=>sessionStorage.getItem('editor-test-draft')),'keep');
  assert.equal(await page.locator('#ai-send').isDisabled(),false);
  assert.deepEqual(errors,[]);
  console.log('Assistant recovery passed: transient failure, same-job retry, refresh, proposal without auto-apply, cancellation, missing handle. Transport mocked; no content/model writes.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
