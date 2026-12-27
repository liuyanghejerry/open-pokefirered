// Restore one completed real model proposal; no new generation or formal saves.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{const dir=process.env.STUDIO_MAZE_EVIDENCE_DIR||'firered/examples/ai-maze',job=JSON.parse(fs.readFileSync(dir+'/job.json')),request=JSON.parse(fs.readFileSync(dir+'/request.json'));assert.equal(job.exit_code,0);assert.equal(job.plan.operations[0].tool,process.env.STUDIO_EXPECTED_MAP_TOOL||'map.maze');
 const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1000}}),errors=[];let saves=0,starts=0;
 page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/assistant-start',r=>{starts++;return r.abort();});await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
 try{await page.goto('http://127.0.0.1:8080/studio/');await page.evaluate(async d=>{await(await import('/studio/project-draft.js')).writeProjectDraft({value:d.value,revision:d.revision});},request.context.drafts[0]);await page.reload();
 await page.locator('#assistant-open').click();await page.locator('#ai-history').click();await page.locator(`.ai-job[data-job-id="${job.id}"]`).getByRole('button',{name:'查看任务结果',exact:true}).click();await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
 const read=()=>page.evaluate(async()=>(await(await import('/studio/project-draft.js')).readProjectDraft({observe:false})).value);
 assert.deepEqual(await read(),job.proposal.drafts[0].value);await page.screenshot({path:dir+'/review.png'});
 await page.getByRole('button',{name:'撤销整组应用',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已恢复应用前草稿'));assert.deepEqual(await read(),request.context.drafts[0].value);
 await page.reload();assert.deepEqual(await read(),request.context.drafts[0].value);assert.deepEqual(errors,[]);assert.equal(saves,0);assert.equal(starts,0);
 const report={job:job.id,checks:['real model map proposal','shared preview passed','apply preserves pending creation','undo restores exact prior draft','reload retains prior draft'],saves,starts,errors};fs.writeFileSync(dir+'/browser-results.json',JSON.stringify(report,null,2));console.log(report);
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
