const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;page.on('pageerror',e=>errors.push(e.message));page.on('dialog',d=>d.accept());await page.route('**/api/studio/content-save',r=>{saves++;return r.abort();});try{
 await page.goto('http://127.0.0.1:8080/studio/');
 await page.evaluate(async()=>{const revision=(await(await fetch('/api/studio/content?table=project&id=content')).json()).revision;const bundle={version:1,id:'interface-browser-art',name:'Quest icon',palette:['#000000','#ff8800','#00cc66',...Array(13).fill('#ffffff')],tiles:[],metatiles:[],prefabs:[],sprites:[{id:'icon',name:'Icon',width:8,height:8,fps:6,frames:[Array(64).fill(1),Array(64).fill(2)]}]};await(await import('/studio/project-draft.js')).writeProjectDraft({revision,value:{operations:[{action:'create',table:'assets',id:bundle.id,value:bundle}]}});});
 await page.locator('[data-id="project"]').click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);await page.locator('#authoring-kind').selectOption('interfaces');await page.locator('#authoring-id').fill('STUDIO_UI_QUEST');

const key='firered.studio.authoring-form.v1';
await page.getByLabel('按钮文字',{exact:true}).fill('RECOVER');await page.getByLabel('按钮返回值',{exact:true}).fill('42');
await page.getByRole('button',{name:'＋ 界面图片',exact:true}).click();
await page.getByRole('button',{name:'＋ 界面文字',exact:true}).click();await page.getByLabel('图层文字',{exact:true}).fill('QUEST');
const canvas=page.getByLabel('自定义界面画布',{exact:true}),box=await canvas.boundingBox(),sx=box.width/240,sy=box.height/160;
await page.mouse.move(box.x+22*sx,box.y+25*sy);await page.mouse.down();await page.mouse.move(box.x+42*sx,box.y+35*sy,{steps:4});await page.mouse.up();
await page.waitForFunction(key=>JSON.parse(localStorage.getItem(key))?.snapshot.value.layout.layers[1]?.x===40,key);const backup=await page.evaluate(key=>JSON.parse(localStorage.getItem(key)),key);
await page.reload();await page.locator('[data-id="project"]').click();await page.getByRole('button',{name:'恢复未提交表单',exact:true}).click();await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
assert.equal(await page.locator('#authoring-id').inputValue(),'STUDIO_UI_QUEST');assert.equal(await page.getByLabel('按钮文字',{exact:true}).inputValue(),'RECOVER');assert.equal(await page.getByLabel('按钮返回值',{exact:true}).inputValue(),'42');assert.equal(await page.locator('.authoring-operation').count(),1);
assert.deepEqual(await canvas.evaluate(c=>Array.from(c.getContext('2d').getImageData(3,3,1,1).data)),[255,136,0,255]);
await page.getByLabel('编辑对象类型',{exact:true}).selectOption('layers');await page.getByLabel('选择界面对象',{exact:true}).selectOption('1');assert.equal(await page.getByLabel('对象横坐标',{exact:true}).inputValue(),'40');assert.equal(await page.getByLabel('图层文字',{exact:true}).inputValue(),'QUEST');
await page.getByRole('button',{name:'加入草稿',exact:true}).click();await page.waitForFunction(key=>localStorage.getItem(key)===null,key);
const ops=await page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.draft.v1.project.content')).value.operations);assert.equal(ops.length,2);assert.deepEqual(ops[1].value,backup.snapshot.value);assert.equal(ops[1].action,'create');
await page.getByRole('button',{name:'校验整组',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('校验通过'),null,{timeout:60000});assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('PASS: unsaved interface buttons, dragged text and project image restored exactly; explicit staging and shared validation; no saves');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
