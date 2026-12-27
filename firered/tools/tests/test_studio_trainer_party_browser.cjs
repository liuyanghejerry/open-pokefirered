const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
(async()=>{
 const browser=await chromium.launch({headless:true});try{
 const page=await browser.newPage();await page.setContent('<main></main>');
 const source=fs.readFileSync(path.join(require('node:path').dirname(__dirname),'../crates/firered-web/web/studio/trainer-party.js'),'utf8');
 await page.evaluate(async source=>{const {trainerParty}=await import('data:text/javascript;charset=utf-8,'+encodeURIComponent(source));window.party=[{species:'EKANS',level:5,iv:0,moves:[]}];window.partyHistory=[];const render=()=>document.querySelector('main').replaceChildren(trainerParty(window.party,{species:['EKANS','BULBASAUR','PIKACHU'],moves:['TACKLE','GROWL','THUNDER_SHOCK','QUICK_ATTACK']},next=>{window.partyHistory.push(structuredClone(window.party));window.party=next;render();}));render();},source);
 await page.getByRole('button',{name:'添加队伍成员',exact:true}).click();
 await page.getByLabel('成员 2 宝可梦',{exact:true}).selectOption('PIKACHU');
 await page.getByLabel('成员 2 等级',{exact:true}).fill('25');await page.getByLabel('成员 2 等级',{exact:true}).press('Tab');
 await page.getByRole('button',{name:'添加成员 2 招式',exact:true}).click();
 await page.getByLabel('成员 2 招式 1',{exact:true}).selectOption('THUNDER_SHOCK');
 await page.getByRole('button',{name:'上移成员 2',exact:true}).click();
 assert.deepEqual(await page.evaluate(()=>window.party[0]),{species:'PIKACHU',level:25,iv:0,moves:['THUNDER_SHOCK'],held_item:'NONE'});
 await page.getByRole('button',{name:'删除成员 1 招式 1',exact:true}).click();
 await page.getByRole('button',{name:'删除成员 2',exact:true}).click();
 assert.equal(await page.getByRole('button',{name:'删除成员 1',exact:true}).isDisabled(),true);
 for(let i=1;i<6;i++)await page.getByRole('button',{name:'添加队伍成员',exact:true}).click();
 assert.equal(await page.getByRole('button',{name:'添加队伍成员',exact:true}).isDisabled(),true);
 assert.equal(await page.evaluate(()=>window.party.length),6);
 console.log('PASS trainer party controls: add, species, level, moves, reorder, remove, limits');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
