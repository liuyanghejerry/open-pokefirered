const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const dir=path.join(require('node:path').dirname(__dirname),'../examples/ai-asset-compose'),c=JSON.parse(fs.readFileSync(path.join(dir,'context.json'))),job=JSON.parse(fs.readFileSync(path.join(dir,'job.json')));
assert.equal(job.running,false);assert(job.proposal);assert(job.plan.operations.every(o=>o.tool==='assets.compose'));
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0,starts=0;
page.on('pageerror',e=>errors.push(e.message));for(const endpoint of ['save-asset','content-save'])await page.route('**/api/studio/'+endpoint,r=>{saves++;return r.abort();});await page.route('**/api/studio/assistant-start',r=>{starts++;return r.abort();});
try{
 const expected=structuredClone(c.value);expected.metatiles[0].tiles[3]={tile:'wood',flip_x:true};expected.metatiles[0].tiles[4]={tile:'wood',flip_y:true};expected.metatiles[0].collision=1;expected.prefabs[0].cells[2]=null;
 await page.goto('http://127.0.0.1:8080/studio/');await page.evaluate(async c=>{const d=await import('/studio/project-draft.js');await d.readPixelDraft(c.id);await d.writePixelDraft(c.id,{value:c.value,revision:c.revision,dirty:true,history:{undo:[],redo:[]},view:{kind:'metatiles',selected:'floor',frame:0}});localStorage.setItem('firered.studio.pixel.active',c.id);},c);
 await page.reload();await page.locator('[data-id="assets"]').click();await page.waitForFunction(()=>!document.querySelector('#pixel-editor').inert);
 await page.locator('#assistant-open').click();await page.locator('#ai-history').click();await page.locator(`.ai-job[data-job-id="${job.id}"]`).getByRole('button',{name:'查看任务结果',exact:true}).click();await page.waitForSelector('.ai-asset-review');
 await page.screenshot({path:path.join(dir,'browser-review.png')});await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用到本机草稿'));await page.locator('#ai-close').click();
 const read=()=>page.evaluate(async id=>(await(await import('/studio/project-draft.js')).readPixelDraft(id,{observe:false})).value,c.id);
 assert.deepEqual(await read(),expected);
 await page.reload();await page.locator('[data-id="assets"]').click();await page.waitForFunction(()=>!document.querySelector('#pixel-editor').inert);assert.deepEqual(await read(),expected);
 await page.locator('#px-undo').click();assert.deepEqual(await read(),c.value);await page.locator('#px-redo').click();assert.deepEqual(await read(),expected);
 await page.screenshot({path:path.join(dir,'browser-result.png')});assert.equal(starts,0);assert.equal(saves,0);assert.deepEqual(errors,[]);
 const result={job:job.id,starts,saves,checks:['real AI history proposal','exact composite edits and unrelated art retained','refresh','undo','redo']};fs.writeFileSync(path.join(dir,'browser-verification.json'),JSON.stringify(result,null,2));console.log(JSON.stringify(result));
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
