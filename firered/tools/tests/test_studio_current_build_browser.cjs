const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const fs=require('node:fs'),assert=require('node:assert/strict');
(async()=>{
 const out=process.env.STUDIO_SMOKE_OUTPUT||'firered/examples/studio-current-build';fs.mkdirSync(out,{recursive:true});
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM_EXECUTABLE,args:['--mute-audio']});try{
  const page=await browser.newPage({viewport:{width:1440,height:1000}}),errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  const base=process.env.STUDIO_URL||'http://127.0.0.1:8081';
  const externalBuild=process.env.STUDIO_SMOKE_EXTERNAL_BUILD==='1';
  const build=await (await page.request.get(base+'/api/editor/job')).json();assert.equal(build.running,false);assert.equal(build.error,null);if(!externalBuild)assert.equal(build.phase,'试玩已更新');
  await page.goto(base+'/studio/');await page.locator('#play').click();
  const handle=await page.locator('#game').elementHandle();let frame=await handle.contentFrame();
  await frame.waitForFunction(()=>document.querySelector('#fps-counter').textContent.match(/[1-9]/),null,{timeout:60000});
  assert(!frame.url().includes('mode=johto'));await frame.locator('#game-canvas').focus();await page.keyboard.press('Enter');await page.waitForTimeout(3500);
  await page.locator('#refresh-play').click();
  await page.waitForTimeout(300);frame=await handle.contentFrame();await frame.waitForFunction(()=>document.querySelector('#fps-counter').textContent.match(/[1-9]/));
  await page.screenshot({path:out+'/firered-preview.png'});
  await page.locator('#close-play').click();await page.goto(base+'/?mode=firered');await page.waitForFunction(()=>document.querySelector('#fps-counter').textContent.match(/[1-9]/),null,{timeout:60000});await page.waitForTimeout(5000);await page.screenshot({path:out+'/firered-boot.png'});
  assert.deepEqual(errors,[]);fs.writeFileSync(out+'/report.json',JSON.stringify({passed:true,external_build:externalBuild,build,errors,scope:'Fresh browser context. Current local build; editor FireRed iframe boot/start and refresh, standalone FireRed boot and active FPS. No deployment or user saves.'},null,2));console.log('Current build smoke passed.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
