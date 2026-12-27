// Replays the exact real Codex proposal; validation and draft storage are real.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const fixture=n=>JSON.parse(fs.readFileSync(path.join(require('node:path').dirname(__dirname),'fixtures',n),'utf8'));
(async()=>{const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1450,height:1000}}),errors=[];page.on('pageerror',e=>errors.push(e.message));let writes=0,job={running:true};
try{
 await page.route('**/api/studio/content-save',async r=>{writes++;await r.abort();});
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="maps"].active').waitFor();
 const context=fixture('studio-spring-content-ai-context.json'),initial=context.drafts[0];
 await page.evaluate(d=>localStorage.setItem('firered.studio.draft.v1.project.content',JSON.stringify({value:d.value,revision:d.revision})),initial);
 await page.reload();await page.locator('[data-id="maps"].active').waitFor();await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('.authoring-operation').first().waitFor();
 await page.route('**/api/studio/assistant-start',async route=>{
  const body=route.request().postDataJSON();
  const work=(async()=>{try{const response=await page.request.post('http://127.0.0.1:8080/api/studio/content-preview',{data:{plan:fixture('studio-spring-content-ai-plan.json'),context:body.context},timeout:120000});assert(response.ok(),await response.text());job={running:false,proposal:await response.json()};}catch(e){errors.push(e.message);job={running:false,error:e.message};}})();
  await route.fulfill({json:{id:'replay-spring-content'}});
 });
 await page.route('**/api/studio/assistant-job?*',r=>r.fulfill({json:job}));
 await page.locator('#assistant-open').click();await page.locator('#ai-prompt').fill('回放真实春泉内容提案');await page.locator('#ai-send').click();
 await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click({timeout:120000});await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
 const read=()=>page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.draft.v1.project.content')).value);
 const applied=await read();assert.equal(applied.operations.length,19);
 assert.equal(applied.operations.find(o=>o.table==='trainers').value.party[0].species,'STUDIO_SPRING_FINCH');
 assert(applied.operations.some(o=>o.table==='items'&&o.id==='STUDIO_SPRING_TONIC'));
 await page.screenshot({path:'/tmp/studio-spring-content-browser.png'});
 await page.getByRole('button',{name:'撤销整组应用',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已恢复'));
 assert.deepEqual(await read(),initial.value);assert.equal(writes,0);assert.deepEqual(errors,[]);
 console.log('Real Codex proposal replay: projected references, real validation, 19 operations applied and exact undo passed; no new model request or game content saved.');
}catch(e){console.error('Replay state',job,errors,await page.locator('#ai-progress').textContent());await page.screenshot({path:'/tmp/studio-spring-content-browser-failure.png'});throw e;}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
