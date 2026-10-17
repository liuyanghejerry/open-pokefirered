const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{const real=process.env.STUDIO_ATTRIBUTES_JOB_DIR;const out=real?real+'/browser':'/tmp/studio-map-attributes';fs.mkdirSync(out,{recursive:true});const context=JSON.parse(fs.readFileSync(real?real+'/request.json':'firered/examples/ai-building/request.json')).context;
if(!real)context.drafts[0].value.operations.push({action:'create',table:'scripts',id:'Studio_Attributes_Walk',value:{runnable:true,gap:null,stmts:{Studio_Attributes_Walk:[['end',[]]]}}});
const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});

async function checkWalking(expectedX,label){
 await page.locator('[data-id="project"]').click();
 await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
 await page.locator('#authoring-kind').selectOption('scripts');
 await page.locator('#authoring-action').selectOption('put');
 await page.locator('#authoring-template').selectOption('Studio_Attributes_Walk');
 await page.getByRole('button',{name:'载入选中内容',exact:true}).click();
 await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();
 await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();
 await page.getByLabel('场景预览地图',{exact:true}).selectOption('Studio_AI_House');
 await page.getByLabel('场景起点 X',{exact:true}).fill('1');
 await page.getByLabel('场景起点 Y',{exact:true}).fill('2');
 const storage=await page.evaluate(()=>JSON.stringify({...localStorage}));
 await page.getByRole('button',{name:'预览当前脚本草稿',exact:true}).click();
 const frame=page.frameLocator('iframe[title="游戏场景预览"]');
 await frame.locator('#seek').waitFor({timeout:120000});
 await frame.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<300;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
 await frame.locator('#seek').fill('30');await frame.locator('#right').click();
 await frame.locator('#seek').fill('40');await frame.locator('#right').click();
 await frame.locator('#seek').fill('100');
 const observation=await frame.locator('body').evaluate(()=>window.studioSceneObservation());
 assert.equal(observation.error,null);assert.deepEqual(observation.state.player,[expectedX*16,32],label);
 await frame.locator('body').screenshot({path:out+'/'+label+'.png'});
 fs.writeFileSync(out+'/'+label+'.json',JSON.stringify(observation,null,2));
 await page.getByRole('button',{name:'关闭实际场景',exact:true}).click();
 assert.equal(await page.evaluate(()=>JSON.stringify({...localStorage})),storage,'preview leaves editor drafts unchanged');
}

try{await page.goto('http://127.0.0.1:8080/studio/');const plan=real?JSON.parse(fs.readFileSync(real+'/job.json')).plan:{summary:'碰撞和高度测试',operations:[{tool:'map.attributes',target:'Studio_AI_House',args_json:JSON.stringify({rect:[2,2,3,3],collision:3,elevation:5})}]};assert(plan,'completed real job must contain a model plan');const response=await page.request.post('http://127.0.0.1:8080/api/studio/content-preview',{data:{context,plan}});assert(response.ok());const proposal=await response.json();const review=proposal.drafts[0].map_reviews[0];assert.equal(review.before.image,review.after.image);
await page.evaluate(async d=>{await(await import('/studio/project-draft.js')).writeProjectDraft({value:d.value,revision:d.revision});},context.drafts[0]);await page.reload();await page.route('**/api/studio/assistant-start',r=>r.fulfill({json:{id:'attributes-fixture'}}));await page.route('**/api/studio/assistant-job?id=attributes-fixture',r=>r.fulfill({json:{running:false,proposal}}));await page.locator('#assistant-open').click();await page.locator('#ai-prompt').fill('Attribute fixture, no model');await page.locator('#ai-send').click();await page.locator('.ai-map-review').waitFor();assert.match(await page.locator('.ai-map-review').innerText(),real?/图块 0 · 碰撞 4 · 高度 0/:/图块 0 · 碰撞 4 · 高度 4/);
await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));await page.getByRole('button',{name:'编辑此地图',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#map').width===416);await page.locator('#ai-close').click();await page.locator('#zoom').selectOption('1');await page.locator('#overlay').check();await page.screenshot({path:out+'/review.png'});
const read=()=>page.evaluate(async()=>(await(await import('/studio/project-draft.js')).readProjectDraft({observe:false})).value);const value=await read();assert.deepEqual(value,proposal.drafts[0].value);assert.equal(value.operations.find(o=>o.table==='maps').value.blocks[2*26+2],real?0x3c01:0x5c01);
await checkWalking(1,'blocked');
await page.locator('#assistant-open').click();await page.getByRole('button',{name:'撤销整组应用',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已恢复应用前草稿'));assert.deepEqual(await read(),context.drafts[0].value);await page.reload();assert.deepEqual(await read(),context.drafts[0].value);if(await page.locator('#ai-close').isVisible())await page.locator('#ai-close').click();await checkWalking(2,'passable');assert.equal(saves,0);assert.deepEqual(errors,[]);fs.writeFileSync(out+'/results.json',JSON.stringify({new_model_calls:0,proposal_source:real?'archived real Codex job':'fixture',saves,errors,checks:['same terrain image',real?'four collision changes and zero height changes':'four collision and height changes visible','map overlay','exact applied bits','undo restores draft','reload preserves original sparse create','real WASM movement blocked after AI proposal','real WASM movement restored after undo']},null,2));console.log('Map attributes review/apply/overlay/undo passed');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
