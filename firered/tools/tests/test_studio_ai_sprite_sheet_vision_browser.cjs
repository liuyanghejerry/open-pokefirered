// Restore the real visual-review job without sending another model request.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict'),path=require('node:path');
const id=process.env.STUDIO_VISION_JOB_ID;if(!id)throw Error('Set STUDIO_VISION_JOB_ID');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1000}}),errors=[];let starts=0,saves=0;
page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/assistant-start',r=>{starts++;return r.abort();});for(const endpoint of ['content-save','save-asset'])await page.route('**/api/studio/'+endpoint,r=>{saves++;return r.abort();});
try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.waitForFunction(()=>!document.querySelector('#pixel-editor').inert);
 await page.locator('#px-json-file').setInputFiles(path.resolve(require('node:path').dirname(__dirname),'../examples/ai-sprite-sheet-vision/asset.json'));await page.waitForFunction(()=>document.querySelector('#px-bundle-name').value==='Visual review sample');await page.locator('#px-kind').selectOption('sprites');await page.locator('#px-zoom').selectOption('4');
 const before=await page.evaluate(async()=>JSON.stringify(await(await import('/studio/project-draft.js')).readPixelDraft(document.querySelector('#px-bundles').value)));
 await page.locator('#assistant-open').click();await page.locator('#ai-history').click();await page.locator(`.ai-job[data-job-id="${id}"]`).getByRole('button',{name:'查看任务结果',exact:true}).click();
 await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('本任务附图：studio-visual-review / subject · 第 2 帧 · 64×64'));
 assert.match(await page.locator('#ai-progress').innerText(),/提交时的草稿/);assert.match(await page.locator('#ai-progress').innerText(),/全部 3 帧/);assert.match(await page.locator('#ai-proposal').innerText(),/镜像/);assert.match(await page.locator('#ai-proposal').innerText(),/上移/);assert.match(await page.locator('#ai-proposal').innerText(),/截断/);assert.equal(await page.getByRole('button',{name:'应用整组到草稿',exact:true}).count(),0);
 await page.screenshot({path:'/tmp/studio-ai-sprite-sheet-vision.png'});assert.equal(await page.evaluate(async()=>JSON.stringify(await(await import('/studio/project-draft.js')).readPixelDraft(document.querySelector('#px-bundles').value))),before);
 assert.equal(starts,0);assert.equal(saves,0);assert.deepEqual(errors,[]);console.log(JSON.stringify({job:id,real_job:true,starts,saves,checks:['asset import','real visual review history','selected frame and all three frames attachment manifest','no proposed mutation','unchanged pixel draft']}));
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
