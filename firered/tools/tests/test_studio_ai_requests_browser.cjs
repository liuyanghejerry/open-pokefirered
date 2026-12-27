// Real HTTP/storage/idempotency; provider workers are isolated fakes, no model calls.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
const {spawn}=require('node:child_process');
const fs=require('node:fs');const os=require('node:os');const path=require('node:path');
(async()=>{
 const temp=fs.mkdtempSync(path.join(os.tmpdir(),'studio-ai-requests-'));
 const code=`import sys,json,threading
from pathlib import Path
from http.server import ThreadingHTTPServer
from unittest.mock import patch
import studio_assistant as a
import studio_server as server
root=Path(sys.argv[1]);a.job_store.directory=lambda:root/'jobs'
def run(id,*args):
 with (root/'calls').open('a') as f:f.write('codex\\n')
 a.update_job(id,running=False,phase='方案已就绪',proposal=dict(summary='响应丢失恢复测试',drafts=[],notes=[],images=[dict(name='测试图',prompt='draw',kind='reference',columns=1,rows=1,frame_width=16,frame_height=16)]))
def generate(*args):
 with (root/'calls').open('a') as f:f.write('imagegen\\n')
 return dict(id='fake',name='测试图片草稿',columns=1,rows=1,model='isolated-fake',image='data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+jN1sAAAAASUVORK5CYII=')
a.run=run;a.shutil.which=lambda _: '/fake/codex';a.studio_images.configured=lambda:True;a.studio_images.generate=generate
http=ThreadingHTTPServer(('127.0.0.1',0),server.Handler);print(http.server_port,flush=True);http.serve_forever()
`;
 const server=spawn('python3',['-u','-c',code,temp],{env:{...process.env,PYTHONPATH:require('node:path').dirname(__dirname)},stdio:['ignore','pipe','pipe']});
 let errorsLog='';server.stderr.on('data',d=>errorsLog+=d);
 let browser;
 try{
  const port=await new Promise((resolve,reject)=>{server.stdout.once('data',d=>resolve(Number(String(d).trim())));server.once('exit',()=>reject(Error(errorsLog)));});
  browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1300,height:950}});const errors=[];page.on('pageerror',e=>errors.push(e.message));
  const requests=[];let drop=true,imageDrop=true;
  await page.route('**/api/studio/assistant-start',async r=>{requests.push(r.request().postDataJSON());const response=await r.fetch();if(drop)return r.abort('failed');return r.fulfill({response});});
  await page.route('**/api/studio/image-generate',async r=>{requests.push(r.request().postDataJSON());const response=await r.fetch();if(imageDrop)return r.abort('failed');return r.fulfill({response});});
  await page.goto(`http://127.0.0.1:${port}/studio/`);await page.locator('#assistant-open').click();await page.locator('#ai-prompt').fill('original request');await page.locator('#ai-send').click();
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('不会重复调用模型'));
  assert(await page.locator('#ai-send').isDisabled());assert.equal(fs.readFileSync(path.join(temp,'calls'),'utf8'),'codex\n');
  // Editing the text while disconnected must not mutate the persisted request.
  await page.locator('#ai-prompt').fill('changed while disconnected');drop=false;await page.reload();await page.locator('#assistant-open').click();
  await page.waitForFunction(()=>document.querySelector('#ai-proposal').textContent.includes('响应丢失恢复测试'));
  assert.equal(await page.locator('#ai-prompt').inputValue(),'original request');assert(requests.length>=2);assert.deepEqual(requests[0],requests[1]);assert.match(requests[0].request_id,/^[0-9a-f]{32}$/);
  assert.equal(fs.readFileSync(path.join(temp,'calls'),'utf8'),'codex\n');
  await page.getByRole('button',{name:'用 ImageGen 生成这些草稿'}).click();
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('不会重复调用模型'));
  imageDrop=false;await page.reload();await page.locator('#assistant-open').click();
  await page.waitForFunction(()=>document.querySelector('#ai-images').textContent.includes('测试图片草稿'));
  assert.equal(fs.readFileSync(path.join(temp,'calls'),'utf8'),'codex\nimagegen\n');
  const imageRequests=requests.filter(r=>r.requests);assert(imageRequests.length>=2);assert.deepEqual(imageRequests[0],imageRequests[1]);
  assert.equal(await page.evaluate(()=>sessionStorage.getItem('firered.studio.assistant-request.v1')),null);
  // A definite validation rejection ends recovery and permits a new explicit task.
  await page.unroute('**/api/studio/assistant-start');
  await page.route('**/api/studio/assistant-start',r=>r.fulfill({status:400,json:{error:'测试校验拒绝'}}));
  await page.locator('#ai-prompt').fill('invalid test request');await page.locator('#ai-send').click();
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('测试校验拒绝'));
  assert(await page.locator('#ai-send').isEnabled());assert.equal(await page.evaluate(()=>sessionStorage.getItem('firered.studio.assistant-request.v1')),null);
  assert.equal(fs.readFileSync(path.join(temp,'calls'),'utf8'),'codex\nimagegen\n');
  assert.deepEqual(errors,[]);await page.screenshot({path:'/tmp/studio-ai-requests.png'});
  console.log('Real HTTP lost-response + reload: stable original Codex/ImageGen requests; one worker each, no model calls or project changes.');
 }finally{if(browser)await browser.close();server.kill('SIGTERM');await new Promise(resolve=>server.exitCode!==null?resolve():server.once('exit',resolve));fs.rmSync(temp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exit(1)});
