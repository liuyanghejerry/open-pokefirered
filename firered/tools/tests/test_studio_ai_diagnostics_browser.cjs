const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch();const page=await browser.newPage();try{
 await page.goto('http://127.0.0.1:8080/studio/');await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 await page.route('**/api/studio/assistant-start',route=>route.fulfill({json:{id:'diagnostics-browser'}}));let finish=false;
 await page.route('**/api/studio/assistant-job?*',route=>route.fulfill({json:finish?{running:false,phase:'任务未完成',error:'Codex 未完成请求（退出码 1）：workspace routing discovery timed out'}:{running:true,phase:'Codex 正在连接服务',diagnostics:['Reconnecting... (workspace routing discovery timed out)']}}));
 await page.keyboard.press('Control+j');await page.locator('#ai-prompt').fill('诊断显示测试');await page.locator('#ai-send').click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('Reconnecting...'));
 finish=true;await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('退出码 1'));assert.equal(await page.locator('#ai-send').isEnabled(),true);console.log('AI diagnostic UI: live reconnect reason and terminal error displayed; retry enabled (provider mocked).');
 }finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
