const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{const base=process.env.STUDIO_URL||'http://127.0.0.1:8081',out='firered/examples/studio-assistant-history',browser=await chromium.launch(),p=await browser.newPage({viewport:{width:1200,height:900}}),errors=[];p.on('pageerror',e=>errors.push(e.message));
 let release,seen;const gate=new Promise(r=>release=r),started=new Promise(r=>seen=r);
 await p.route('**/api/studio/assistant-start',async route=>{seen();await gate;await route.fulfill({json:{id:'history-ui-test',running:true}});});
 await p.route('**/api/studio/assistant-job?*',route=>route.fulfill({json:{id:'history-ui-test',running:false,error:'Simulated validation failure',phase:'任务未完成',plan:{summary:'Rejected',operations:[],notes:[]},attempts:[]}}));
 try{
  await p.goto(base+'/studio/');await p.locator('#assistant-open').click();await p.locator('#ai-history summary').click();await p.locator('#ai-prompt').fill('A history UI check');await p.locator('#ai-send').click();await started;assert(await p.locator('#ai-clear-history').isDisabled());release();
  await p.waitForFunction(()=>!document.querySelector('#ai-send').disabled);assert(await p.locator('#ai-clear-history').isEnabled());assert.equal(await p.locator('#ai-history-messages article').count(),2);await p.locator('#ai-history-messages').getByText('Codex · 方案未通过校验',{exact:true}).waitFor();
  const first=await p.evaluate(()=>JSON.parse(sessionStorage.getItem('firered.studio.assistant-history.v1')));assert(first.messages[1].content.includes('未应用或保存'));await p.reload();await p.waitForFunction(()=>!document.querySelector('#ai-send').disabled);assert.equal(await p.locator('#ai-history-messages article').count(),2);
  if(!(await p.locator('#assistant-panel').isVisible()))await p.locator('#assistant-open').click();await p.locator('#ai-history summary').click();await p.locator('#ai-clear-history').click();await p.reload();await p.waitForFunction(()=>!document.querySelector('#ai-send').disabled);assert.equal(await p.locator('#ai-history-messages article').count(),0);assert.deepEqual(errors,[]);
  fs.writeFileSync(out+'/ui-report.json',JSON.stringify({passed:true,simulated_job:true,no_real_model_calls:true,in_flight_clear_disabled:true,rejected_proposal_label_and_reload_deduplicated:true,clear_survives_failed_job_recovery:true,errors},null,2));
 }finally{release();await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
