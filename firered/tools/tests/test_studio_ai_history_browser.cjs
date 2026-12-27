// Reuses an explicitly selected persisted real task; never generates or saves content.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
const id=process.env.STUDIO_HISTORY_JOB_ID;if(!id)throw Error('Set STUDIO_HISTORY_JOB_ID to a completed persisted proposal');
(async()=>{const browser=await chromium.launch(),context=await browser.newContext({viewport:{width:1450,height:1000}}),errors=[];let starts=0;
 const other='00000000000000000000000000000001';
 await context.route('**/api/studio/assistant-jobs',async r=>{const response=await r.fetch(),data=await response.json();data.jobs.push({id:other,kind:'codex',created:1,state:'completed',running:false,title:'切换任务测试',phase:'已完成',has_proposal:true,image_count:0});return r.fulfill({json:data});});
 await context.route('**/api/studio/assistant-job?id='+other,r=>r.fulfill({json:{id:other,running:false,phase:'已完成',proposal:{summary:'另一任务预览（测试数据）',drafts:[],images:[],notes:[]}}}));
 await context.route('**/api/studio/assistant-start' ,r=>{starts++;return r.fulfill({status:409,json:{error:'History must never start generation'}});});context.on('page',p=>p.on('pageerror',e=>errors.push(e.message)));
 async function open(page){await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#assistant-open').click();}
 async function history(page){await page.locator('#ai-history').click();await page.locator(`.ai-job[data-job-id="${id}"]`).waitFor();return page.locator(`.ai-job[data-job-id="${id}"]`);}
 async function apply(page){await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用到本机草稿'));assert.equal(await page.locator('.authoring-operation').count(),2);}
 async function undo(page){await page.getByRole('button',{name:'撤销整组应用',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已恢复应用前草稿'));assert.equal(await page.locator('.authoring-operation').count(),0);}
 try{
  let page=await context.newPage();await open(page);assert.equal(await page.evaluate(()=>sessionStorage.getItem('firered.studio.assistant-job.v1')),null);
  let row=await history(page);assert((await row.textContent()).includes('已完成'));await page.screenshot({path:'/tmp/studio-ai-history-list.png'});await row.getByRole('button',{name:'查看任务结果',exact:true}).click();await apply(page);
  await history(page);await page.locator(`.ai-job[data-job-id="${other}"]`).getByRole('button',{name:'查看任务结果',exact:true}).click();await page.getByRole('heading',{name:'另一任务预览（测试数据）',exact:true}).waitFor();row=await history(page);await row.getByRole('button',{name:'查看任务结果',exact:true}).click();await page.getByRole('button',{name:'撤销整组应用',exact:true}).waitFor();await undo(page);
  await page.close();page=await context.newPage();await open(page);assert.equal(await page.evaluate(()=>sessionStorage.getItem('firered.studio.assistant-job.v1')),null,'new tab has no remembered task');row=await history(page);await row.getByRole('button',{name:'查看任务结果',exact:true}).click();await apply(page);await page.screenshot({path:'/tmp/studio-ai-history-restored.png'});await undo(page);
  assert.equal(starts,0);assert.deepEqual(errors,[]);console.log(JSON.stringify({passed:true,id,generated:starts,checks:['real persisted list','same-tab receipt retained','close tab and reopen','restore actual proposal','apply and undo','no save']}));
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
