const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];page.on('pageerror',e=>errors.push(e.message));try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="ui_scenes"]').click();
 const report=page.locator('.project-check');await page.getByRole('button',{name:'项目检查',exact:true}).click();await report.getByRole('status').filter({hasText:'检查已保存项目'}).waitFor({timeout:60000});
 assert((await report.locator('.project-issue').count())<=50);await page.getByLabel('检查严重程度').selectOption('warning');await page.getByLabel('筛选项目问题').fill('Johto_Dialogue');await page.waitForFunction(()=>document.querySelectorAll('.project-issue').length>0);assert(await report.locator('.project-issue').count()>0);assert((await report.innerText()).includes('需检查引擎处理'));
 await page.getByLabel('筛选项目问题').fill('script_unconverted');
 const unconverted=await report.locator('.project-issue').count();assert(unconverted>0);assert((await report.innerText()).includes('脚本尚未转换为可执行内容'));
 await page.getByLabel('筛选项目问题').fill('FourIsland_IcefallCave_1F_OnFrame');assert((await report.innerText()).includes('warphole'));
 await page.getByLabel('筛选项目问题').fill('Johto_Dialogue');
 await page.screenshot({path:'/tmp/studio-integrity-browser.png'});
 const download=page.waitForEvent('download');await report.getByRole('button',{name:'导出检查报告'}).click();const file=await download;const fs=require('node:fs');const saved=JSON.parse(fs.readFileSync(await file.path(),'utf8'));assert(saved.issues.filter(i=>i.code==='script_unconverted').length===saved.skipped.unconverted_scripts);assert(saved.checked.maps>400);assert(saved.checked.rematches>0);assert((await report.innerText()).includes(`${saved.checked.rematches} 组再战`));assert(saved.limitations.length);assert.equal(saved.includes_draft,false);
 await page.locator('#authoring-kind').selectOption('texts');await page.locator('#authoring-id').fill('Studio_Check_Browser');await page.getByRole('button',{name:'加入草稿',exact:true}).click();assert((await report.getByRole('status').innerText()).includes('草稿已改变'));
 await report.getByRole('button',{name:'重新检查'}).click();await report.getByRole('status').filter({hasText:'包含已加入的内容草稿'}).waitFor({timeout:60000});
 const bad=await page.evaluate(async()=>{const r=await fetch('/api/studio/project-check',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({operations:[{action:'create',table:'scripts',id:'Studio_Bad_Check',value:{runnable:true,gap:null,stmts:{Studio_Bad_Check:[['msgbox',['Missing_Check_Text']]]}}}]})});return r.json();});assert.equal(bad.includes_draft,false);assert.equal(bad.issues[0].code,'draft_invalid');assert(bad.draft_error.includes('文本不存在'));
 await page.locator('#undo').click();assert((await report.getByRole('status').innerText()).includes('草稿已改变'));
 assert.deepEqual(errors,[]);console.log('Project check browser passed: real saved/draft checks, filter, pagination, full export, stale report, invalid draft scope and undo; no save.');
}catch(e){console.error('Page errors:',errors);console.error((await page.locator('.project-check').innerText()).slice(0,1800));await page.screenshot({path:'/tmp/studio-integrity-failure.png'});throw e;}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
