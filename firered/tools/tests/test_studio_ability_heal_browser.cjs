const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs'),{execFileSync}=require('node:child_process');
(async()=>{const browser=await chromium.launch();try{
 const p=await browser.newPage({viewport:{width:1440,height:1000}}),errors=[];let saved=null;p.on('pageerror',e=>errors.push(e.message));
 const id='BROWSER_REGEN',key='firered.studio.draft.v1.abilities.'+id;
 await p.route('**/api/studio/save-record',r=>{const body=r.request().postDataJSON();assert.equal(body.id,id);execFileSync('python3',['-c',"import sys,json;sys.path.insert(0,'firered/tools');import studio_abilities;studio_abilities.validate_value(json.load(sys.stdin))"],{input:JSON.stringify(body.value)});saved=body.value;return r.fulfill({json:{revision:'browser-fixture'}});});
 await p.route('**/api/studio/records?table=abilities',async r=>{const response=await r.fetch();const rows=await response.json();if(saved)rows.push({id,label:id});await r.fulfill({json:rows});});
 await p.route('**/api/studio/record?table=abilities&id='+id,r=>saved?r.fulfill({json:{value:saved,revision:'browser-fixture',source:'fixture',choices:{stat:['attack','defense','speed','sp_atk','sp_def','accuracy','evasion']},resources:{cards:[]}}}):r.fallback());
 const form=p.locator('#form'),heal=()=>form.getByLabel('回合结束回复最大 HP（%，0 表示关闭）',{exact:true});
 const draft=()=>p.evaluate(key=>JSON.parse(localStorage.getItem(key)),key);
 await p.goto('http://127.0.0.1:8081/studio/');await p.getByRole('button',{name:'自定义特性',exact:true}).click();await p.locator('#new-ability').click();await p.locator('#new-ability-id').fill(id);await p.getByRole('button',{name:'创建特性草稿',exact:true}).click();
 assert.equal(await heal().inputValue(),'0');assert.equal(await p.getByRole('button',{name:'移除此能力变化',exact:true}).isDisabled(),true);
 await heal().fill('25');await heal().dispatchEvent('change');await p.getByRole('button',{name:'移除此能力变化',exact:true}).click();assert.deepEqual((await draft()).value.on_entry,[]);
 await p.locator('#undo').click();assert.equal(await form.getByLabel('能力项',{exact:true}).count(),1);await p.locator('#redo').click();assert.equal(await form.getByLabel('能力项',{exact:true}).count(),0);
 await heal().fill('101');await heal().dispatchEvent('change');assert.equal(await heal().inputValue(),'25');assert.equal((await draft()).value.turn_end_heal_percent,25);
 await Promise.all([p.waitForResponse(r=>r.url().endsWith('/save-record')),p.locator('#save').click()]);assert.equal(saved.turn_end_heal_percent,25);assert.deepEqual(saved.on_entry,[]);
 await p.reload();await p.getByRole('button',{name:'自定义特性',exact:true}).click();await p.locator('#records button').filter({hasText:id}).click();assert.equal(await heal().inputValue(),'25');assert.equal(await form.getByLabel('能力项',{exact:true}).count(),0);
 // Simulate a legacy definition without the newly optional field.
 saved={...saved,on_entry:[{stat:'speed',stages:1}]};delete saved.turn_end_heal_percent;
 await p.reload();await p.getByRole('button',{name:'自定义特性',exact:true}).click();await p.locator('#records button').filter({hasText:id}).click();await p.getByRole('button',{name:'配置回合结束回复',exact:true}).click();assert.equal(await heal().inputValue(),'0');
 await heal().fill('10');await heal().dispatchEvent('change');assert.equal((await draft()).value.turn_end_heal_percent,10);
 const out='firered/examples/studio-ability-heal/browser';fs.mkdirSync(out,{recursive:true});await p.screenshot({path:out+'/editor.png'});assert.deepEqual(errors,[]);fs.writeFileSync(out+'/report.json',JSON.stringify({passed:true,errors,scope:'Real create preview; manual heal-only configuration, range rejection, undo/redo, validated mocked save and reload, legacy optional-field creation. No authoritative asset writes.'},null,2));console.log('Ability healing browser passed');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
