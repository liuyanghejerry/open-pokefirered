const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{const browser=await chromium.launch(),errors=[];try{
const page=await browser.newPage({viewport:{width:1200,height:900}});page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/assets',r=>r.fulfill({json:{tilesets:[]}}));
let release,started;const hold=new Promise(r=>release=r),requested=new Promise(r=>started=r);
await page.route('**/api/studio/art-source-preview?*',async r=>{if(new URL(r.request().url()).searchParams.get('family')==='title'&&new URL(r.request().url()).searchParams.get('slot')==='logo'){started();await hold;}await r.continue();});
await page.goto((process.env.STUDIO_URL||'http://127.0.0.1:8081')+'/studio/');await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.locator('#px-native-open').click();await page.waitForFunction(()=>!document.querySelector('#px-native-copy').disabled);
await page.getByRole('tab',{name:'标题图层',exact:true}).click();await page.locator('#px-native-list').selectOption('title:logo');await requested;
await page.locator('#px-native-list').selectOption('title:field');await page.waitForFunction(()=>!document.querySelector('#px-native-copy').disabled);const image=await page.locator('#px-native-preview').getAttribute('src');
const done=page.waitForResponse(r=>r.url().includes('art-source-preview')&&new URL(r.url()).searchParams.get('slot')==='logo');release();await done;await page.waitForTimeout(100);
assert.equal(await page.locator('#px-native-list').inputValue(),'title:field');assert.equal(await page.locator('#px-native-preview').getAttribute('src'),image,'late preview cannot overwrite the newer selection');
await page.setViewportSize({width:480,height:800});const layout=await page.locator('#px-native-body').evaluate(b=>({columns:getComputedStyle(b).gridTemplateColumns.split(' ').length,overflow:b.scrollWidth>b.clientWidth+1}));assert.equal(layout.columns,1);assert.equal(layout.overflow,false);
const out='firered/examples/studio-art-sources/browser';fs.mkdirSync(out,{recursive:true});await page.screenshot({path:out+'/narrow.png'});assert.deepEqual(errors,[]);fs.writeFileSync(out+'/race-report.json',JSON.stringify({passed:true,errors,scope:'Deliberately delayed Logo response cannot replace newer background preview; narrow 480px modal switches to one column without horizontal overflow.'},null,2));console.log('Art source preview race/responsive passed.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
