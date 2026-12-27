const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{const dir='firered/examples/ai-building',out='/tmp/studio-map-review';fs.mkdirSync(out,{recursive:true});const job=JSON.parse(fs.readFileSync(dir+'/job.json')),request=JSON.parse(fs.readFileSync(dir+'/request.json'));
 const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
 page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});
 try{await page.goto('http://127.0.0.1:8080/studio/');
 const response=await page.request.post('http://127.0.0.1:8080/api/studio/content-preview',{data:{plan:job.plan,context:request.context}});assert(response.ok());const proposal=await response.json();assert.equal(proposal.drafts[0].map_reviews.length,1);
 await page.evaluate(async d=>{await(await import('/studio/project-draft.js')).writeProjectDraft({value:d.value,revision:d.revision});},request.context.drafts[0]);await page.reload();
 await page.route('**/api/studio/assistant-start',r=>r.fulfill({json:{id:'map-review-revalidated'}}));await page.route('**/api/studio/assistant-job?id=map-review-revalidated',r=>r.fulfill({json:{id:'map-review-revalidated',running:false,proposal,exit_code:0}}));
 await page.locator('#assistant-open').click();await page.locator('#ai-prompt').fill('Revalidate existing real proposal; no new model call');await page.locator('#ai-send').click();
 const images=page.locator('.ai-map-review img');await images.first().waitFor();assert.equal(await images.count(),2);await images.last().scrollIntoViewIfNeeded();await page.waitForFunction(()=>[...document.querySelectorAll('.ai-map-review img')].every(i=>i.complete&&i.naturalWidth===416));
 assert.match(await page.locator('.ai-map-review').innerText(),/26×26/);assert.match(await page.locator('#ai-proposal').innerText(),/剧情显隐/);assert.notEqual(await images.first().getAttribute('src'),await images.last().getAttribute('src'));
 await page.screenshot({path:out+'/review.png'});
 assert.equal(await page.getByRole('button',{name:'编辑此地图',exact:true}).isDisabled(),true);
 await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用'));
 const read=()=>page.evaluate(async()=>(await(await import('/studio/project-draft.js')).readProjectDraft({observe:false})).value);assert.deepEqual(await read(),proposal.drafts[0].value);
 await page.getByRole('button',{name:'编辑此地图',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#map').width===416);assert.match(await page.locator('#status').innerText(),/内容草稿/);
 assert.deepEqual(await read(),proposal.drafts[0].value,'opening the map must not change its draft');
 await page.locator('#zoom').selectOption('1');await page.locator('#terrain-brush').selectOption('path');await page.locator('#tool').selectOption('paint');const box=await page.locator('#map').boundingBox();await page.mouse.click(box.x+24,box.y+24);
 await page.waitForFunction(async previous=>JSON.stringify((await(await import('/studio/project-draft.js')).readProjectDraft({observe:false})).value)!==previous,JSON.stringify(proposal.drafts[0].value));
 await page.locator('#undo').click();await page.waitForFunction(async previous=>JSON.stringify((await(await import('/studio/project-draft.js')).readProjectDraft({observe:false})).value)===previous,JSON.stringify(proposal.drafts[0].value));

 await page.getByRole('button',{name:'编辑此地图事件',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#authoring-kind').value==='events');assert.deepEqual(await read(),proposal.drafts[0].value);
 await page.screenshot({path:out+'/events.png'});

 await page.getByRole('button',{name:'撤销整组应用',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已恢复应用前草稿'));assert.deepEqual(await read(),request.context.drafts[0].value);assert.equal(await page.getByRole('button',{name:'编辑此地图',exact:true}).isDisabled(),true);
 assert.equal(saves,0);assert.deepEqual(errors,[]);fs.writeFileSync(out+'/results.json',JSON.stringify({source_real_job:job.id,revalidated:true,new_model_calls:0,saves,errors,checks:['two exact-size images','unsaved before image','building after image','apply and undo','open unsaved map and event form','navigation does not mutate draft','continue hand painting and undo','links disabled after undo']},null,2));console.log('Project map review browser passed');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
