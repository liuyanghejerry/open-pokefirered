const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{const out=process.env.STUDIO_FOCUS_OUTPUT,base=process.env.STUDIO_URL,browser=await chromium.launch();try{
const p=await browser.newPage({viewport:{width:1500,height:1000}}),errors=[];p.on('pageerror',e=>errors.push(e.message));
const proposal=JSON.parse(fs.readFileSync(out+'/input.json')).proposal;
const open=async()=>{await p.locator('#activities button[data-id="abilities"]').click();await p.locator('#search').fill('AI_HEAL_ALL');await p.locator('#records button').getByText('AI_HEAL_ALL',{exact:true}).click();await p.locator('#form').getByLabel('登场回复最大 HP（%，0 表示关闭）',{exact:true}).waitFor();};
const read=async(table,id)=>(await p.request.get(base+'/api/studio/record?table='+table+'&id='+id)).json();
await p.goto(base+'/studio/');await p.evaluate(proposal=>sessionStorage.setItem('firered.studio.review-proposal.v1',JSON.stringify(proposal)),proposal);await p.reload();
const apply=async()=>{await p.getByRole('button',{name:'应用整组到草稿',exact:true}).click();await p.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用到本机草稿'));};
await apply();await open();await p.getByRole('button',{name:'撤销整组应用',exact:true}).click();await p.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已恢复应用前草稿'));await apply();await open();
await p.getByRole('button',{name:'保存这组当前草稿',exact:true}).click();await p.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('整组已保存'));
assert.deepEqual((await read('species','RATTATA')).value.abilities,['AI_HEAL_ALL','NONE']);
for(const id of ['ALL','TAKEN','DEALT','ENTRY'])assert.equal((await read('abilities','AI_HEAL_'+id)).value.display,'RECOVERY');
await p.locator('#ai-close').click();await p.reload();await open();const label='受到招式伤害后回复最大 HP（%，0 表示关闭）',input=()=>p.locator('#form').getByLabel(label,{exact:true});assert.equal(await input().inputValue(),'25');
await input().fill('30');await input().dispatchEvent('change');await p.locator('#save').click();await p.waitForFunction(()=>document.querySelector('#dirty').textContent==='已保存');assert.equal((await read('abilities','AI_HEAL_ALL')).value.damage_taken_heal_percent,30);
await p.reload();await open();assert.equal(await input().inputValue(),'30');await input().fill('25');await input().dispatchEvent('change');await p.locator('#save').click();await p.waitForFunction(()=>document.querySelector('#dirty').textContent==='已保存');assert.equal((await read('abilities','AI_HEAL_ALL')).value.damage_taken_heal_percent,25);
await p.screenshot({path:out+'/saved.png'});assert.deepEqual(errors,[]);fs.writeFileSync(out+'/report.json',JSON.stringify({passed:true,errors,scope:'Actual Codex five-operation proposal reviewed/applied/undone/saved as group; real isolated backend, manual edit/save/reload/restore.'},null,2));
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1)});
