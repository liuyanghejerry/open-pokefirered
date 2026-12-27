// Opt-in live-provider acceptance. No game content is saved.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const detailsCase=process.env.STUDIO_LIVE_CODEX_CASE==='interface_details';
const scrollCase=detailsCase||process.env.STUDIO_LIVE_CODEX_CASE==='interface_scroll';
const lifecycleCase=process.env.STUDIO_LIVE_CODEX_CASE==='ability_lifecycle';
const conditionCase=process.env.STUDIO_LIVE_CODEX_CASE==='interface_conditions';
const interfaceCase=conditionCase||process.env.STUDIO_LIVE_CODEX_CASE==='interface';
const paletteCase=process.env.STUDIO_LIVE_CODEX_CASE==='palette';
const scriptCase=process.env.STUDIO_LIVE_CODEX_CASE==='scripts';
const weatherCase=process.env.STUDIO_LIVE_CODEX_CASE==='weather';
const abilityCase=weatherCase||process.env.STUDIO_LIVE_CODEX_CASE==='ability';
const titleCase=process.env.STUDIO_LIVE_CODEX_CASE==='title';
if(process.env.STUDIO_LIVE_CODEX!=='1')throw Error('Set STUDIO_LIVE_CODEX=1 to explicitly run the real provider test');
(async()=>{
 const browser=await chromium.launch();
 const page=await browser.newPage({viewport:{width:1450,height:1000}});
 const errors=[];let jobId=null,result=null,saveRequests=0;
 await page.route('**/api/studio/content-save',route=>{saveRequests++;return route.abort();});
 page.on('pageerror',e=>errors.push(e.message));
 page.on('response',async response=>{
  try{
   if(response.url().endsWith('/api/studio/assistant-start')){jobId=(await response.json()).id;fs.writeFileSync('/tmp/studio-live-codex-browser-job.json',JSON.stringify({id:jobId}));}
   if(response.url().includes('/api/studio/assistant-job?')){
    const d=await response.json();if(!d.running){result=d;fs.writeFileSync('/tmp/studio-live-codex-browser-result.json',JSON.stringify(d));}
   }
  }catch{}
 });
 try{
  await page.goto('http://127.0.0.1:8080/studio/');
  await page.locator('[data-id="project"]').click();
  await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
  await page.locator('#assistant-open').click();
  await page.locator('#ai-prompt').fill(interfaceCase?'只返回 content.batch 提案，恰好三项：assets create，id studio-ai-interface-art，合法version 1素材集，16色调色板，索引0透明，仅8x8单帧精灵 badge，用橙色 #FF8800 画非空徽章，不绑定任何游戏用途；ui_scenes create，id STUDIO_UI_AI_QUEST，按 authoring-schema.ui_interfaces 默认格式创建自定义交互界面，背景 #183040，图层含 QUEST 文字和引用这个 badge 的图片（x8 y8 frame0 scale2），两个按钮 ACCEPT（x20 y120 width80 height24 result42）和 LATER（x140 y120 width80 height24 result9），initial0，cancel_result127；scripts create，id Studio_AI_Interface，入口 showinterface STUDIO_UI_AI_QUEST，然后 goto_if_eq VAR_RESULT 42 Accepted，再 end；局部标签 Accepted 先 setflag FLAG_STUDIO_AI_ACCEPTED 再 end。读取最新实际schema与工具说明，用正式工具验证同批引用。仅返回这三项，不写文件、不保存、不构建、不联网。':paletteCase?'只返回 content.batch 提案，恰好两项：assets create，id studio-ai-palette-art，合法 version 1 像素素材集，16色调色板，索引0透明，仅一个8x8的两帧精灵 spark，两帧分别只用 #FFFF80 和 #80FFFF 画非空小光点，其他像素为索引0透明，不绑定任何游戏用途；moves create，id STUDIO_AI_COLOR_SPARK，从 EMBER 完整模板创建，animation_steps 依次为 palette（scope target，color #ff0000，start 0，end 16，delay 0）、custom_particle（asset studio-ai-palette-art，sprite spark，side target，x 0，y 0，duration 24，frame_ticks 4）、delay（frames 12）。读取实际工具schema和模板，使用正式工具校验完整跨资源提案。仅返回这两项，不写文件、不保存、不构建、不联网。':scriptCase?'只返回 content.batch 提案，恰好两项 scripts create：Studio_AI_Caller 入口先 call Studio_AI_Shared，再 setvar VAR_STUDIO_AI_RETURNED 7，最后 end；Studio_AI_Shared 入口 call Shared_Local 后 return，Shared_Local 标签 addvar VAR_STUDIO_AI_VISITS 1 后 return。两个脚本都是 runnable true、gap null。读取实际工具说明并校验。只返回这两项，不写文件、不保存、不构建、不联网。':weatherCase?'只返回 content.batch 提案，恰好两项：abilities create，id STUDIO_AI_EMBER_HEART，name RAIN GARDEN，description Rain and healing.，包含两条规则：entry_weather，weather rain，turns 5；turn_end_heal，hp_at_most 50，percent 10。pokemon create，id STUDIO_AI_BIRD，从 PIDGEY 完整模板创建新物种，将 species.abilities 设为 [STUDIO_AI_EMBER_HEART,NONE]。读取实际工具说明及模板，不猜规则字段。只返回这两项，不写文件、不保存、不构建、不联网。':abilityCase?'只返回 content.batch 提案，恰好两项：abilities create，id STUDIO_AI_EMBER_HEART，name EMBER HEART，description Boosts FIRE below half HP.，包含一条 damage_dealt 规则，move_type TYPE_FIRE，category special，hp_at_most 50，percent 200；pokemon create，id STUDIO_AI_BIRD，从 PIDGEY 完整模板创建新物种，将 species.abilities 设为 [STUDIO_AI_EMBER_HEART,NONE]。读取实际 authoring-schema 和 pokemon 模板，保持其他合法字段。只返回这两项，不写文件、不保存、不构建、不联网。':titleCase?'只返回 content.batch 提案，恰好两项：assets create，id 为 studio-ai-title-art，创建合法的 version 1 像素素材集，16 色调色板，只有一个 8x8 单帧精灵 logo，画一个简单的金色菱形、索引 0 透明，不绑定 NPC；ui_scenes put，id 为 title，enabled true，背景 #183040，包含 MY ADVENTURE 文字、PRESS START 文字和引用这个素材集 logo 的 image 图层，frame 0，scale 3，位置 x108 y75。读取 authoring-schema 确认格式，必须支持 240x160 游戏渲染。仅这两项。不要写文件、保存、构建或联网。':'只返回 content.batch 提案：新增文本 Studio_AI_Browser_Text，内容 Welcome to the new garden!；新增脚本 Studio_AI_Browser，依次 lock、faceplayer、msgbox 引用该文本、release、end。仅这两项。不要写文件、保存、构建或联网。');
  if(conditionCase)await page.locator('#ai-prompt').fill('只返回 content.batch 恰好三项 create，先读实际 schema/工具说明并正式只读校验，不写文件、不保存、不构建、不联网。assets: studio-ai-interface-art，version1，16色索引0透明，只有8x8单帧 sprite badge，非空橙色 #FF8800 徽章，不绑定游戏用途。ui_scenes: STUDIO_UI_AI_QUEST，合法interface默认契约，navigation spatial，initial0，cancel_result127，背景#183040，QUEST文字及badge图片x8 y8 frame0 scale2。三个按钮各width64 height24 y120：ACCEPT x8 result42，condition flag FLAG_STUDIO_AI_READY等于true；BONUS x88 result21，condition var VAR_STUDIO_AI_PROGRESS ge 3；OPEN x168 result7，无条件。scripts: Studio_AI_Interface，runnable true gap null，入口先clearflag FLAG_STUDIO_AI_READY，再setvar VAR_STUDIO_AI_PROGRESS 0，再showinterface STUDIO_UI_AI_QUEST，再goto_if_eq VAR_RESULT 7 Unlock，再end。局部Unlock先setflag FLAG_STUDIO_AI_READY、setvar VAR_STUDIO_AI_PROGRESS 3，再showinterface同界面，再goto_if_eq VAR_RESULT 42 Accepted，再end。Accepted先setflag FLAG_STUDIO_AI_ACCEPTED再end。保留这些精确标识和值，使用字段condition.kind/id/value/op，不用私有脚本命令。');
  if(lifecycleCase)await page.locator('#ai-prompt').fill('只返回一个 content.batch 提案，按顺序恰好五项：1 abilities create STUDIO_AI_LIFECYCLE_OLD，name RAIN POWER，description Rain boosts damage.，一条damage_dealt规则，move_type null，category any，hp_at_most100，percent200，weather rain；2 pokemon create STUDIO_AI_LIFECYCLE_BIRD，从PIDGEY完整模板创建，species.abilities为[STUDIO_AI_LIFECYCLE_OLD,NONE]；3 abilities clone STUDIO_AI_LIFECYCLE_KEEP，template STUDIO_AI_LIFECYCLE_OLD；4 abilities rename，id STUDIO_AI_LIFECYCLE_OLD，new_id STUDIO_AI_LIFECYCLE_MIDDLE；5 abilities delete，id STUDIO_AI_LIFECYCLE_MIDDLE，replacement STUDIO_AI_LIFECYCLE_KEEP。最后物种应引用KEEP，OLD和MIDDLE保留旧存档别名。读取当前工具说明、ability_lifecycle及damage_weather schema和真实物种模板，使用正式只读工具验证整组迁移；不得写文件、保存、构建或联网，不要额外添加操作，也不要手工把物种原始引用改为KEEP。');
  if(scrollCase)await page.locator('#ai-prompt').fill('只返回content.batch提案，恰好两项create。先读当前ui_interfaces schema和工具契约并正式只读校验，不写文件、不保存、不构建、不联网。第一项ui_scenes STUDIO_UI_AI_SCROLL：合法interface，layout背景#183040且无图层，navigation list，list_layout为x20 y20 width200 row_height24 rows5，恰好20按钮，id按ROW_0到ROW_19，label按OPTION 0到OPTION 19，每个保存的自由矩形x80 y80 width100 height24，result等于序号0到19，initial18，cancel_result127，colors沿用默认。只有ROW_19带condition flag FLAG_STUDIO_AI_SCROLL_READY value true，其他按钮无条件。第二项scripts Studio_AI_Scroll，runnable true gap null，入口先clearflag FLAG_STUDIO_AI_SCROLL_READY，然后showinterface STUDIO_UI_AI_SCROLL，然后goto_if_eq VAR_RESULT 18 Accepted，然后end；局部Accepted先setflag FLAG_STUDIO_AI_SCROLL_ACCEPTED，再end。严格保持标识、数值和两项操作，不生成素材或其他内容。');
  if(detailsCase)await page.locator('#ai-prompt').fill((await page.locator('#ai-prompt').inputValue())+' 详情变体：将list_layout.rows改为4；增加details为x20 y120 width200 height32 color#FFFFFF。每个按钮增加description，ROW_18精确为RETURN TO TOWN换行Receive your reward.（实际换行符），ROW_0精确为CLOSE THIS MENU；其他行精确为Service加空格和序号。所有说明使用当前schema，不增加额外操作。');
  let startedJob=process.env.STUDIO_LIVE_CODEX_RESTORE_ID;
  if(startedJob){await page.evaluate(id=>sessionStorage.setItem('firered.studio.assistant-job.v1',JSON.stringify({id,prompt:'恢复已生成提案的重启验收',history:[]})),startedJob);}
  else {const started=page.waitForResponse(r=>r.url().endsWith('/api/studio/assistant-start'));await page.locator('#ai-send').click();startedJob=(await (await started).json()).id;}
  jobId=startedJob;
  await page.waitForFunction(()=>!!sessionStorage.getItem('firered.studio.assistant-job.v1'));
  await page.reload();
  await page.locator('[data-id="project"]').click();
  await page.waitForFunction(()=>!document.querySelector('#authoring-kind').disabled);
  await page.locator('#assistant-open').click();
  await page.waitForFunction(()=>!document.querySelector('#ai-send').disabled,null,{timeout:920000});
  assert(result?.proposal,JSON.stringify(result?.error||'No real proposal'));
  assert.equal(result.exit_code,0);
  assert.equal(result.id,startedJob,'refresh follows the same live job');
  if(process.env.STUDIO_LIVE_CODEX_RESTART==='1'){
   const {execFileSync}=require('node:child_process'),service='open-pokefirered-dev.service';
   const status=await (await page.request.get('http://127.0.0.1:8080/api/studio/assistant-status')).json();assert.deepEqual(status.running_jobs,[],'never restart another active user task');
   const oldPid=execFileSync('systemctl',['--user','show',service,'-p','MainPID','--value'],{encoding:'utf8'}).trim(),before=JSON.stringify(result.proposal);
   execFileSync('systemctl',['--user','restart',service]);
   const newPid=execFileSync('systemctl',['--user','show',service,'-p','MainPID','--value'],{encoding:'utf8'}).trim();assert.notEqual(newPid,oldPid);
   let recovered=null;for(let n=0;n<120;n++){try{const response=await page.request.get('http://127.0.0.1:8080/api/studio/assistant-job?id='+startedJob,{timeout:1000});if(response.ok()){recovered=await response.json();break;}}catch{}await page.waitForTimeout(500);}
   assert(recovered?.proposal,'completed task survives a real server restart');assert.equal(JSON.stringify(recovered.proposal),before);assert.equal(recovered.id,startedJob);
   await page.reload();await page.locator('[data-id="project"]').click();await page.locator('#assistant-open').click();await page.getByRole('button',{name:'应用整组到草稿',exact:true}).waitFor();
   fs.writeFileSync('/tmp/studio-live-codex-restart.json',JSON.stringify({id:startedJob,oldPid,newPid,recovered:true}));
  }
  const operations=result.proposal.drafts.find(d=>d.table==='project').value.operations;
  if(weatherCase){const a=operations.find(o=>o.table==='abilities');assert.deepEqual(a.value.rules,[{kind:'entry_weather',weather:'rain',turns:5},{kind:'turn_end_heal',hp_at_most:50,percent:10}]);}
  if(scrollCase){assert.equal(operations.length,2);const ui=operations.find(o=>o.table==='ui_scenes').value;assert.equal(ui.buttons.length,20);assert.deepEqual(ui.list_layout,{x:20,y:20,width:200,row_height:24,rows:detailsCase?4:5});assert.equal(ui.initial,18);assert.equal(ui.buttons[19].condition.id,'FLAG_STUDIO_AI_SCROLL_READY');}
  else if(lifecycleCase){assert.equal(operations.length,5);assert.deepEqual(operations.map(o=>[o.table,o.action]),[['abilities','create'],['pokemon','create'],['abilities','clone'],['abilities','rename'],['abilities','delete']]);assert.equal(operations[0].value.rules[0].weather,'rain');assert.equal(operations[1].value.species.abilities[0],'STUDIO_AI_LIFECYCLE_OLD');assert.equal(operations[2].template,'STUDIO_AI_LIFECYCLE_OLD');assert.equal(operations[3].new_id,'STUDIO_AI_LIFECYCLE_MIDDLE');assert.equal(operations[4].replacement,'STUDIO_AI_LIFECYCLE_KEEP');}
  else if(interfaceCase){assert.equal(operations.length,3);assert(operations.some(o=>o.table==='ui_scenes'&&o.id==='STUDIO_UI_AI_QUEST'));assert(operations.some(o=>o.table==='scripts'&&o.id==='Studio_AI_Interface'));assert(operations.some(o=>o.table==='assets'&&o.id==='studio-ai-interface-art'));}
  else if(paletteCase){
   const move=operations.find(o=>o.table==='moves'&&o.id==='STUDIO_AI_COLOR_SPARK');
   const art=operations.find(o=>o.table==='assets'&&o.id==='studio-ai-palette-art');
   assert(move&&art);assert.equal(operations.length,2);
   assert.deepEqual(move.value.animation_steps,[{kind:'palette',scope:'target',color:'#ff0000',start:0,end:16,delay:0},{kind:'custom_particle',asset:'studio-ai-palette-art',sprite:'spark',side:'target',x:0,y:0,duration:24,frame_ticks:4},{kind:'delay',frames:12}]);
   assert.equal(art.value.sprites[0].frames.length,2);
  }else if(scriptCase){const caller=operations.find(o=>o.table==='scripts'&&o.id==='Studio_AI_Caller');const shared=operations.find(o=>o.table==='scripts'&&o.id==='Studio_AI_Shared');assert.deepEqual(caller?.value.stmts.Studio_AI_Caller,[['call',['Studio_AI_Shared']],['setvar',['VAR_STUDIO_AI_RETURNED','7']],['end',[]]]);assert.deepEqual(shared?.value.stmts.Studio_AI_Shared,[['call',['Shared_Local']],['return',[]]]);assert.deepEqual(shared?.value.stmts.Shared_Local,[['addvar',['VAR_STUDIO_AI_VISITS','1']],['return',[]]]);}else if(abilityCase){assert(operations.some(o=>o.table==='abilities'&&o.id==='STUDIO_AI_EMBER_HEART'));assert(operations.some(o=>o.table==='pokemon'&&o.id==='STUDIO_AI_BIRD'&&o.value.species.abilities[0]==='STUDIO_AI_EMBER_HEART'));}else if(titleCase){assert(operations.some(o=>o.table==='assets'&&o.id==='studio-ai-title-art'));const title=operations.find(o=>o.table==='ui_scenes'&&o.id==='title');assert(title?.value.layers.some(l=>l.kind==='image'&&l.asset==='studio-ai-title-art'));}else{assert(operations.some(o=>o.table==='texts'&&o.id==='Studio_AI_Browser_Text'));assert(operations.some(o=>o.table==='scripts'&&o.id==='Studio_AI_Browser'));}
  await page.getByRole('button',{name:'应用整组到草稿',exact:true}).click();
  await page.waitForFunction(n=>document.querySelectorAll('.authoring-operation').length===n,lifecycleCase?5:interfaceCase?3:2);
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已应用到本机草稿'));
  assert.equal(await page.evaluate(()=>sessionStorage.getItem('firered.studio.assistant-job.v1')),null,'applied proposal is not re-offered after refresh');
  if(lifecycleCase){
   await page.locator('#authoring-kind').selectOption('pokemon');await page.locator('#authoring-template').selectOption('STUDIO_AI_LIFECYCLE_BIRD');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();assert.equal(await page.getByLabel('特性 1',{exact:true}).inputValue(),'STUDIO_AI_LIFECYCLE_KEEP');
   for(const old of ['STUDIO_AI_LIFECYCLE_OLD','STUDIO_AI_LIFECYCLE_MIDDLE'])assert.equal(await page.getByLabel('特性 1',{exact:true}).locator('option[value="'+old+'"]').count(),0);
   await page.screenshot({path:'/tmp/studio-live-codex-ability-lifecycle.png'});
   await page.locator('#authoring-kind').selectOption('abilities');await page.locator('#authoring-template').selectOption('STUDIO_AI_LIFECYCLE_KEEP');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();assert.equal(await page.getByLabel('规则 1 天气条件',{exact:true}).inputValue(),'rain');assert.equal(await page.getByLabel('规则 1 伤害倍率 (%)',{exact:true}).inputValue(),'200');
  }
  if(titleCase){await page.locator('#authoring-kind').selectOption('ui_scenes');await page.getByLabel('标题布局画布',{exact:true}).waitFor();}
  if(paletteCase){
   await page.locator('#authoring-kind').selectOption('moves');
   await page.locator('#authoring-template').selectOption('STUDIO_AI_COLOR_SPARK');
   await page.getByRole('button',{name:'载入选中内容',exact:true}).click();
   await page.getByRole('button',{name:'预览动画',exact:true}).click();
   const preview=page.frameLocator('iframe[title="招式动画预览"]');
   await preview.locator('#status').filter({hasText:'实际游戏粒子绘制'}).waitFor({timeout:120000});
   await preview.locator('#scene').selectOption('double');
   await page.waitForTimeout(200);
   const baseline=await preview.locator('canvas').evaluate(c=>c.toDataURL());
   await preview.locator('#seek').fill('24');
   assert.notEqual(await preview.locator('canvas').evaluate(c=>c.toDataURL()),baseline);
   assert(await preview.locator('canvas').evaluate(c=>{const a=c.getContext('2d').getImageData(0,0,240,160).data;let n=0;for(let i=0;i<a.length;i+=4)if(a[i]===255&&a[i+1]===0&&a[i+2]===0)n++;return n>100;}));
   const art=operations.find(o=>o.table==='assets').value,sprite=art.sprites[0];
   const frameColors=sprite.frames.map(frame=>[...new Set(frame.filter(i=>i!==0))].map(index=>({color:art.palette[index],count:frame.filter(i=>i===index).length})));
   assert(frameColors.every(colors=>colors.length>0),'AI sprite frames must contain visible pixels');
   const seen=new Set();const total=Number(await preview.locator('#seek').getAttribute('max'));
   for(let f=1;f<total;f+=2){
    await preview.locator('#seek').fill(String(f));
    const matches=await preview.locator('canvas').evaluate((c,frames)=>{const data=c.getContext('2d').getImageData(0,0,240,160).data;return frames.map(colors=>colors.every(({color,count})=>{const rgb=[1,3,5].map(i=>parseInt(color.slice(i,i+2),16));let n=0;for(let i=0;i<data.length;i+=4)if(rgb.every((v,k)=>data[i+k]===v))n++;return n===count;}));},frameColors);
    matches.forEach((match,i)=>{if(match)seen.add(i);});
   }
   assert.equal(seen.size,sprite.frames.length,'both AI-authored frames must render their exact nontransparent pixel counts');
   await preview.locator('#seek').fill('24');
   await page.locator('iframe[title="招式动画预览"]').scrollIntoViewIfNeeded();
   await page.screenshot({path:'/tmp/studio-live-codex-palette-preview.png'});
   await preview.locator('#seek').fill(await preview.locator('#seek').getAttribute('max'));
   assert.equal(await preview.locator('canvas').evaluate(c=>c.toDataURL()),baseline);
  }
  if(scrollCase){
   let expectedDetails,expectedCloseDetails;
   await page.locator('#authoring-kind').selectOption('interfaces');await page.getByLabel('已有自定义界面',{exact:true}).selectOption('STUDIO_UI_AI_SCROLL');await page.getByRole('button',{name:'载入界面',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#authoring-action').value==='put');assert.equal(await page.getByLabel('列表可见行数',{exact:true}).inputValue(),detailsCase?'4':'5');assert.equal(await page.getByLabel('选择界面对象',{exact:true}).locator('option').count(),20);
   if(detailsCase){const ui=operations.find(o=>o.table==='ui_scenes').value;assert.deepEqual(ui.details,{x:20,y:120,width:200,height:32,color:'#FFFFFF'});assert.equal(ui.buttons[18].description,'RETURN TO TOWN\nReceive your reward.');await page.getByLabel('选择界面对象',{exact:true}).selectOption('18');expectedDetails=await page.getByLabel('自定义界面画布',{exact:true}).evaluate(c=>Array.from(c.getContext('2d').getImageData(20,120,200,32).data));await page.getByLabel('选择界面对象',{exact:true}).selectOption('0');expectedCloseDetails=await page.getByLabel('自定义界面画布',{exact:true}).evaluate(c=>Array.from(c.getContext('2d').getImageData(20,120,200,32).data));assert.notDeepEqual(expectedCloseDetails,expectedDetails);}
   await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('Studio_AI_Scroll');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();await page.getByRole('button',{name:'预览当前脚本草稿',exact:true}).click();
   const preview=page.frameLocator('iframe[title="游戏场景预览"]');await preview.locator('#seek').waitFor({timeout:120000});await preview.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<600;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
   if(detailsCase)assert.deepEqual(await preview.locator('#preview').evaluate(c=>Array.from(c.getContext('2d').getImageData(20,120,200,32).data)),expectedDetails);
   assert.match(await preview.locator('#status').innerText(),/▶ OPTION 18/);await preview.locator('body').screenshot({path:'/tmp/studio-live-codex-scroll.png'});
   await preview.locator('#a').click();assert.match(await preview.locator('#status').innerText(),/VAR_RESULT.*18/);assert.match(await preview.locator('#status').innerText(),/FLAG_STUDIO_AI_SCROLL_ACCEPTED.*true/);
   await preview.locator('#reset').click();await preview.locator('#down').click();assert.match(await preview.locator('#status').innerText(),/▶ OPTION 0/);if(detailsCase)assert.deepEqual(await preview.locator('#preview').evaluate(c=>Array.from(c.getContext('2d').getImageData(20,120,200,32).data)),expectedCloseDetails);await preview.locator('#a').click();assert.match(await preview.locator('#status').innerText(),/VAR_RESULT.*0/);assert.match(await preview.locator('#status').innerText(),/FLAG_STUDIO_AI_SCROLL_ACCEPTED.*false/);
   await preview.locator('#reset').click();await preview.locator('#b').click();assert.match(await preview.locator('#status').innerText(),/VAR_RESULT.*127/);
  }
  if(interfaceCase){
   await page.locator('#authoring-kind').selectOption('interfaces');await page.getByLabel('已有自定义界面',{exact:true}).selectOption('STUDIO_UI_AI_QUEST');await page.getByRole('button',{name:'载入界面',exact:true}).click();await page.getByLabel('自定义界面画布',{exact:true}).waitFor();
   await page.locator('#authoring-kind').selectOption('scripts');await page.locator('#authoring-action').selectOption('put');await page.locator('#authoring-template').selectOption('Studio_AI_Interface');await page.getByRole('button',{name:'载入选中内容',exact:true}).click();await page.getByText('编排多角色 / 镜头移动',{exact:true}).click();await page.getByText('实际场景预览（构建 / 草稿）',{exact:true}).click();await page.getByRole('button',{name:'预览当前脚本草稿',exact:true}).click();
   const preview=page.frameLocator('iframe[title="游戏场景预览"]');await preview.locator('#seek').waitFor({timeout:120000});await preview.locator('#seek').evaluate(async e=>{for(let i=0;e.disabled&&i<600;i++)await new Promise(r=>setTimeout(r,100));if(e.disabled)throw Error(document.getElementById('status').textContent);});
   const art=operations.find(o=>o.table==='assets').value,sprite=art.sprites.find(s=>s.id==='badge');const expected=sprite.frames[0].filter(i=>i!==0&&art.palette[i].toUpperCase()==='#FF8800').length*4;assert(expected>0);
   assert.equal(await preview.locator('#preview').evaluate(c=>{const p=c.getContext('2d').getImageData(8,8,16,16).data;let n=0;for(let i=0;i<p.length;i+=4)if(p[i]===255&&p[i+1]===136&&p[i+2]===0)n++;return n;}),expected);
   if(conditionCase){
    const ui=operations.find(o=>o.table==='ui_scenes').value;assert.equal(ui.navigation,'spatial');assert.equal(ui.buttons.length,3);assert.equal(ui.buttons[0].condition.id,'FLAG_STUDIO_AI_READY');assert.equal(ui.buttons[1].condition.op,'ge');
    await preview.locator('body').screenshot({path:'/tmp/studio-live-codex-interface-locked.png'});
    await preview.locator('#left').click();await preview.locator('#a').click();assert.match(await preview.locator('#status').innerText(),/FLAG_STUDIO_AI_READY.*true/);assert.match(await preview.locator('#status').innerText(),/VAR_STUDIO_AI_PROGRESS.*3/);assert.match(await preview.locator('#status').innerText(),/VAR_RESULT.*65535/);
    await preview.locator('body').screenshot({path:'/tmp/studio-live-codex-interface-unlocked.png'});
    await preview.locator('#right').click();await preview.locator('#a').click();assert.match(await preview.locator('#status').innerText(),/VAR_RESULT.*21/);assert.match(await preview.locator('#status').innerText(),/FLAG_STUDIO_AI_ACCEPTED.*false/);
    await preview.locator('#reset').click();await preview.locator('#a').click();
   }
   await preview.locator('body').screenshot({path:'/tmp/studio-live-codex-interface.png'});await preview.locator('#a').click();assert.match(await preview.locator('#status').innerText(),/FLAG_STUDIO_AI_ACCEPTED.*true/);assert.match(await preview.locator('#status').innerText(),/VAR_RESULT.*42/);await preview.locator('#reset').click();await preview.locator('#b').click();assert.match(await preview.locator('#status').innerText(),/FLAG_STUDIO_AI_ACCEPTED.*false/);assert.match(await preview.locator('#status').innerText(),/VAR_RESULT.*127/);
  }
  await page.screenshot({path:paletteCase?'/tmp/studio-live-codex-palette.png':scriptCase?'/tmp/studio-live-codex-scripts.png':weatherCase?'/tmp/studio-live-codex-weather.png':abilityCase?'/tmp/studio-live-codex-ability.png':titleCase?'/tmp/studio-live-codex-title.png':'/tmp/studio-live-codex-browser.png'});
  await page.getByRole('button',{name:'撤销整组应用',exact:true}).click();
  await page.waitForFunction(()=>document.querySelectorAll('.authoring-operation').length===0);
  await page.waitForFunction(()=>document.querySelector('#ai-progress').textContent.includes('已恢复应用前草稿'));
  assert.equal(saveRequests,0,'live AI acceptance must never save game content');
  assert.deepEqual(errors,[]);
  console.log(JSON.stringify({passed:true,jobId,usage:result.usage,operations:operations.map(o=>({table:o.table,id:o.id}))}));
 }catch(e){await page.screenshot({path:'/tmp/studio-live-codex-browser-failure.png'});throw e;}
 finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
