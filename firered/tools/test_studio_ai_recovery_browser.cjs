const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1300,height:950}});
 let starts=0,polls=0,offline=false,finished=false,missing=false,interrupted=false;
 const ids=[],errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.route('**/api/studio/assistant-start',r=>{starts++;return r.fulfill({json:{id:'recovery-job'}});});
 await page.route('**/api/studio/assistant-job?*',r=>{
  polls++;ids.push(new URL(r.request().url()).searchParams.get('id'));
  if(offline)return r.abort('failed');
  if(missing)return r.fulfill({status:404,json:{code:'assistant_job_missing',error:'助手任务已不存在，服务可能已重启；已应用的内容草稿仍保留。'}});
  if(interrupted)return r.fulfill({json:{running:false,interrupted:true,error:'原服务已退出，未完成任务已中断；系统不会重复生成。'}});
  return r.fulfill({json:finished?{running:false,phase:'方案已就绪',proposal:{summary:'恢复的真实任务句柄（测试数据）',drafts:[],notes:['已恢复结果'],images:[]}}:{running:true,phase:'正在生成内容'}});
 });
 try{
  await page.goto('http://127.0.0.1:8080/studio/');
  await page.locator('#assistant-open').click();await page.locator('#ai-prompt').fill('任务刷新恢复测试');
  await page.locator('#ai-send').click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('正在生成'));
  offline=true;
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('不会重复生成'));
  assert(await page.locator('#ai-send').isDisabled());
  assert.equal(starts,1);
  offline=false;await page.reload();await page.locator('#assistant-open').click();
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('正在生成'));
  assert.equal(await page.locator('#ai-prompt').inputValue(),'任务刷新恢复测试');
  assert.equal(starts,1);
  finished=true;await page.waitForFunction(()=>document.querySelector('#ai-proposal').textContent.includes('已恢复结果'));
  await page.reload();await page.locator('#assistant-open').click();
  await page.waitForFunction(()=>document.querySelector('#ai-proposal').textContent.includes('已恢复结果'));
  assert.equal(starts,1);assert(ids.every(id=>id==='recovery-job'));
  await page.screenshot({path:'/tmp/studio-ai-recovery.png'});
  missing=true;await page.reload();await page.locator('#assistant-open').click();
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('任务已不存在'));
  assert.equal(await page.evaluate(()=>sessionStorage.getItem('firered.studio.assistant-job.v1')),null);
  assert(await page.locator('#ai-send').isEnabled());
  const before=polls;await page.waitForTimeout(2500);assert.equal(polls,before);
  missing=false;finished=false;interrupted=true;await page.locator('#ai-send').click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('任务已中断'));assert.equal(starts,2);assert.equal(await page.evaluate(()=>sessionStorage.getItem('firered.studio.assistant-job.v1')),null);assert(await page.locator('#ai-send').isEnabled());await page.waitForTimeout(1500);assert.equal(starts,2);
  assert.deepEqual(errors,[]);
  console.log('AI recovery: transient failure retains handle, refresh resumes polling, completed result restored, missing handle terminates, no duplicate start (provider mocked).');
 }catch(e){await page.screenshot({path:'/tmp/studio-ai-recovery-failure.png'});throw e;}
 finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
