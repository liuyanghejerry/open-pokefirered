const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM_EXECUTABLE,args:['--mute-audio']});
 const page=await browser.newPage({viewport:{width:1500,height:1000}});
 const errors=[];page.on('pageerror',e=>errors.push(e.message));
 try{
  await page.addInitScript(()=>{if(!['http:','https:'].includes(location.protocol))return;if(!localStorage.getItem('debug-test-seeded')){
   localStorage.setItem('firered.save',JSON.stringify({map:'ViridianCity_PokemonCenter_1F',x:7,y:4,facing:3,player_name:'RED',rival_name:'BLUE',trainer_id:424242,flags:['FLAG_SYS_POKEMON_GET','FLAG_SYS_POKEDEX_GET','FLAG_OPENED_START_MENU','FLAG_SYS_SAW_HELP_SYSTEM_INTRO'],bag:{slots:[['POTION',5]]},party:[{species:'PIDGEY',level:6,hp:20,max_hp:20,attack:11,defense:11,speed:12,sp_atk:8,sp_def:9,type_ids:[0,2],moves:[['TACKLE',35],['SAND_ATTACK',15]],exp:179}]}));
   localStorage.setItem('debug-test-seeded','1');
  }});
  await page.goto((process.env.STUDIO_BASE_URL||'http://127.0.0.1:8080')+'/studio/');
  await page.locator('#play').click();
  await page.locator('#game').evaluate(el=>el.src+='&debug=1');
  const game=()=>page.frames().find(f=>f.url().includes('studioDebug='));
  await page.waitForFunction(()=>document.querySelector('#game').contentDocument?.querySelector('canvas'),null,{timeout:60000});
  await page.waitForFunction(()=>document.querySelector('#game').contentWindow.__fireredState?.title_running===true,null,{timeout:30000});
  await game().locator('canvas').focus();await page.keyboard.press('Enter');
  await page.waitForFunction(()=>document.querySelector('#game').contentWindow.__fireredState?.main_menu===true,null,{timeout:15000});
  await page.waitForTimeout(700);await page.keyboard.press('KeyZ');
  await page.waitForFunction(()=>document.querySelector('#game').contentWindow.__fireredState?.game?.map==='ViridianCity_PokemonCenter_1F',null,{timeout:15000});
  await page.waitForTimeout(2500);
  await page.getByLabel('监视变量与开关').fill('VAR_RESULT');
  await page.getByRole('button',{name:'连接 / 更新监视',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#script-debugger [role=status]').textContent.includes('已连接'),null,{timeout:15000});
  const rejected=await page.evaluate(()=>new Promise((resolve,reject)=>{
    const frame=document.querySelector('#game'),session=new URL(frame.src).searchParams.get('studioDebug');
    const id='invalid-command-test';const timer=setTimeout(()=>reject(Error('No protocol error response')),4000);
    const listener=e=>{if(e.source!==frame.contentWindow||e.data?.id!==id)return;clearTimeout(timer);removeEventListener('message',listener);resolve(e.data.error);};
    addEventListener('message',listener);
    frame.contentWindow.postMessage({type:'firered-script-debug',session,id,request:{cmd:'write_save'}},location.origin);
  }));
  assert.equal(rejected,'Unknown script debug command');
  const root='ViridianCity_PokemonCenter_1F_EventScript_Nurse';
  await page.getByLabel('断点入口脚本').fill(root);
  await page.getByRole('button',{name:'添加断点',exact:true}).click();
  await page.getByRole('button',{name:'移除断点',exact:true}).waitFor();
  await game().locator('canvas').focus();
  await page.keyboard.press('ArrowUp');await page.waitForTimeout(300);
  await page.keyboard.press('KeyZ');
  await page.waitForFunction(()=>document.querySelector('#script-debugger [role=status]').textContent==='脚本已暂停',null,{timeout:15000});
  assert.equal(await page.locator('.debug-history li').count(),0);
  await page.getByRole('button',{name:'单步',exact:true}).click();
  await page.waitForFunction(()=>document.querySelectorAll('.debug-history li').length===1);
  await page.waitForTimeout(800);
  assert.equal(await page.locator('.debug-history li').count(),1);
  await page.getByRole('button',{name:'定位当前指令',exact:true}).click();
  await page.locator('.debug-source-line.debug-current').waitFor();
  assert.equal(await page.locator('.debug-source-line.debug-current').getAttribute('data-debug-index'),'1');
  assert.equal(await page.locator('.debug-source .script-flow-node.debug-current').count(),1);
  assert.equal(await page.locator('.debug-source select:enabled').count(),0,'compiled flow is read-only');
  await page.locator('.debug-source-line.debug-current').getByRole('button',{name:'此处设断点'}).click();
  await page.waitForFunction(()=>[...document.querySelectorAll('#script-debugger button')].filter(n=>n.textContent==='移除断点').length===2);
  await page.getByRole('button',{name:'步过',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('.debug-source-line.debug-current')?.dataset.debugIndex==='2');
  await page.locator('.debug-history li').last().getByRole('button',{name:'查看执行指令'}).click();
  assert.equal(await page.locator('.debug-source-line.debug-selected').getAttribute('data-debug-index'),'0');
  assert.equal(await page.locator('.debug-source-line.debug-current').getAttribute('data-debug-index'),'2','history navigation does not replace actual execution position');
  await page.locator('.debug-source').scrollIntoViewIfNeeded();
  await page.screenshot({path:'/tmp/studio-script-debugger-source.png'});
  await page.screenshot({path:'/tmp/studio-script-debugger.png'});
  // Enter the real nurse subroutine, then step out across dialogue/menu waits.
  await page.getByRole('button',{name:'单步',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('.debug-state').textContent.includes('调用层 2'));
  await page.getByRole('button',{name:'步出',exact:true}).click();
  await game().locator('canvas').click();
  for(let n=0;n<140;n++){
    if(await page.locator('#script-debugger [role=status]').innerText()==='脚本已暂停')break;
    await page.keyboard.press('x');await page.waitForTimeout(150);
  }
  await page.waitForFunction(()=>document.querySelector('#script-debugger [role=status]').textContent==='脚本已暂停',null,{timeout:10000});
  assert.equal(await page.locator('.debug-source-line.debug-current').getAttribute('data-debug-index'),'3');
  assert.equal(await page.locator('.debug-source-line.debug-current').getAttribute('data-debug-label'),root);
  assert(!(await page.locator('.debug-state').innerText()).includes('调用层 2'));
  await page.screenshot({path:'/tmp/studio-script-step-out.png'});
  await page.getByRole('button',{name:'继续',exact:true}).click();
  await page.waitForFunction(()=>document.querySelectorAll('.debug-history li').length>1);
  await page.locator('#close-play').click();
  await page.waitForFunction(()=>!document.querySelector('#play-dialog').open);
  await page.locator('#play').click();
  await page.getByRole('button',{name:'连接 / 更新监视',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#script-debugger [role=status]').textContent.includes('已连接'));
  await page.getByRole('button',{name:'移除断点',exact:true}).first().click();
  await page.getByRole('button',{name:'移除断点',exact:true}).first().click();
  await page.locator('#refresh-play').click();
  await page.waitForTimeout(1800);
  await page.getByRole('button',{name:'连接 / 更新监视',exact:true}).click();
  await page.waitForFunction(()=>document.querySelector('#script-debugger [role=status]').textContent.includes('已连接'),null,{timeout:15000});
  assert.equal(await page.locator('.debug-history li').count(),0);
  assert.deepEqual(errors,[]);
  console.log('Real WASM debugger: compiled source, flow/row highlights, history navigation, source breakpoint, single-step, step-over, real nurse step-out across dialogue/menu waits, continue, detach, reconnect and refresh passed.');
 }catch(e){await page.screenshot({path:'/tmp/studio-script-debugger-failure.png'});console.error(errors);throw e;}
 finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
