const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict'),path=require('node:path');
const expected=Number(process.env.STUDIO_PACKAGE_COUNT||23),packagePath=process.env.STUDIO_PACKAGE_PATH||path.resolve(require('node:path').dirname(__dirname),'../examples/spring-garden/chapter.firered.json');
(async()=>{
 const browser=await chromium.launch();
 const page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];
 let saves=0;
 page.on('pageerror',e=>errors.push(e.message));
 await page.route('**/api/studio/**',async route=>{
  if(/save/.test(new URL(route.request().url()).pathname)){
   saves++;return route.abort();
  }
  return route.continue();
 });
 try{
  await page.goto('http://127.0.0.1:8080/studio/');
  await page.locator('[data-id="ui_scenes"]').click();
  await page.waitForFunction(()=>!document.querySelector('#content-authoring').inert);
  const input=page.getByLabel('导入内容包文件',{exact:true});
  await input.setInputFiles(packagePath);
  const panel=page.locator('.content-package-review');
  await page.waitForFunction(()=>{
   const b=document.querySelector('.content-package-review button');return b&&!b.disabled;
  },null,{timeout:120000});
  assert.equal(await page.locator('.authoring-operation').count(),0);
  await page.screenshot({path:'/tmp/studio-spring-package-import.png'});
  await panel.getByRole('button',{name:'加入整组草稿'}).click();
  await page.waitForFunction(n=>document.querySelectorAll('.authoring-operation').length===n,expected);
  await page.locator('#undo').click();
  await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===0);
  await page.locator('#redo').click();
  await page.waitForFunction(n=>document.querySelectorAll('.authoring-operation').length===n,expected);
  await page.reload();
  await page.locator('[data-id="ui_scenes"]').click();
  await page.waitForFunction(()=>!document.querySelector('#content-authoring').inert);
  await page.waitForFunction(n=>document.querySelectorAll('.authoring-operation').length===n,expected);
  assert.match(await page.locator('#content-authoring').innerText(),/AUDIO_SPRING_GARDEN_THEME/);
  assert.match(await page.locator('#content-authoring').innerText(),/AUDIO_SPRING_FINCH_CALL/);
  await page.screenshot({path:'/tmp/studio-spring-package-draft.png'});
  if(process.env.STUDIO_PACKAGE_UI==='1'){
   await page.locator('#authoring-kind').selectOption('interfaces');await page.getByLabel('已有自定义界面',{exact:true}).selectOption('STUDIO_UI_SPRING_QUEST');await page.getByRole('button',{name:'载入界面',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#authoring-action').value==='put');
   assert.equal(await page.getByLabel('列表可见行数',{exact:true}).inputValue(),'3');assert.equal(await page.getByLabel('按钮说明（每行16像素，手动换行）',{exact:true}).inputValue(),'Battle the garden keeper.\nReward: two Spring Tonics.');
   const canvas=page.getByLabel('自定义界面画布',{exact:true});await canvas.focus();await canvas.press('a');assert.match(await page.locator('#content-authoring').innerText(),/预览返回值：1/);
   await page.getByLabel('预览：标记已设置',{exact:true}).check();await canvas.focus();await canvas.press('a');assert.match(await page.locator('#content-authoring').innerText(),/预览返回值：2/);await canvas.press('ArrowDown');await canvas.press('a');assert.match(await page.locator('#content-authoring').innerText(),/预览返回值：0/);
   await page.screenshot({path:'/tmp/studio-spring-ui-editor.png'});
  }
  // Undo/redo survives reload even when undo produces an empty draft.
  await page.locator('#undo').click();
  await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===0);
  await page.reload();
  await page.locator('[data-id="ui_scenes"]').click();
  await page.waitForFunction(()=>!document.querySelector('#content-authoring').inert);
  await page.locator('#redo').click();
  await page.waitForFunction(n=>document.querySelectorAll('.authoring-operation').length===n,expected);
  await page.locator('#undo').click();
  await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===0);
  assert.equal(saves,0);assert.deepEqual(errors,[]);
  console.log(`Spring package: real import validation, ${expected} operations, refresh recovery, whole-batch undo; no save requests or page errors.`);
 }catch(error){
  await page.screenshot({path:'/tmp/studio-spring-package-failure.png'});
  console.error(await page.locator('.content-package-review').allTextContents());throw error;
 }finally{await browser.close();}
})().catch(error=>{console.error(error);process.exit(1);});
