const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{const browser=await chromium.launch();try{
 const page=await browser.newPage({viewport:{width:1440,height:1000}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.goto((process.env.STUDIO_URL||'http://127.0.0.1:8081')+'/studio/');
 await page.getByRole('button',{name:'招式',exact:true}).click();await page.getByRole('button',{name:'TACKLE',exact:true}).click();
 await page.locator('#form').getByLabel('招式效果',{exact:true}).evaluate(e=>{e.add(new Option('EFFECT_STUDIO_STAT','EFFECT_STUDIO_STAT'));e.value='EFFECT_STUDIO_STAT';e.dispatchEvent(new Event('change',{bubbles:true}));});
 const form=page.locator('#form');assert.equal(await form.getByLabel('招式效果',{exact:true}).inputValue(),'EFFECT_STUDIO_STAT');
 await form.getByLabel('变化能力',{exact:true}).selectOption('sp_def');await form.getByLabel('变化等级',{exact:true}).selectOption('3');
 await form.getByLabel('能力变化目标',{exact:true}).selectOption('8');assert.equal(await form.getByLabel('变化等级',{exact:true}).inputValue(),'-3');assert.equal(await form.getByLabel('威力',{exact:true}).isDisabled(),true);
 await page.locator('#undo').click();assert.equal(await form.getByLabel('能力变化目标',{exact:true}).inputValue(),'16');assert.equal(await form.getByLabel('变化等级',{exact:true}).inputValue(),'3');
 await page.locator('#redo').click();assert.equal(await form.getByLabel('能力变化目标',{exact:true}).inputValue(),'8');
 fs.mkdirSync('firered/examples/studio-move-stat',{recursive:true});await page.screenshot({path:'firered/examples/studio-move-stat/editor.png'});
 await form.getByLabel('招式效果',{exact:true}).selectOption('EFFECT_HIT');assert.equal(await form.getByLabel('变化能力',{exact:true}).count(),0);assert.equal(await form.getByLabel('威力',{exact:true}).isDisabled(),false);
 await page.getByRole('button',{name:'配置能力变化招式',exact:true}).click();assert.equal(await form.getByLabel('变化等级',{exact:true}).inputValue(),'1');
 assert.deepEqual(errors,[]);fs.writeFileSync('firered/examples/studio-move-stat/browser.json',JSON.stringify({passed:true,scope:'Live UI configure/target normalization/undo/redo/native switch; no source save',errors},null,2));
 console.log('Authored stat editor passed');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
