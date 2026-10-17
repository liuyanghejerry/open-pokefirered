// Uses a fresh browser context: never changes the user's saved review location.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
(async()=>{
 const output=path.resolve(process.env.STUDIO_SMOKE_OUTPUT||'firered/target/studio-live-preview');fs.mkdirSync(output,{recursive:true});
 const browser=await chromium.launch({args:['--use-angle=swiftshader','--enable-unsafe-swiftshader']});
 const context=await browser.newContext({viewport:{width:1440,height:1000}}),page=await context.newPage(),errors=[];
 page.on('pageerror',e=>{errors.push(e.message);console.error('Page error:',e.message);});
 try{
  const base=process.env.STUDIO_BASE_URL||'http://127.0.0.1:8081';
  await page.goto(base+'/studio/');await page.locator('#activities button[data-id="maps"]').waitFor();
  await page.locator('#play').click();assert.equal(await page.locator('#play-mode').inputValue(),'johto');
  const frame=page.frameLocator('#game');await frame.locator('#loading.hidden').waitFor({state:'attached',timeout:120000});
  assert(await frame.locator('#error').evaluate(e=>e.classList.contains('hidden')));
  const checkpoint=()=>frame.locator('body').evaluate(()=>JSON.parse(localStorage.getItem('firered.johto.review.v1')));
  await page.waitForFunction(()=>{const f=document.querySelector('#game');return f?.contentWindow?.localStorage.getItem('firered.johto.review.v1')},{},{timeout:30000});
  const before=await checkpoint();const canvas=frame.locator('canvas');await canvas.focus();
  for(const key of ['ArrowRight','ArrowDown','ArrowLeft','ArrowUp']){
   await page.keyboard.down(key);await page.waitForTimeout(600);await page.keyboard.up(key);await page.waitForTimeout(350);
   const now=await checkpoint();if(now.x!==before.x||now.y!==before.y)break;
  }
  const moved=await checkpoint();assert(moved.x!==before.x||moved.y!==before.y,'keyboard changes the player tile');
  await page.screenshot({path:path.join(output,'editor-play.png')});
  await canvas.screenshot({path:path.join(output,'johto-before-refresh.png')});
  await page.locator('#refresh-play').click();await frame.locator('#loading.hidden').waitFor({state:'attached',timeout:120000});
  await page.waitForTimeout(500);const restored=await checkpoint();assert.deepEqual(restored,moved);
  await frame.locator('canvas').screenshot({path:path.join(output,'johto-restored.png')});
  // Build output itself is tested with make; only completion notification is mocked here.
  await page.locator('#close-play').click();
  await page.route('**/api/editor/build',r=>r.fulfill({json:{running:true}}));
  await page.route('**/api/editor/job',r=>r.fulfill({json:{running:false,phase:'试玩已更新',error:null}}));
  const reloaded=page.waitForEvent('framenavigated',{predicate:f=>f.url().includes('embedded=1')});
  await page.locator('#build').click();await reloaded;
  await frame.locator('#loading.hidden').waitFor({state:'attached',timeout:120000});
  assert.deepEqual(await checkpoint(),moved);
  const title=await context.newPage();title.on('pageerror',e=>errors.push(e.message));await title.goto(base+'/');await title.locator('#loading.hidden').waitFor({state:'attached',timeout:120000});await title.waitForTimeout(5000);
  assert(await title.locator('#error').evaluate(e=>e.classList.contains('hidden')));
  await title.locator('canvas').screenshot({path:path.join(output,'firered-title.png')});
  await title.locator('canvas').focus();await title.keyboard.down('Enter');await title.waitForTimeout(150);await title.keyboard.up('Enter');await title.waitForTimeout(3500);await title.locator('canvas').screenshot({path:path.join(output,'firered-after-start.png')});
  assert.deepEqual(errors,[]);
  const report={passed:true,base,before,moved,restored,errors,scope:'fresh-context editor iframe boot, keyboard movement, refresh checkpoint, FireRed title boot/start; build-completion notification mocked to verify iframe refresh; screenshot review required'};
  fs.writeFileSync(path.join(output,'report.json'),JSON.stringify(report,null,2));console.log(JSON.stringify(report));
 }catch(e){await page.screenshot({path:path.join(output,'failure.png')}).catch(()=>{});fs.writeFileSync(path.join(output,'failure.json'),JSON.stringify({error:String(e),errors},null,2));throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
