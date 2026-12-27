const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const b=await chromium.launch(),p=await b.newPage({viewport:{width:1500,height:1000}}),errors=[];let saves=0;p.on('pageerror',e=>errors.push(e.stack));await p.route('**/api/studio/content-save',r=>{saves++;return r.abort();});try{
await p.goto('http://127.0.0.1:8080/studio/');await p.locator('[data-id="regions"]').click();await p.waitForFunction(()=>document.querySelector('#region-create')&&!document.querySelector('.region-toolbar').inert);
for(const [mode,id] of [['regions','manual_region'],['world-maps','manual_atlas']]){
 if(mode==='world-maps'){await p.getByRole('tab',{name:'玩家地区大地图',exact:true}).click();await p.waitForFunction(()=>document.querySelector('#world-tool')&&!document.querySelector('.region-toolbar').inert);}
 await p.locator('#region-create').click();const dialog=p.locator('#region-create-dialog');await dialog.getByLabel('地区标识',{exact:true}).fill('kanto');await dialog.getByLabel('地区名称',{exact:true}).fill('MANUAL TEST');await p.locator('#region-create-confirm').click();await p.waitForFunction(()=>document.querySelector('#region-create-dialog [role="alert"]').textContent.includes('已存在'));
 await dialog.getByLabel('地区标识',{exact:true}).fill(id);if(mode==='world-maps')await dialog.getByLabel('初始地形').selectOption('3');await p.locator('#region-create-confirm').click();assert.equal(await p.locator('#region-select').inputValue(),id);
 const key=`firered.studio.region-draft.v1.${mode}`;await p.waitForFunction(({key,id})=>JSON.parse(localStorage.getItem(key))?.value.regions.some(r=>r.id===id),{key,id});
 await p.locator('#undo').click();assert.equal(await p.locator(`#region-select option[value="${id}"]`).count(),0);await p.locator('#redo').click();assert.equal(await p.locator(`#region-select option[value="${id}"]`).count(),1);
 await p.locator('#region-select').selectOption(id);await p.reload();await p.locator('[data-id="regions"]').click();await p.waitForFunction(()=>document.querySelector('#region-create')&&!document.querySelector('.region-toolbar').inert);if(mode==='world-maps'){await p.getByRole('tab',{name:'玩家地区大地图',exact:true}).click();await p.waitForFunction(()=>document.querySelector('#world-tool')&&!document.querySelector('.region-toolbar').inert);}await p.locator('#region-select').selectOption(id);
 const value=await p.evaluate(key=>JSON.parse(localStorage.getItem(key)).value,key);const created=value.regions.find(r=>r.id===id);if(mode==='world-maps')assert.deepEqual(created.cells,Array(300).fill(3));else assert.deepEqual(created.positions,{});
 await p.screenshot({path:`firered/examples/region-manual-create/${mode}.png`});
 await p.locator(mode==='regions'?'#region-stage-content':'#world-stage-content').click();await p.waitForFunction(()=>!document.querySelector('#content-authoring').hidden&&!document.querySelector('#authoring-kind').disabled);await p.getByRole('button',{name:'校验整组',exact:true}).click();await p.waitForFunction(()=>document.querySelector('#status').textContent.includes('校验通过'),{},{timeout:60000});
 await p.locator('[data-id="regions"]').click();await p.waitForFunction(()=>document.querySelector('#region-create')&&!document.querySelector('.region-toolbar').inert);

}
assert.deepEqual(errors,[]);assert.equal(saves,0);console.log('Both manual region creators: duplicate rejection, undo/redo, reload, terrain choice, shared transaction validation; no source saves or page errors.');
}finally{await b.close();}})().catch(e=>{console.error(e);process.exit(1)});
