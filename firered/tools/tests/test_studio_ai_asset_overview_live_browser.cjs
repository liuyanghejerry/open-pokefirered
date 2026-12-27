// Restore the real visual-review job without sending another model request.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict'),path=require('node:path');
const id=process.env.STUDIO_VISION_JOB_ID;if(!id)throw Error('Set STUDIO_VISION_JOB_ID');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1000}}),errors=[];let starts=0,saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/assistant-start',r=>{starts++;return r.abort();});for(const endpoint of ['content-save','save-asset'])await page.route('**/api/studio/'+endpoint,r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.waitForFunction(()=>!document.querySelector('#pixel-editor').inert);
 await page.locator('#px-json-file').setInputFiles(path.resolve(require('node:path').dirname(__dirname),'../examples/ai-asset-overview-live/asset.json'));await page.waitForFunction(()=>document.querySelector('#px-bundle-name').value==='Overview review sample');await page.locator('#px-kind').selectOption('prefabs');await page.locator('#px-zoom').selectOption('4');
 const before=await page.evaluate(async()=>JSON.stringify(await(await import('/studio/project-draft.js')).readPixelDraft(document.querySelector('#px-bundles').value)));
 await page.locator('#assistant-open').click();await page.locator('#ai-history').click();await page.locator(`.ai-job[data-job-id="${id}"]`).getByRole('button',{name:'查看任务结果',exact:true}).click();
 await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('prefabs 总览 2 项'));
 for(const label of ['tiles 总览 64 项','metatiles 总览 16 项','prefabs 总览 2 项','sprites 总览 1 项'])assert((await page.locator('#ai-progress').innerText()).includes(label));assert.match(await page.locator('#ai-proposal').innerText(),/绿色|鸟/);assert.equal(await page.getByRole('button',{name:'应用整组到草稿',exact:true}).count(),0);
 await page.screenshot({path:'/tmp/studio-ai-asset-overview-live.png'});assert.equal(await page.evaluate(async()=>JSON.stringify(await(await import('/studio/project-draft.js')).readPixelDraft(document.querySelector('#px-bundles').value))),before);
 assert.equal(starts,0);assert.equal(saves,0);assert.deepEqual(errors,[]);console.log(JSON.stringify({job:id,real_job:true,starts,saves,checks:['asset import','real visual review history','four overview groups and exact item counts','no proposed mutation','unchanged pixel draft']}));
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
