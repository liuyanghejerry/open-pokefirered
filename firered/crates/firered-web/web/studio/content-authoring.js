import {drawCardLayoutEditor} from './card-layout-editor.js';
import {createSceneSetup} from './scene-setup.js';
import {drawInterfaceEditor} from './interface-editor.js';
import {imageFrameAt} from './ui-animation.js';
import {createPreviewReader} from './preview-reader.js';
import {drawBattleActionsEditor} from './battle-actions-editor.js';
import {drawShopEditor} from './shop-editor.js';
import {drawPcEditor} from './pc-editor.js';
import {drawSummaryEditor} from './summary-editor.js';
import {loadPartyArt,drawPartyEditor} from './party-editor.js';
import {createContentPackages} from './content-packages.js';
import {createProjectCheck} from './project-check.js';
import {flowView,linkSceneScripts,choreographySequence,readChoreography,choreographyTimeline,choreographyPose,choreographySoundTiming} from './script-flow.js';
import {readProjectDraft,writeProjectDraft,projectHistory,readPixelDraft,writePixelDraft,archivePixelDraft,readEditorDraft,writeEditorDraft} from './project-draft.js';
// Forms and Codex submit the same versioned content transaction.
export function createContentAuthoring({container,api,message,header,openDraftMap,onSaved=async()=>{}}) {
 const clone=v=>structuredClone(v),eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
 let revision=null,value={operations:[]},undo=[],redo=[],schema=null,mode='texts',record=null,events=null,recordEntry=null,eventGroup='objects';
 const el=(tag,text)=>{const e=document.createElement(tag);if(text!==undefined)e.textContent=text;return e;};
 const btn=(label,fn)=>{const b=el('button',label);b.onclick=async()=>{try{await fn();}catch(e){message(e.message);}finally{queueMicrotask(persistForm);}};return b;};
 const field=(name,input)=>{const l=el('label');l.className='field';input.setAttribute('aria-label',name);l.append(el('span',name),input);return l;};
 const input=(v,type='text')=>{const e=el('input');e.type=type;e.value=v;return e;};
 const select=(items,current)=>{const e=el('select');for(const item of items){const [v,label]=Array.isArray(item)?item:[item,item];const o=el('option',label);o.value=v;e.append(o);}if(current!==undefined)e.value=current;return e;};
 const heading=el('div');heading.className='titlebar';heading.append(el('h1','内容创作'));
 const modes=select([['assets','素材集管理'],['abilities','自制特性'],['ui_scenes','游戏界面'],['interfaces','自定义交互界面'],['movements','公共移动序列'],['map_movements','地图专用移动序列'],['map_settings','地图属性 / 音乐'],['audio','音频 / 音乐、叫声与音效'],['maps','新建地图'],['map_identity','地图重命名 / 迁移'],['map_delete','删除地图 / 存档落点'],['starts','新游戏出生点'],['heal_locations','治疗 / 复活点'],['states','剧情开关 / 变量'],['items','道具'],['item_delete','删除道具 / 旧存档策略'],['moves','招式'],['move_delete','删除招式 / 旧存档遗忘'],['pokemon','宝可梦与图鉴'],['pokemon_delete','删除物种 / 旧存档替换'],['texts','对话文本'],['scripts','事件脚本'],['trainers','训练师'],['rematches','训练师再战'],['events','地图事件 / NPC'],['encounters','野生遭遇']]);modes.id='authoring-kind';modes.value=mode;heading.append(modes);
 const status=el('p','把相关内容加入同一组草稿，校验后一起保存。AI 的 content.batch 使用相同流程。');
 const layout=el('div');layout.className='authoring-layout';const form=el('section'),queue=el('aside');queue.className='authoring-queue';layout.append(form,queue);container.replaceChildren(heading,status,layout);
 const integrity=createProjectCheck({api,context:()=>({value:clone(value),revision}),openIssue:openDiagnostic});heading.append(btn('项目检查',()=>integrity.run()));container.insertBefore(integrity.element,layout);
 const packages=createContentPackages({api,message,context:()=>({value:clone(value),revision}),apply:result=>{change(()=>{value={operations:result.operations};revision=result.revision;});}});heading.append(packages.controls);container.insertBefore(packages.panel,layout);
 let id,action,editor,template,settingsMap=null,settingsLoad=0,editingPath=null,formBaseline=null,localFormSnapshot=null,restoreLocalForm=null;
 form.addEventListener('focusin',e=>{const section=e.target.closest('.authoring-script');if(!section||!editor?.contains(section))return;if(mode==='scripts'&&section.dataset.label){const steps=[...section.querySelectorAll('.authoring-step')],index=steps.indexOf(e.target.closest('.authoring-step'));editingPath=['stmts',section.dataset.label,...(index>=0?[index]:[])];}else if(mode==='events'&&eventGroup==='objects'){const index=[...editor.querySelectorAll(':scope > .authoring-script')].indexOf(section);if(index>=0)editingPath=['objects',index];}});
 const resolvedMap=name=>{for(const op of value.operations)if(op.table==='maps'&&op.id===name){if(op.action==='rename')name=op.new_id;else if(op.action==='delete')return null;}return name;};
 const mapIds=initial=>{const ids=new Set(initial);for(const o of value.operations)if(o.table==='maps'){if(o.action==='create')ids.add(o.id);else if(o.action==='rename'){ids.delete(o.id);ids.add(o.new_id);}else if(o.action==='delete')ids.delete(o.id);}return [...ids];};
 const mapNames=()=>mapIds(schema.maps);
 const customMapNames=()=>mapIds(schema.custom_maps||[]);
 const hasMapRenames=()=>value.operations.some(o=>o.table==='maps'&&['rename','delete'].includes(o.action));
 const customTrainers=()=>{const ids=new Set(schema.trainer_lifecycle?.custom_trainers||[]);for(const op of value.operations.filter(o=>o.table==='trainers')){if(['create','clone'].includes(op.action))ids.add(op.id);else if(op.action==='delete')ids.delete(op.id);else if(op.action==='rename'){ids.delete(op.id);ids.add(op.new_id);}}return [...ids];};
 const customMoves=()=>{const ids=new Set(schema.move_options.custom_moves||[]);for(const op of value.operations.filter(o=>o.table==='moves')){if(['create','clone'].includes(op.action))ids.add(op.id);else if(op.action==='delete')ids.delete(op.id);else if(op.action==='rename'){ids.delete(op.id);ids.add(op.new_id);}}return [...ids];};
 const customItems=()=>{const ids=new Set(schema.item_options.custom_items||[]);for(const op of value.operations.filter(o=>o.table==='items')){if(['create','clone'].includes(op.action))ids.add(op.id);else if(op.action==='delete')ids.delete(op.id);else if(op.action==='rename'){ids.delete(op.id);ids.add(op.new_id);}}return [...ids];};
 const animationNames=()=>{const ids=new Set(schema.move_options.animations);for(const op of value.operations.filter(o=>o.table==='moves')){if(['create','clone'].includes(op.action))ids.add(op.id);else if(op.action==='delete')ids.delete(op.id);else if(op.action==='rename'){ids.delete(op.id);ids.add(op.new_id);}}return [...ids];};
 const emptyEvents=()=>({objects:[],warps:[],coord_events:[],bg_events:[],connections:[]});
 const pending=(table,id)=>{
   if(table!=='states')return [...value.operations].reverse().find(o=>o.table===table&&o.id===id&&o.action!=='delete')?.value;
   const rows=new Map((schema.state_options||[]).filter(s=>s.documented).map(({id,kind,label,description})=>[id,{kind,label,description}]));
   for(const o of value.operations.filter(o=>o.table==='states')){if(o.action==='rename'){rows.set(o.new_id,rows.get(o.id));rows.delete(o.id);}else if(o.action==='delete')rows.delete(o.id);else if(o.value)rows.set(o.id,o.value);}
   return rows.get(id);
 };
 let pendingPersistence=0,persistenceError=null;
 function mark(){
  integrity.invalidate();pendingPersistence++;
  if(!container.hidden){header.dirty.textContent='正在保存本机草稿…';header.save.disabled=header.undo.disabled=header.redo.disabled=true;}
  return writeProjectDraft(value.operations.length||undo.length||redo.length?{value,revision,history:{undo,redo}}:null).then(()=>{persistenceError=null;}).catch(e=>{persistenceError=e;message('草稿未持久化，请导出备份：'+e.message);}).finally(()=>{
   pendingPersistence--;if(pendingPersistence)return;
   if(!container.hidden){header.dirty.textContent=persistenceError?'草稿仅保留在本页 · 请先导出':value.operations.length?`${value.operations.length} 项创作操作 · 未保存`:'内容创作已保存';header.save.disabled=!!persistenceError||!value.operations.length;header.undo.disabled=!undo.length;header.redo.disabled=!redo.length;}
   renderQueue();
  });
 }

 function change(fn){undo.push(clone(value));if(undo.length>60)undo.shift();redo=[];fn();mark();}
 function add(op){change(()=>{const existing=value.operations.findLastIndex(o=>o.table===op.table&&o.id===op.id&&o.action!=='rename');if(existing>=0){const old=value.operations[existing];if(op.action==='delete'&&old.action==='create'){value.operations.splice(existing,1);return;}value.operations[existing]={...op,action:old.action==='create'?'create':op.action};}else value.operations.push(op);});message('已加入内容草稿，可继续添加相关对话、脚本和 NPC 后统一校验');}
 function names(table){const ids=new Set((schema.templates[table]||[]).map(v=>v.id));for(const o of value.operations.filter(o=>o.table===table||table==='rematches'&&o.table==='trainers'&&o.action==='rename')){if(o.table==='trainers'&&table==='rematches'){const old=o.id.replace(/^TRAINER_/,'');if(ids.delete(old))ids.add(o.new_id.replace(/^TRAINER_/,''));continue;}if(o.action==='delete')ids.delete(o.id);else if(o.action==='rename'){ids.delete(o.id);ids.add(o.new_id);}else ids.add(o.id);}return [...ids].map(name=>table==='encounters'?resolvedMap(name):name).filter(name=>name!==null);}
 function draftGraphics(kind){return value.operations.filter(o=>o.table==='assets'&&o.value).flatMap(o=>(o.value.sprites||[]).flatMap(s=>kind==='npc'?(s.npc_graphics?[s.npc_graphics]:[]):s.resource?.kind===kind?[s.resource.target]:[]));}
 function renderQueue(){queue.replaceChildren(el('h2','待保存内容'));
   for(const [i,o]of value.operations.entries()){const row=el('div');row.className='authoring-operation';row.append(el('strong',`${o.table} · ${o.id}`),el('small',o.action==='rename'?`重命名 → ${o.new_id}`:o.table==='abilities'&&o.action==='delete'?`删除，替代为 ${o.replacement}`:o.action),btn('移出草稿',()=>change(()=>value.operations.splice(i,1))));const detail=el('details');detail.append(el('summary','查看内容'),el('pre',JSON.stringify(o.value??o,null,2)));row.append(detail);if(o.table==='maps'&&openDraftMap&&resolvedMap(o.id))row.append(btn('在画布编辑',()=>openDraftMap(resolvedMap(o.id))));queue.append(row);}
   queue.append(btn('校验整组',async()=>{const data=await api('content-preview',{plan:{summary:'内容创作',operations:[{tool:'content.batch',target:'project',args_json:JSON.stringify(value)}]},context:{table:'project',id:'content',value:{operations:[]},revision}});message(`校验通过：${data.drafts[0].changes.length} 项记录与 ${value.operations.filter(o=>o.table==='events').length} 张地图事件，尚未写入项目`);}),btn('导出草稿',()=>{const a=el('a');a.href=URL.createObjectURL(new Blob([JSON.stringify({value,revision},null,2)],{type:'application/json'}));a.download='studio-content-draft.json';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);}));
 }
 function formSnapshot(){if(mode==='map_settings')return {mode,id:id?.value,value:Object.fromEntries(Object.entries(record||{}).filter(([,v])=>v!=null))};if(localFormSnapshot)return {mode,id:id?.value,value:localFormSnapshot()};return ['texts','scripts','trainers','rematches','events','pokemon','moves','items','abilities','encounters','movements','map_movements','states','starts','heal_locations','audio','interfaces','ui_scenes','map_settings'].includes(mode)?{mode,id:id?.value,action:action?.value,value:clone(mode==='events'?events:record)}:null;}
 const recoveryKey='firered.studio.authoring-form.v1';let recoveryPaused=true,recoveryPending=null;
 const recoveryBox=el('div');recoveryBox.id='authoring-form-recovery';container.insertBefore(recoveryBox,layout);
 const recoveryDraw={...Object.fromEntries(['assets','pokemon_delete','move_delete','item_delete','map_delete','map_identity'].map(k=>[k,()=>restoreLocalForm(record)])),ui_scenes:()=>loadUiScene(record),interfaces:()=>restoreLocalForm(record),map_settings:()=>loadMapSettings(id.value,record),maps:()=>restoreLocalForm(record),events:renderNPCs,texts:drawText,scripts:drawScript,trainers:drawTrainer,rematches:drawRematches,pokemon:drawPokemon,moves:drawMove,items:drawItem,abilities:drawAbility,encounters:drawEncounters,movements:drawMovement,map_movements:drawMapMovements,states:drawState,starts:drawStart,heal_locations:drawHealing,audio:drawAudio};
 function persistForm(){
   if(recoveryPaused||recoveryPending||!formBaseline||!recoveryDraw[mode])return;
   const snapshot=formSnapshot(),saved=eq(snapshot,formBaseline)?null:{snapshot,baseline:clone(formBaseline),revision,operations:clone(value.operations),recordEntry,view:{eventGroup,editingPath:clone(editingPath)}};
   writeEditorDraft(recoveryKey,saved).catch(e=>message('表单草稿备份失败：'+e.message));
 }
 for(const event of ['input','change','click','pointerup'])form.addEventListener(event,()=>queueMicrotask(persistForm));
 window.addEventListener('beforeunload',event=>{if(!container.hidden&&formBaseline&&!eq(formBaseline,formSnapshot())){persistForm();event.preventDefault();event.returnValue='';}});
 async function offerFormRecovery(){
   recoveryPending=await readEditorDraft(recoveryKey);recoveryBox.replaceChildren();if(!recoveryPending)return;
   const saved=recoveryPending;
   recoveryBox.append(el('p',`发现未加入项目草稿的表单：${saved.snapshot.mode} · ${saved.snapshot.id}`));
   recoveryBox.append(btn('恢复未提交表单',async()=>{
     if(!eq(value.operations,saved.operations)||revision!==saved.revision)throw Error('项目已变化，请先导出表单备份核对');
     if(!recoveryDraw[saved.snapshot.mode])throw Error('此表单暂不支持自动恢复，请导出备份');
     if(formBaseline&&!eq(formBaseline,formSnapshot()))throw Error('当前表单已有修改，请先导出备份');recoveryPaused=true;
     try{mode=saved.snapshot.mode;modes.value=mode;if(mode==='map_settings')settingsMap=saved.snapshot.id;if(mode==='ui_scenes')uiScene=saved.snapshot.id;await baseForm();id.value=saved.snapshot.id;if(saved.snapshot.action!==undefined)action.value=saved.snapshot.action;record=clone(saved.snapshot.value);if(mode==='events'){events=clone(saved.snapshot.value);template.value=saved.snapshot.id;eventGroup=['objects','coord_events','bg_events','marts','connections','warps'].includes(saved.view?.eventGroup)?saved.view.eventGroup:'objects';}recordEntry=saved.recordEntry;editingPath=clone(saved.view?.editingPath||null);await recoveryDraw[mode]();formBaseline=clone(saved.baseline);recoveryPending=null;recoveryBox.replaceChildren();message('已恢复未提交表单；检查后加入项目草稿');}finally{recoveryPaused=false;form.inert=!!recoveryPending;modes.disabled=!!recoveryPending;}
   }),btn('导出表单备份',()=>{const a=el('a');a.href=URL.createObjectURL(new Blob([JSON.stringify(saved,null,2)],{type:'application/json'}));a.download='studio-unsubmitted-form.json';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);}),btn('丢弃表单备份',async()=>{if(!confirm('丢弃这份未提交表单备份？'))return;await writeEditorDraft(recoveryKey,null);recoveryPending=null;recoveryBox.replaceChildren();form.inert=false;modes.disabled=false;persistForm();}));
 }
 function restoreControls(controls,values){for(const [key,control]of Object.entries(controls)){if(control.type==='checkbox')control.checked=!!values[key];else{const next=String(values[key]??'');control.value=next;if(control.tagName==='SELECT'&&control.value!==next)throw Error('备份中的选项已不可用，请导出核对：'+key);}}}
 function rememberForm(){formBaseline=formSnapshot();persistForm();}
 function protectForm(purpose='应用、撤销或保存 AI 方案'){if(form.inert||modes.disabled)throw Error('当前表单仍在载入或提交，请等待完成再'+purpose);if(formBaseline&&!eq(formBaseline,formSnapshot()))throw Error('当前表单有未加入草稿的修改，请先加入草稿再'+purpose);const wasInert=form.inert,wasDisabled=modes.disabled;form.inert=true;modes.disabled=true;return ()=>{form.inert=wasInert;modes.disabled=wasDisabled;};}
 function baseForm(){stopUiAnimation();
   formBaseline=null;localFormSnapshot=null;restoreLocalForm=null;editingPath=null;disposeAudio();form.replaceChildren();id=input(mode==='abilities'?'STUDIO_NEW_ABILITY':mode==='movements'?'Studio_Movement_New':mode==='audio'?'AUDIO_NEW_CRY':mode==='starts'?'firered':mode==='heal_locations'?'STUDIO_CAMP':mode==='states'?'FLAG_STUDIO_NEW':mode==='items'?'STUDIO_ITEM':mode==='moves'?'STUDIO_MOVE':mode==='pokemon'?'STUDIO_MON':mode==='trainers'?'TRAINER_STUDIO_NEW':mode==='texts'?'Studio_Text_New':mode==='scripts'?'Studio_Script_New':'');id.id='authoring-id';action=select([['create','新建'],['put','修改已有']]);action.id='authoring-action';const top=el('div');top.className='fields';top.append(field('操作',action),field(mode==='encounters'?'地图标识':'内容标识',id));form.append(top);if(mode==='starts'){action.value='put';top.hidden=true;}
   if(mode==='interfaces'){
    id.value='STUDIO_UI_NEW';record=clone(schema.ui_interfaces.default);const source=select(names('ui_scenes').filter(id=>id.startsWith('STUDIO_UI_')));editor=el('div');editor.className='authoring-fields';
    const draw=()=>drawInterfaceEditor({editor,record,schema,helpers:{el,input,select,field,btn},images:uiImages,getImage:uiImage,loadImage:uiBundle,message,submit:()=>{add({action:action.value,table:'ui_scenes',id:id.value.trim(),value:clone(record)});rememberForm();}});
    restoreLocalForm=async()=>{uiBundles=new Map();await Promise.all([...new Set(record.layout.layers.filter(l=>l.kind==='image').map(l=>l.asset))].map(uiBundle));draw();};
    const load=async duplicate=>{form.inert=true;try{if(!source.value)throw Error('请选择自定义界面');const data=await api('authoring-record',{table:'ui_scenes',id:source.value,operations:value.operations});record=clone(data.value);uiBundles=new Map();await Promise.all([...new Set(record.layout.layers.filter(l=>l.kind==='image').map(l=>l.asset))].map(uiBundle));id.value=source.value+(duplicate?'_COPY':'');action.value=duplicate?'create':'put';draw();rememberForm();}finally{form.inert=false;}};
    const newName=input(''),renameDetails=el('details');renameDetails.append(el('summary','界面重命名与引用迁移'),field('新界面标识',newName),el('p','先将表单修改加入草稿。改名会同步剧情脚本中的界面引用。'),btn('重命名界面',async()=>{form.inert=true;modes.disabled=true;try{
     const old=id.value.trim(),nextId=newName.value.trim();const current=await api('authoring-record',{table:'ui_scenes',id:old,operations:value.operations});if(!eq(current.value,record))throw Error('表单有未加入草稿的修改，请先加入草稿再重命名');
     const op={action:'rename',table:'ui_scenes',id:old,new_id:nextId};const next=await api('authoring-record',{table:'ui_scenes',id:nextId,operations:[...value.operations,op]});change(()=>value.operations.push(op));id.value=nextId;action.value='put';record=clone(next.value);source.replaceChildren(...names('ui_scenes').filter(n=>n.startsWith('STUDIO_UI_')).map(n=>{const o=el('option',n);o.value=n;return o;}));source.value=nextId;draw();rememberForm();message('界面重命名及脚本引用迁移已加入草稿，尚未保存');
    }finally{form.inert=false;modes.disabled=false;}}));
    form.append(field('已有自定义界面',source),btn('载入界面',()=>load(false)),btn('以新标识复制',()=>load(true)),btn('删除此界面',()=>{if(!source.value)throw Error('请选择自定义界面');add({action:'delete',table:'ui_scenes',id:source.value});baseForm();}),renameDetails,el('p','脚本用 showinterface 打开；按钮或 B 键选择写入 VAR_RESULT，可接剧情分支。把界面与脚本加入同组草稿后校验保存。'),editor);draw();rememberForm();return;
   }
   if(mode==='assets'){
    top.hidden=true;const source=select([]),newId=input('art-copy'),newName=input('素材副本');localFormSnapshot=()=>({source:source.value,id:newId.value,name:newName.value});restoreLocalForm=v=>restoreControls({source,id:newId,name:newName},v);
    form.append(field('素材集',source),field('副本标识',newId),field('副本名称',newName),el('p','复制已保存或项目草稿中的素材；像素面板的独立修改请先保存。副本保留内部组合，取消游戏绑定。删除先进入草稿，有引用时需一起解除。'));
    const refresh=async()=>{const rows=await api('assets');if(!source.isConnected)return;const ids=new Map(rows.tilesets.map(b=>[b.id,b.name]));for(const op of value.operations.filter(o=>o.table==='assets')){if(op.action==='delete')ids.delete(op.id);else ids.set(op.id,op.value?.name||op.id);}source.replaceChildren(...[...ids].map(([id,name])=>new Option(name,id)));};
    form.append(btn('复制素材集',async()=>{form.inert=true;try{
      const local=await readPixelDraft(source.value,{observe:false});if(local&&local.dirty!==false)throw Error('像素面板有未保存修改，请先保存或导出处理');
      const op={action:'clone',table:'assets',id:newId.value.trim(),source:source.value,name:newName.value.trim()};
      const projected=await api('authoring-record',{table:'assets',id:op.id,operations:[...value.operations,op]});
      add({action:'create',table:'assets',id:op.id,value:projected.value});await refresh();rememberForm();
    }finally{form.inert=false;}}),btn('删除素材集',()=>{if(!source.value)throw Error('请选择素材集');add({action:'delete',table:'assets',id:source.value});refresh().then(rememberForm).catch(e=>message(e.message));}));
    form.inert=true;modes.disabled=true;return refresh().then(rememberForm).catch(e=>message(e.message)).finally(()=>{form.inert=false;modes.disabled=false;});
   }
   if(mode==='ui_scenes'){top.hidden=true;id.value=uiScene;action.value='put';editor=el('div');editor.className='authoring-fields';const scenes=select([['trainer_card','训练师卡图块布局'],['battle_actions','战斗行动菜单'],['shop','商店界面'],['pc_storage','PC箱子'],['summary','宝可梦摘要'],['party_menu','队伍页面'],['bag_menu','背包页面'],['start_menu','暂停菜单'],['title','标题画面'],['dialogue','剧情对话框'],['signpost','告示牌对话框'],['battle_hud','战斗状态框']],uiScene);scenes.onchange=()=>{try{protectForm('切换界面')();uiScene=scenes.value;id.value=uiScene;loadUiScene();}catch(e){scenes.value=uiScene;message(e.message);}};form.append(field('界面场景',scenes),editor);return loadUiScene();}
   if(mode==='map_settings'){action.value='put';top.hidden=true;editor=el('div');editor.className='authoring-fields';form.append(editor);const map=select(mapNames(),settingsMap||mapNames()[0]);map.setAttribute('aria-label','配置地图');form.insertBefore(field('配置地图',map),editor);map.onchange=()=>{try{protectForm('切换配置地图')();settingsMap=map.value;loadMapSettings(map.value);}catch(e){map.value=id.value;message(e.message);}};map.id='settings-map';return loadMapSettings(map.value);}
   if(mode==='pokemon_delete'){
     top.hidden=true;const eligible=names('pokemon').filter(n=>n!=='NONE'&&!schema.pokemon_options.native_species.includes(n));
     const source=select(eligible),replacement=select([]),ack=input('','checkbox');
     const refresh=()=>{const previous=replacement.value;replacement.replaceChildren(...names('pokemon').filter(n=>n!=='NONE'&&n!==source.value).map(n=>new Option(n,n)));if([...replacement.options].some(o=>o.value===previous))replacement.value=previous;ack.checked=false;};
     source.onchange=refresh;replacement.onchange=()=>{ack.checked=false;};refresh();localFormSnapshot=()=>({source:source.value,replacement:replacement.value,ack:ack.checked});restoreLocalForm=v=>{restoreControls({source},v);refresh();restoreControls({replacement,ack},v);};rememberForm();
     form.append(el('p','删除后保留编号，旧名称不能复用。旧存档的队伍、箱子、寄养和蛋将替换为指定物种，保留昵称、配招、个体值与努力值；按新物种重算能力值，保留等级和本级经验比例。图鉴与名人堂同步更新。先解除剧情、队伍、进化和素材绑定等引用。'),field('需要删除的物种',source),field('旧存档替代物种',replacement),field('清楚旧存档中的该物种将被替换',ack),btn('将物种删除加入草稿',async()=>{
       if(!source.value||!replacement.value)throw Error('请选择自制物种和替代物种');if(!ack.checked)throw Error('请先确认旧存档物种替换方式');
       form.inert=true;modes.disabled=true;try{
         const op={action:'delete',table:'pokemon',id:source.value,save_policy:{replacement:replacement.value}},candidate={operations:[...clone(value.operations),op]};
         await api('content-preview',{plan:{summary:'删除物种并迁移旧存档',operations:[{tool:'content.batch',target:'project',args_json:JSON.stringify(candidate)}]},context:{table:'project',id:'content',value:{operations:[]},revision}});
         change(()=>{value=candidate;});baseForm();message('物种删除已加入草稿，尚未保存；可撤销。构建后读取旧存档时按指定物种替换。');
       }finally{form.inert=false;modes.disabled=false;}
     }));if(!eligible.length)form.append(el('p','尚无可删除的自制物种。'));return;
   }
   if(mode==='move_delete'){
     top.hidden=true;const source=select(customMoves()),ack=input('','checkbox');localFormSnapshot=()=>({source:source.value,ack:ack.checked});restoreLocalForm=v=>restoreControls({source,ack},v);source.onchange=()=>{ack.checked=false;};rememberForm();
     form.append(el('p','删除后保留编号，旧名称不能复用。旧存档中所有宝可梦会遗忘该招式；剩余招式的 PP 和 PP 提升值保持对应。若没有剩余招式，保留空配招。先解除学习表、配招、教学道具、动画来源和脚本引用。'),field('需要删除的招式',source),field('清楚旧存档宝可梦会遗忘该招式',ack),btn('将招式删除加入草稿',async()=>{
       if(!source.value)throw Error('没有可删除的自制招式');if(!ack.checked)throw Error('请先确认旧存档遗忘方式');
       form.inert=true;modes.disabled=true;try{
         const op={action:'delete',table:'moves',id:source.value,save_policy:'forget'},candidate={operations:[...clone(value.operations),op]};
         await api('content-preview',{plan:{summary:'删除招式并处理旧存档',operations:[{tool:'content.batch',target:'project',args_json:JSON.stringify(candidate)}]},context:{table:'project',id:'content',value:{operations:[]},revision}});
         change(()=>{value=candidate;});baseForm();message('招式删除已加入草稿，尚未保存；可撤销。构建后读取旧存档时遗忘该招式。');
       }finally{form.inert=false;modes.disabled=false;}
     }));if(!customMoves().length)form.append(el('p','尚无可删除的已登记自制招式。'));return;
   }
   if(mode==='item_delete'){
     top.hidden=true;const source=select(customItems()),ball=select(schema.item_options.ball_art,'POKE_BALL'),ack=input('','checkbox');localFormSnapshot=()=>({source:source.value,ball:ball.value,ack:ack.checked});restoreLocalForm=v=>restoreControls({source,ball,ack},v);source.onchange=ball.onchange=()=>{ack.checked=false;};rememberForm();
     form.append(el('p','删除后保留编号，旧名称不能复用。旧存档的背包和 PC 库存将移除该道具，携带物会清空；已捕获宝可梦保持个体数据，改用下方指定的球外观。先解除商店、剧情、进化和图标等引用，可与删除一起保存。'),field('需要删除的道具',source),field('旧捕获球替代外观',ball),field('清楚旧存档会移除该道具库存和携带物',ack),btn('将道具删除加入草稿',async()=>{
       if(!source.value)throw Error('没有可删除的自制道具');if(!ack.checked)throw Error('请先确认旧存档道具处理方式');
       form.inert=true;modes.disabled=true;try{
         const op={action:'delete',table:'items',id:source.value,save_policy:{save_policy:'discard',capture_ball:ball.value}},candidate={operations:[...clone(value.operations),op]};
         await api('content-preview',{plan:{summary:'删除道具并处理旧存档',operations:[{tool:'content.batch',target:'project',args_json:JSON.stringify(candidate)}]},context:{table:'project',id:'content',value:{operations:[]},revision}});
         change(()=>{value=candidate;});baseForm();message('道具删除已加入草稿，尚未保存；可撤销。构建后读取旧存档时应用所选处理方式。');
       }finally{form.inert=false;modes.disabled=false;}
     }));if(!customItems().length)form.append(el('p','尚无可删除的已登记自制道具。'));return;
   }
   if(mode==='map_delete'){
     top.hidden=true;const source=select(customMapNames()),target=select(mapNames().filter(n=>n!==source.value)),x=input(0,'number'),y=input(0,'number');localFormSnapshot=()=>({source:source.value,target:target.value,x:x.value,y:y.value});restoreLocalForm=v=>{restoreControls({source},v);source.onchange();restoreControls({target,x,y},v);};rememberForm();
     source.onchange=()=>{const current=target.value;target.replaceChildren(...select(mapNames().filter(n=>n!==source.value)).children);if([...target.options].some(o=>o.value===current))target.value=current;};
     form.append(el('p','删除自制地图及其事件、遭遇和属性。外部连接、脚本、出生/复活点与飞行引用必须先解除或迁移。旧存档中的玩家及返回落点迁移到指定位置；地图旧名永久保留，不能复用。地图删除先加入草稿，保存构建后生效。'),field('需要删除的地图',source),field('旧存档迁移到地图',target),field('迁移落点 X',x),field('迁移落点 Y',y),btn('将地图删除加入草稿',async()=>{
       form.inert=true;modes.disabled=true;try{
         const op={action:'delete',table:'maps',id:source.value,fallback:{map:target.value,x:Number(x.value),y:Number(y.value)}};
         const candidate={operations:[...clone(value.operations),op]};
         await api('content-preview',{plan:{summary:'删除地图并迁移旧存档',operations:[{tool:'content.batch',target:'project',args_json:JSON.stringify(candidate)}]},context:{table:'project',id:'content',value:{operations:[]},revision}});
         change(()=>{value=candidate;});baseForm();message('地图删除已加入草稿；尚未写入项目，可撤销。旧存档将迁移到指定落点。');
       }finally{form.inert=false;modes.disabled=false;}
     }));if(!customMapNames().length)form.append(el('p','尚无可删除的自制地图。'));return;
   }
   if(mode==='map_identity'){
     top.hidden=true;const source=select(customMapNames()),newName=input('');localFormSnapshot=()=>({source:source.value,name:newName.value});restoreLocalForm=v=>restoreControls({source,name:newName},v);rememberForm();
     const help=el('p','迁移自制地图的标识，保留地图画面、区域位置和旧存档落点；同步连接、出入口、地图属性、遭遇、出生与复活点、飞行绑定及支持的脚本引用。先将手工修改加入本组草稿。原生地图暂不支持改名。');
     form.append(help,field('需要重命名的地图',source),field('新地图标识',newName),btn('重命名地图并迁移引用',async()=>{
       form.inert=true;modes.disabled=true;try{
         const op={action:'rename',table:'maps',id:source.value,new_id:newName.value.trim()};
         const candidate={operations:[...clone(value.operations),op]};
         const result=await api('content-preview',{plan:{summary:'地图重命名与引用迁移',operations:[{tool:'content.batch',target:'project',args_json:JSON.stringify(candidate)}]},context:{table:'project',id:'content',value:{operations:[]},revision}});
         change(()=>{value=candidate;});baseForm();message(`地图迁移已加入草稿：${result.drafts[0].changes.length} 项操作；保存构建后旧存档自动使用新地图。`);
       }finally{form.inert=false;modes.disabled=false;}
     }));if(!customMapNames().length)form.append(el('p','尚无自制地图，可先新建地图。'));return;
   }
   if(mode==='maps'){action.value='create';action.disabled=true;id.value='Studio_New_Map';editor=el('div');editor.className='authoring-fields';form.append(editor);const mapKind=select([['tiles','普通图块地图'],['cave','分层洞穴']]);const source=select(schema.map_templates,'PalletTown');mapKind.onchange=()=>{if(mapKind.value==='cave')source.value='MtMoon_1F';};const width=input(20,'number'),height=input(18,'number'),fill=input(12289,'number');localFormSnapshot=()=>({kind:mapKind.value,template:source.value,width:width.value,height:height.value,fill:fill.value});restoreLocalForm=v=>{mapKind.value=v.kind;source.value=v.template;width.value=v.width;height.value=v.height;fill.value=v.fill;if(!mapKind.value||!source.value)throw Error('备份的地图类型或素材模板不可用，请导出核对');};rememberForm();editor.append(field('地图制作类型',mapKind),field('素材模板地图',source),field('新地图宽度',width),field('新地图高度',height),field('填充图块（含碰撞与高度）',fill),el('p','创建空白地图并加入本组草稿，可继续添加地图事件和剧情；可从待保存内容直接打开画布绘制，最后整组保存。'),btn('加入草稿',()=>{add({action:'create',table:'maps',id:id.value.trim(),value:{template_map:source.value,width:Number(width.value),height:Number(height.value),fill:Number(fill.value),...(mapKind.value==='cave'?{source_document:globalThis.StudioCave.newDocument(id.value.trim(),Number(width.value),Number(height.value))}:{})}});rememberForm();}));return;}
   const templates=['events','map_movements'].includes(mode)?mapNames():mode==='states'?[...new Set([...(schema.state_options||[]).map(s=>s.id).filter(id=>!value.operations.some(o=>o.table==='states'&&o.action==='rename'&&o.id===id)),...names(mode)])]:names(mode);template=select(templates);template.id='authoring-template';if(mode==='movements')template.value=names(mode).find(n=>n.startsWith('Common_Movement_'))||template.value;if(mode==='moves')template.value='TACKLE';if(mode==='items')template.value='POTION';form.append(field(['events','map_movements'].includes(mode)?'选择地图':'模板 / 已有内容',template));
   form.append(btn('载入选中内容',async()=>{form.inert=true;modes.disabled=true;disposeAudio();editor.replaceChildren(el('p','载入中…'));try{if(mode==='map_movements'){id.value=template.value;const local=pending(mode,id.value);action.value=names(mode).includes(id.value)?'put':'create';record=clone(local||(names(mode).includes(id.value)?(await api('authoring-record',{table:mode,id:id.value,operations:value.operations})).value:{}));drawMapMovements();return;}if(mode==='events'){id.value=template.value;action.value='put';events=clone((value.operations.some(o=>o.action==='rename')?(await api('authoring-record',{table:'events',id:id.value,operations:value.operations})).value:null)||pending('events',id.value)||(pending('maps',id.value)&&!schema.maps.includes(id.value)?emptyEvents():(await api('record?table=events&id='+encodeURIComponent(id.value))).value));renderNPCs();return;}
     if(action.value==='put'){id.value=template.value;if(mode==='states'&&!names('states').includes(id.value))action.value='create';}
     const local=value.operations.some(o=>o.action==='rename'||o.table==='abilities'&&o.action==='delete')&&['rematches','abilities','texts','scripts','states','encounters','starts','heal_locations','pokemon','trainers','items','moves'].includes(mode)?(await api('authoring-record',{table:mode,id:template.value,operations:value.operations})).value:pending(mode,template.value);recordEntry=local?template.value:id.value;record=local?clone(local):(await api('authoring-template?table='+mode+'&template='+encodeURIComponent(template.value)+'&id='+encodeURIComponent(id.value))).value;
     if(mode==='abilities')drawAbility();else if(mode==='movements')drawMovement();else if(mode==='audio')drawAudio();else if(mode==='starts')drawStart();else if(mode==='heal_locations')drawHealing();else if(mode==='states')drawState();else if(mode==='texts')drawText();else if(mode==='scripts')drawScript();else if(mode==='rematches')drawRematches();else if(mode==='trainers')drawTrainer();else if(mode==='items')drawItem();else if(mode==='moves')drawMove();else if(mode==='pokemon')drawPokemon();else drawEncounters();
   }finally{rememberForm();form.inert=false;modes.disabled=false;}}));editor=el('div');editor.className='authoring-fields';form.append(editor);
   if(mode==='abilities'){record={name:'NEW ABILITY',description:'Boosts matching damage.',rules:[{kind:'damage_dealt',move_type:null,category:'any',hp_at_most:100,percent:150}]};drawAbility();}
   if(mode==='map_movements'){top.hidden=true;record={};editor.append(el('p','选择地图并载入，再新增或修改该地图的移动序列。'));}
   if(mode==='movements'){record=['walk_up','face_down','step_end'];drawMovement();}
   if(mode==='audio'){record={name:'新叫声',kind:'cry',rate:22050,samples:[0]};drawAudio();}
   if(mode==='states'){record={kind:'flag',label:'新剧情开关',description:''};drawState();}
   if(mode==='texts'){record='你好！$';drawText();}
   if(mode==='scripts'){recordEntry=id.value;record={gap:null,runnable:true,stmts:{[id.value]:[['lock',[]],['faceplayer',[]],['end',[]]]}};drawScript();}
   if(mode==='starts')editor.append(el('p','选择 firered（正式新游戏）或 johto（城都首次试玩），载入后编辑。读档和刷新位置恢复优先于出生点。'));
   if(mode==='heal_locations')editor.append(el('p','载入一个复活点模板，再设置目标地图、坐标与恢复剧情。脚本先恢复队伍，再设置复活点，之后全灭会返回这里。'));
   if(mode==='pokemon')editor.append(el('p','载入物种模板，统一编辑属性、图鉴、学习表、进化及资源来源。新物种追加编号，不改变已有物种的顺序。'));
   if(mode==='trainers')editor.append(el('p','选择训练师模板后载入，可修改队伍并以新标识加入游戏。'));
   if(mode==='events'){top.hidden=true;editor.append(el('p','选择地图后载入；可编辑 NPC、踩格触发、调查点和隐藏道具，并绑定本组新建脚本。'))}
   if(mode==='encounters'){id.setAttribute('list','authoring-maps');const dl=el('datalist');dl.id='authoring-maps';for(const m of mapNames()){const o=el('option');o.value=m;dl.append(o);}form.append(dl);record={rate:20,mons:Array.from({length:12},()=>({species:'PIDGEY',min_level:3,max_level:5}))};drawEncounters();}
   rememberForm();
 }
 function submit(){if(mode==='scripts')for(const steps of Object.values(record.stmts))for(const [cmd,args] of steps){if(['special','specialvar'].includes(cmd)&&!(schema.script_services?.names||[]).includes(args.at(-1)))throw Error('未知或尚未实现的场景服务：'+args.at(-1));}
 if(mode==='moves'||mode==='items')record.name=id.value.trim();add({action:mode==='events'?'put':action.value,table:mode,id:id.value.trim(),value:clone(mode==='events'?events:record)});rememberForm();}
 async function loadMapSettings(mapId,recovered=null){
   const request=++settingsLoad;
   editor.replaceChildren(el('p','载入地图属性…'));form.inert=true;modes.disabled=true;
   try{const settings=recovered||(hasMapRenames()?(await api('authoring-record',{table:'map_settings',id:mapId,operations:value.operations})).value:null)||pending('map_settings',mapId)||(schema.maps.includes(mapId)?(await api('content?table=map_settings&id='+encodeURIComponent(mapId))).value:{music:null});if(request!==settingsLoad)return;id.value=mapId;record=clone(settings);editor.replaceChildren();
     const choices=[['','沿用原地图 / 素材模板默认音乐'],['MUS_NONE','无音乐'],...schema.map_music_options.filter(n=>n!=='MUS_NONE'),...names('audio').filter(n=>(pending('audio',n)?.kind||schema.audio_kinds?.[n])==='bgm')];
     const music=select(choices,record.music??'');music.onchange=()=>record.music=music.value||null;
     editor.append(field('地图背景音乐',music));
     const shown=input(record.display_name??''),measure=el('p');shown.placeholder='留空沿用默认名称';
     const measureName=()=>{const chars=[...shown.value],known=chars.every(c=>schema.ui_font?.[c]);const width=chars.reduce((n,c)=>n+(schema.ui_font?.[c]?.width||0),0);measure.textContent=!shown.value?'进入地图时使用默认名称；内部标识和连接保持不变。':known?`名称宽度 ${width} / 104 像素；保留输入的大小写。`:'当前游戏字体不支持其中的字符，请使用可打印拉丁字符。';};
     shown.oninput=()=>{record.display_name=shown.value||null;measureName();};measureName();
     editor.append(field('地图显示名称',shown),measure);
     for(const [key,label] of [['map_type','地图类型'],['battle_scene','战斗场景'],['weather','地图天气'],['battle_weather','战斗天气']]){
       const input=select([['',key==='weather'?'默认（无天气）':key==='battle_weather'?'默认（不影响战斗）':'沿用原地图 / 素材模板默认'],...(schema.map_setting_options?.[key]||[]).map(v=>key==='weather'?[v,({WEATHER_NONE:'无天气',WEATHER_SUNNY:'晴天',WEATHER_RAIN:'雨',WEATHER_SNOW:'雪',WEATHER_FOG_HORIZONTAL:'雾',WEATHER_SANDSTORM:'沙尘',WEATHER_SHADE:'阴影',WEATHER_DROUGHT:'强光'})[v]||v]:key==='battle_weather'?[v,({none:'不影响战斗',field:'跟随地图天气',rain:'雨',sun:'大晴天',sandstorm:'沙暴',hail:'冰雹'})[v]||v]:v)],record[key]??'');
       input.onchange=()=>record[key]=input.value||null;editor.append(field(label,input));
     }
     for(const [key,label] of [['allow_running','允许跑步'],['allow_cycling','允许骑车'],['requires_flash','洞穴照明'],['allow_escaping','允许挖洞与离洞绳']]){
       const input=select([['','沿用原地图 / 素材模板默认'],['true',key==='requires_flash'?'需要闪光照明':'允许'],['false',key==='requires_flash'?'正常照明':'禁止']],record[key]==null?'':String(record[key]));
       input.onchange=()=>record[key]=input.value===''?null:input.value==='true';editor.append(field(label,input));
     }
     const escapeMode=select([['auto','记录的入口'],['fixed','指定出口']],record.escape_target?'fixed':'auto'),escapeMap=select(mapNames(),record.escape_target?.map||mapId),escapeX=input(record.escape_target?.x??0,'number'),escapeY=input(record.escape_target?.y??0,'number');
     const syncEscape=()=>{const fixed=escapeMode.value==='fixed';escapeMap.disabled=escapeX.disabled=escapeY.disabled=!fixed;record.escape_target=fixed?{map:escapeMap.value,x:Number(escapeX.value),y:Number(escapeY.value)}:null;};
     for(const control of [escapeMode,escapeMap,escapeX,escapeY])control.onchange=syncEscape;
     escapeMap.disabled=escapeX.disabled=escapeY.disabled=escapeMode.value!=='fixed';
     editor.append(field('离洞返回方式',escapeMode),field('离洞目标地图',escapeMap),field('离洞目标 X',escapeX),field('离洞目标 Y',escapeY));
     drawMapCallbackSettings(editor);
     editor.append(el('p','沿用默认使用原地图或素材模板的配置。音乐可引用同组草稿；天气作用于野外画面，地图脚本可以临时覆盖；切换地图恢复目的地天气。未配置天气时显示正常画面。战斗天气可独立配置；跟随地图时雨对应雨、雪对应冰雹、沙尘对应沙暴、强光对应大晴天，普通晴天和雾不改变战斗。地图类型影响场景规则，跑步和骑车仍受角色状态与地形限制。需要闪光照明的地图会显示暗区；使用闪光仍遵循原有徽章和招式要求，返回室外后需要重新照明。'),btn('加入草稿',()=>{add({action:'put',table:'map_settings',id:mapId,value:clone(record)});rememberForm();}));
     rememberForm();
   }catch(e){message(e.message);}finally{if(request===settingsLoad){form.inert=false;modes.disabled=false;}}
 }
 function drawMapCallbackSettings(host){
   const box=el('details'),body=el('div');box.append(el('summary','地图自动脚本'),el('p','沿用原生、停用或绑定自定义脚本。条件表从上到下匹配；逐帧脚本应修改条件变量，避免重复触发。'),body);host.append(box);
   const phases=[['on_transition','进入地图（生成 NPC 前）'],['on_load','载入地图'],['on_resume','恢复场景'],['on_return_to_field','返回野外'],['on_frame','逐帧条件'],['on_warp_into_map','传送落地条件']];
   const scripts=()=>[['','请选择脚本'],...names('scripts')];
   function draw(){body.replaceChildren();for(const [tag,label]of phases){
     const conditional=['on_frame','on_warp_into_map'].includes(tag),bindings=record.callbacks||{},own=Object.hasOwn(bindings,tag),binding=bindings[tag],row=el('fieldset'),mode=select([['inherit','沿用原生'],['disabled','停用'],['custom','自定义']],!own?'inherit':binding===null?'disabled':'custom');row.append(el('legend',label),field(label+'模式',mode));
     mode.onchange=()=>{record.callbacks??={};if(mode.value==='inherit')delete record.callbacks[tag];else record.callbacks[tag]=mode.value==='disabled'?null:conditional?[]:'';draw();};
     if(own&&binding!==null){
       if(!conditional){const target=select(scripts(),binding);target.onchange=()=>record.callbacks[tag]=target.value;row.append(field(label+'脚本',target));}
       else{for(const [i,condition]of binding.entries()){
         const fields=el('div'),variable=input(condition.var),compare=input(condition.value),target=select(scripts(),condition.script);
         variable.oninput=()=>condition.var=variable.value;compare.oninput=()=>condition.value=/^[0-9]+$/.test(compare.value)?Number(compare.value):compare.value;target.onchange=()=>condition.script=target.value;
         fields.append(field(`${label} ${i+1} 变量`,variable),field(`${label} ${i+1} 等于`,compare),field(`${label} ${i+1} 脚本`,target),btn('上移条件',()=>{if(i){[binding[i-1],binding[i]]=[binding[i],binding[i-1]];draw();}}),btn('删除条件',()=>{binding.splice(i,1);draw();}));row.append(fields);
       }const add=btn('添加条件',()=>{binding.push({var:'VAR_TEMP_0',value:0,script:''});draw();});add.disabled=binding.length>=64;row.append(add);}
     }body.append(row);
   }}draw();
 }

 async function editMapSettings(mapId){settingsMap=mapId;mode='map_settings';modes.value=mode;await baseForm();}
 let audioUrl=null,audioPreview=null,audioPlayer=null;
 function stopAudio(){audioPreview?.stop();audioPlayer?.pause();}
 function disposeAudio(){audioPreview?.dispose();audioPreview=null;audioPlayer?.pause();audioPlayer=null;if(audioUrl){URL.revokeObjectURL(audioUrl);audioUrl=null;}}
 function drawAudio(){
   disposeAudio();editor.replaceChildren();
   const name=input(record.name);name.oninput=()=>record.name=name.value;const kind=select([['cry','宝可梦叫声'],['sfx','音效'],['bgm','背景音乐']],record.kind);kind.onchange=()=>{if(record.kind==='bgm'&&kind.value!=='bgm'){if(record.channels===2)record.samples=record.samples.filter((_,i)=>i%2===0).map((v,i)=>Math.trunc((v+record.samples[i*2+1])/2));for(const k of ['channels','loop_start','loop_end','volume'])delete record[k];}record.kind=kind.value;if(record.kind==='bgm')Object.assign(record,{channels:1,loop_start:0,loop_end:record.samples.length,volume:127});drawAudio();};
   const file=input('','file');file.accept='.wav,audio/wav';
   file.onchange=async()=>{form.inert=true;modes.disabled=true;try{const f=file.files[0];if(!f)return;if(f.size>(record.kind==='bgm'?24000000:1000000))throw Error('WAV 超过当前用途的大小限制');const encoded=await new Promise((resolve,reject)=>{const r=new FileReader();r.onload=()=>resolve(r.result.split(',')[1]);r.onerror=reject;r.readAsDataURL(f);});const imported=(await api('audio-import',{name:record.name,kind:record.kind,wav:encoded})).value;record=imported;drawAudio();message('WAV 已导入表单；加入草稿后可绑定叫声、脚本音效或背景音乐。');persistForm();}catch(e){message(e.message);}finally{form.inert=false;modes.disabled=false;}};
   editor.append(field('音频名称',name),field('音频用途',kind),field('导入 WAV',file),el('p',`${record.rate} Hz · ${record.channels||1} 声道 · ${(record.samples.length/(record.channels||1)/record.rate).toFixed(3)} 秒`));
   if(record.kind==='bgm'){for(const [k,label,max] of [['loop_start','循环起点（采样帧）',record.samples.length/record.channels-1],['loop_end','循环终点（采样帧）',record.samples.length/record.channels],['volume','音乐音量',127]]){const n=input(record[k],'number');n.min=0;n.max=max;n.step=1;n.oninput=()=>{record[k]=Number(n.value);audioPreview?.stop('参数已改变，请重新试听');};editor.append(field(label,n));}editor.append(el('p','前奏播放一次；到循环终点后回到起点。采样帧 ÷ 采样率 = 秒。'));}
   const channels=record.channels||1;
   const buffer=new ArrayBuffer(44+record.samples.length*2),data=new DataView(buffer),text=(offset,s)=>{for(let i=0;i<s.length;i++)data.setUint8(offset+i,s.charCodeAt(i));};
   text(0,'RIFF');data.setUint32(4,buffer.byteLength-8,true);text(8,'WAVEfmt ');data.setUint32(16,16,true);data.setUint16(20,1,true);data.setUint16(22,channels,true);data.setUint32(24,record.rate,true);data.setUint32(28,record.rate*2*channels,true);data.setUint16(32,2*channels,true);data.setUint16(34,16,true);text(36,'data');data.setUint32(40,record.samples.length*2,true);record.samples.forEach((v,i)=>data.setInt16(44+i*2,v,true));
   const player=el('audio');player.controls=true;player.setAttribute('aria-label','音频试听');audioUrl=URL.createObjectURL(new Blob([buffer],{type:'audio/wav'}));player.src=audioUrl;audioPlayer=player;player.onplay=()=>audioPreview?.stop();editor.append(player);if(record.kind==='bgm'){audioPreview=createMusicPreview(()=>record,()=>player.pause());editor.append(audioPreview.element);}editor.append(el('p','音乐支持最长 120 秒、保留立体声；叫声和音效最多 10 秒，转为单声道。音乐由 playbgm 触发。上方音频条播放完整源文件；循环试听按游戏中的循环点和音量播放。'),btn('加入草稿',()=>add({action:action.value,table:'audio',id:id.value.trim(),value:clone(record)})));
 }
 function drawStart(){editor.replaceChildren();const fields=el('div');fields.className='fields';const enabled=input('','checkbox');enabled.checked=record.enabled;enabled.onchange=()=>record.enabled=enabled.checked;fields.append(field('启用自定义出生点',enabled));
   const map=select(mapNames().filter(v=>id.value!=='johto'||v.startsWith('Johto_')),record.map);map.onchange=()=>record.map=map.value;fields.append(field('出生地图',map));for(const k of ['x','y']){const f=input(record[k],'number');f.oninput=()=>record[k]=Number(f.value);fields.append(field('出生 '+k.toUpperCase(),f));}
   const facing=select([['down','向下'],['up','向上'],['left','向左'],['right','向右']],record.facing);facing.onchange=()=>record.facing=facing.value;fields.append(field('初始朝向',facing));const heal=select([['','沿用原有复活点'],...names('heal_locations')],record.heal_location||'');heal.onchange=()=>record.heal_location=heal.value||null;fields.append(field('初始复活点',heal));
   const money=input(record.money??'','number');money.min=0;money.max=999999;money.oninput=()=>record.money=money.value===''?null:Number(money.value);fields.append(field('初始资金（留空沿用默认）',money));editor.append(fields);
   const choices=k=>[...new Set([...(schema[k]||[]),...names(k==='species'?'pokemon':k)])].filter(v=>v!=='NONE');
   for(const [key,title]of [['party','初始队伍'],['bag','初始背包']]){
     const box=el('section');box.className='authoring-script';box.append(el('h3',title));const custom=input('','checkbox');custom.checked=record[key]!=null;custom.onchange=()=>{record[key]=custom.checked?[]:null;drawStart();};box.append(field('自定义'+title,custom));
     if(record[key]!=null){record[key].forEach((row,i)=>{const line=el('div');line.className='fields';
       const chosen=select(choices(key==='party'?'species':'items'),row[key==='party'?'species':'item']);chosen.onchange=()=>row[key==='party'?'species':'item']=chosen.value;line.append(field(title+' '+(i+1)+(key==='party'?' 物种':' 道具'),chosen));
       const n=input(row[key==='party'?'level':'quantity'],'number');n.min=1;n.max=key==='party'?100:999;n.oninput=()=>row[key==='party'?'level':'quantity']=Number(n.value);line.append(field(title+' '+(i+1)+(key==='party'?' 等级':' 数量'),n));
       if(key==='party'){const held=select(['',...choices('items')],row.held_item||'');held.onchange=()=>row.held_item=held.value||null;line.append(field('队员 '+(i+1)+' 携带道具',held));const automatic=input('','checkbox');automatic.checked=row.moves==null;automatic.onchange=()=>{row.moves=automatic.checked?null:[];drawStart();};line.append(field('队员 '+(i+1)+' 按等级学习招式',automatic));if(row.moves!=null)for(let j=0;j<4;j++){const move=select(['',...choices('moves')],row.moves[j]||'');move.onchange=()=>{row.moves[j]=move.value;};line.append(field('队员 '+(i+1)+' 招式 '+(j+1),move));}}
       line.append(btn('移除'+title+' '+(i+1),()=>{record[key].splice(i,1);drawStart();}));box.append(line);
     });const addRow=btn('添加'+(key==='party'?'初始队员':'初始道具'),()=>{record[key].push(key==='party'?{species:'PIDGEY',level:5,moves:null,held_item:null}:{item:'POTION',quantity:1});drawStart();});addRow.disabled=key==='party'&&record[key].length>=6;box.append(addRow,el('p','启用自定义后，空列表表示清空；取消勾选则沿用原有内容。'));}editor.append(box);
   }
   editor.append(el('p','启用出生点配置后，正式新游戏在开场结束时应用上述设置；已有正式存档保留自己的进度。城都刷新检查点只恢复位置，不保存背包与队伍。'),btn('加入草稿',()=>{for(const mon of record.party||[])if(mon.moves)mon.moves=mon.moves.filter(Boolean);submit();}));
 }
 function drawHealing(){editor.replaceChildren();const fields=el('div');fields.className='fields';
   for(const [key,title]of [['map','野外定位地图'],['center','复活目标地图']]){const choice=select(mapNames(),record[key]);choice.onchange=()=>record[key]=choice.value;fields.append(field(title,choice));}
   for(const [key,title]of [['x','野外定位 X'],['y','野外定位 Y']]){const f=input(record[key],'number');f.oninput=()=>record[key]=Number(f.value);fields.append(field(title,f));}
   record.respawn??=[7,4];for(let i=0;i<2;i++){const f=input(record.respawn[i],'number');f.oninput=()=>record.respawn[i]=Number(f.value);fields.append(field('复活 '+(i?'Y':'X'),f));}
   const healer=input(record.healer||'');healer.oninput=()=>record.healer=healer.value||null;fields.append(field('治疗者 NPC 标识（可留空）',healer));
   const recovery=select([['__native__','沿用原有护士 / 妈妈演出'],['','不播放恢复剧情'],...names('scripts')],record.recovery_script??'__native__');recovery.onchange=()=>record.recovery_script=recovery.value==='__native__'?null:recovery.value;fields.append(field('复活后脚本',recovery));
   editor.append(fields,el('p','在 NPC 的脚本中执行 special HealPlayerParty 恢复队伍，再执行 setrespawn HEAL_LOCATION_'+id.value+' 设置复活点。保存会保留所选点的标识；地图和坐标在这里维护。'),btn('加入草稿',submit));
 }
 function drawState(){editor.replaceChildren();
   const fields=el('div');fields.className='fields';
   const kind=select([['flag','开关（FLAG_）'],['variable','变量（VAR_）']],record.kind);kind.onchange=()=>{record.kind=kind.value;id.value=id.value.replace(/^(FLAG|VAR)_/,kind.value==='flag'?'FLAG_':'VAR_');};fields.append(field('状态类型',kind));
   const label=input(record.label);label.oninput=()=>record.label=label.value;fields.append(field('状态名称',label));
   const description=el('textarea');description.value=record.description;description.oninput=()=>record.description=description.value;fields.append(field('用途说明',description));editor.append(fields);
   editor.append(el('p','此处管理状态标识与说明，不修改玩家存档。新自定义开关默认关闭、变量默认 0；通过事件脚本设置。VAR_TEMP_ 随地图切换清空，特殊变量遵循引擎规则。'));
   const newName=input('');editor.append(field('新状态标识',newName),btn('重命名并迁移引用',async()=>{
     const op={action:'rename',table:'states',id:id.value.trim(),new_id:newName.value.trim()};
     await api('authoring-references',{id:op.new_id,operations:[...value.operations,op]});
     change(()=>value.operations.push(op));message('重命名已加入草稿；保存将同步引用，构建后读取旧存档时迁移状态。');
   }),el('p','重命名保留旧存档别名；原名称不能重新使用。原生引擎状态、临时和特殊状态暂不支持。'));
   const refs=el('div');refs.className='authoring-state-references';
   editor.append(btn('查找引用（含草稿）',async()=>{const data=await api('authoring-references',{id:id.value.trim(),operations:value.operations});refs.replaceChildren(el('h3',`${data.references.length} 处引用`));for(const r of data.references)refs.append(el('p',`${r.table||r.source} ${r.id??''} · ${(r.path||[]).join(' → ')}`));if(!data.references.length)refs.append(el('p','没有找到引用。'));}),refs,btn('加入草稿',submit),btn('删除状态定义',()=>{add({action:'delete',table:'states',id:id.value.trim()});message('删除已加入草稿；保存前会检查所有引用。');}));
 }
 function drawItem(){editor.replaceChildren();if(customItems().includes(id.value.trim()))drawNarrativeRename();const fields=el('div');fields.className='fields';
   for(const [key,title,type]of [['display','显示名称','text'],['price','价格','number']]){const f=input(record[key],type);f.oninput=()=>record[key]=type==='number'?Number(f.value):f.value;fields.append(field(title,f));}
   const desc=el('textarea');desc.value=record.description;desc.oninput=()=>record.description=desc.value;fields.append(field('道具说明',desc));const icons=select(schema.item_options.icons,record.icon_source);icons.onchange=()=>record.icon_source=icons.value;fields.append(field('图标来源',icons));
   const defaults={repel:{kind:'repel',steps:100,consume:true},escape:{kind:'escape',all_maps:false,maps:[],consume:true},level_up:{kind:'level_up',consume:true},teach:{kind:'teach',move_name:'TACKLE',all_species:true,species:[],consume:true},evolution:{kind:'evolution',consume:true,force:true},ball:{kind:'ball',base:10,bonus:30,rule:'fixed',guaranteed:false,art_source:'POKE_BALL'},none:{kind:'none'},heal:{kind:'heal',amount:20,full:false,cure_all:false},cure:{kind:'cure',status:'ALL'},revive:{kind:'revive',full:false},pp:{kind:'pp',amount:10,full:false,all:false},vitamin:{kind:'vitamin',stat:0},pp_up:{kind:'pp_up',max:false},x_stat:{kind:'x_stat',stat:'attack'}};
   const kinds=select([['repel','驱虫效果'],['escape','返回入口'],['level_up','提升一级'],['teach','学习招式'],['evolution','道具进化'],['ball','精灵球捕获'],['none','无主动使用效果'],['heal','恢复 HP'],['cure','解除异常状态'],['revive','复活'],['pp','恢复 PP'],['vitamin','提升努力值'],['pp_up','提升 PP 上限'],['x_stat','战斗能力提升']],record.studio_effect.kind);kinds.onchange=()=>{record.studio_effect=clone(defaults[kinds.value]);drawItem();};fields.append(field('使用效果',kinds));
   const rule=record.studio_effect;for(const key of Object.keys(rule).filter(k=>k!=='kind')){let f;const labels={steps:'持续步数',all_maps:'允许所有有返回点的地图',maps:'允许地图（可多选）',move_name:'教授招式',all_species:'所有物种均可学习',species:'兼容物种（可多选）',consume:'成功后消耗道具',force:'进化不可取消',base:'基础倍率（十分之一倍）',bonus:'条件倍率 / 上限',rule:'倍率规则',guaranteed:'必定捕获（野生战斗）',art_source:'投球动画来源',amount:'恢复数量',full:'完全恢复',cure_all:'同时解除所有异常',all:'全部招式',max:'直接提升到最高',status:'解除状态',stat:'提升属性'};
     if(key==='move_name'){f=select(names('moves'),rule[key]);f.onchange=()=>rule[key]=f.value;}
     else if(key==='species'||key==='maps'){f=select(key==='maps'?schema.maps:names('pokemon').filter(n=>n!=='NONE'));f.multiple=true;f.size=8;for(const o of f.options)o.selected=rule[key].includes(o.value);f.onchange=()=>rule[key]=Array.from(f.selectedOptions,o=>o.value);}
     else if(key==='rule'||key==='art_source'){f=select(key==='rule'?schema.item_options.ball_rules.map(k=>[k,({fixed:'固定倍率',net:'水 / 虫属性加成',nest:'低等级加成',repeat:'已捕获物种加成',timer:'随回合增加'})[k]||k]):schema.item_options.ball_art,rule[key]);f.onchange=()=>rule[key]=f.value;}
     else if(key==='status'||key==='stat'){const choices=key==='status'?schema.item_options.statuses:rule.kind==='vitamin'?[[0,'HP'],[1,'攻击'],[2,'防御'],[3,'速度'],[4,'特攻'],[5,'特防']]:schema.item_options.stats;f=select(choices,rule[key]);f.onchange=()=>rule[key]=rule.kind==='vitamin'?Number(f.value):f.value;}
     else if(typeof rule[key]==='boolean'){f=input('','checkbox');f.checked=rule[key];f.onchange=()=>rule[key]=f.checked;}
     else{f=input(rule[key],'number');f.min=1;f.max=65535;f.oninput=()=>rule[key]=Number(f.value);}const wrapped=field(labels[key],f);if(key==='species'||key==='maps'){const chosen=el('small');const sync=()=>chosen.textContent=`已选 ${rule[key].length} 项：${rule[key].slice(0,4).join('、')||'无'}${rule[key].length>4?' …':''}`;const change=f.onchange;f.onchange=()=>{change();sync();};sync();wrapped.append(chosen);}fields.append(wrapped);
   }
   if(rule.kind==='evolution')editor.append(el('p','请在宝可梦的进化路线中选择 EVO_ITEM，并将参数设为 ITEM_ 加此道具标识。可将物种和道具加入同一组草稿。'));
   editor.append(fields,el('p','使用场景和背包分类由效果自动设置。精灵球倍率以十分之一倍计，10 为 1 倍。'));
   editor.append(el('h2','携带效果'),el('p','STUDIO_ 道具可添加携带规则，可选择实际回复后消耗。移除或交换后按当前持有道具生效。回合末回复在特性之后、中毒之前；受击回复在普通招式扣血后，替身、未命中和濒死不触发；固定伤害不受倍率影响。最多 8 条。'));
   const consume=input('','checkbox');consume.checked=!!record.studio_held_consume;consume.onchange=()=>record.studio_held_consume=consume.checked;editor.append(field('携带回复成功后消耗道具',consume));
   const held=record.studio_held||[];
   held.forEach((r,i)=>{const row=el('section');row.className='ability-rule';row.append(el('h3','携带规则 '+(i+1)));const fs=el('div');fs.className='fields';row.append(fs);
     const kind=select([['damage_dealt','造成伤害'],['damage_taken','受到伤害'],['turn_end_heal','回合末回复'],['after_hit_heal','受击后回复']],r.kind);kind.onchange=()=>{held[i]=['turn_end_heal','after_hit_heal'].includes(kind.value)?{kind:kind.value,hp_at_most:100,percent:10,...(r.self_status?{self_status:r.self_status}:{})}:{kind:kind.value,hp_at_most:r.hp_at_most||100,percent:['damage_dealt','damage_taken'].includes(r.kind)?r.percent:150,move_type:r.move_type||null,category:r.category||'any',...(['damage_dealt','damage_taken'].includes(r.kind)&&r.weather?{weather:r.weather}:{}),...(r.self_status?{self_status:r.self_status}:{}),...(['damage_dealt','damage_taken'].includes(r.kind)&&r.opponent_status?{opponent_status:r.opponent_status}:{}),...(['damage_dealt','damage_taken'].includes(r.kind)?damageOpponentHpCopy(r):{})};drawItem();};fs.append(field(`携带规则 ${i+1} 时机`,kind));
     if(['turn_end_heal','after_hit_heal'].includes(r.kind))fs.append(damageStatusField(r,`携带规则 ${i+1} 自身状态条件`));
     if(!['turn_end_heal','after_hit_heal'].includes(r.kind))fs.append(damageWeatherField(r,`携带规则 ${i+1} 天气条件`),damageStatusField(r,`携带规则 ${i+1} 自身状态条件`),damageStatusField(r,`携带规则 ${i+1} 对手状态条件`,'opponent_status'),...damageOpponentHpFields(r,`携带规则 ${i+1}`));
     if(!['turn_end_heal','after_hit_heal'].includes(r.kind))for(const [key,label,options]of [['move_type','招式属性',[['','任意'],...schema.pokemon_options.types]],['category','招式类别',[['any','任意'],['physical','物理'],['special','特殊']]]]){const f=select(options,r[key]??'');f.onchange=()=>r[key]=f.value||null;fs.append(field(`携带规则 ${i+1} ${label}`,f));}
     for(const [key,label,max]of [['hp_at_most','HP 不高于 (%)',100],['percent',['turn_end_heal','after_hit_heal'].includes(r.kind)?'回复最大 HP (%)':'伤害倍率 (%)',['turn_end_heal','after_hit_heal'].includes(r.kind)?100:400]]){const f=input(r[key],'number');f.min=1;f.max=max;f.oninput=()=>r[key]=Number(f.value);fs.append(field(`携带规则 ${i+1} ${label}`,f));}
     row.append(btn('上移携带规则',()=>{if(i){[held[i-1],held[i]]=[held[i],held[i-1]];drawItem();}}),btn('删除携带规则',()=>{held.splice(i,1);drawItem();}));editor.append(row);
   });editor.append(btn('＋ 携带规则',()=>{record.studio_held??=[];record.studio_held.push({kind:'turn_end_heal',hp_at_most:100,percent:10});drawItem();}),btn('加入草稿',()=>{submit();drawItem();}));
 }
 function drawMove(){editor.replaceChildren();const display=input(record.display_name||'');display.maxLength=12;display.setAttribute('aria-label','招式显示名称');display.placeholder='留空使用默认名称';display.oninput=()=>record.display_name=display.value||null;editor.append(field('招式显示名称',display),el('p','最多 12 个游戏字体字符、72 像素；内部标识、配招与动画引用保持。'));if(customMoves().includes(id.value.trim()))drawNarrativeRename();const fields=el('div');fields.className='fields';
   for(const [key,title,lo,hi]of [['power','威力',0,255],['accuracy','命中率（0 = 必中）',0,100],['pp','PP',1,255],['secondary_effect_chance','追加效果概率',0,100],['priority','优先级',-128,127]]){const f=input(record[key],'number');f.min=lo;f.max=hi;f.oninput=()=>record[key]=Number(f.value);fields.append(field(title,f));}
   const opts=schema.move_options;for(const [key,title,values]of [['move_type','属性',Object.keys(opts.types)],['effect','战斗效果',opts.effects],['animation_source','动画来源',animationNames()],['target','目标',[[0,'选中目标'],[1,'依效果决定'],[2,'自身或目标'],[4,'随机敌人'],[8,'双方敌人'],[16,'自身'],[32,'其他所有人'],[64,'场地']]]]){const f=select(values,record[key]);f.onchange=()=>{record[key]=key==='target'?Number(f.value):f.value;if(key==='move_type')record.type_id=opts.types[f.value];};fields.append(field(title,f));}
   for(const [key,title]of [['protect_affected','受守住影响'],['makes_contact','接触招式'],['target_user','作用于自身'],['magic_coat','可被魔法反射'],['snatch','可被抢夺'],['mirror_move','可被鹦鹉学舌'],['kings_rock','王者之证生效']]){const f=input('','checkbox');f.checked=record[key];f.onchange=()=>record[key]=f.checked;fields.append(field(title,f));}
   const description=el('textarea');description.rows=4;description.value=record.description||'';description.setAttribute('aria-label','招式说明');description.oninput=()=>record.description=description.value||null;fields.append(field('招式说明（最多 4 行，每行 104 像素；留空恢复默认）',description));
   editor.append(fields);drawMoveSequence();
   editor.append(el('p','使用已注册战斗效果及动画。部分特殊招式仍有名称相关逻辑；复制这些招式不等于复制全部特殊行为。'),btn('加入草稿',()=>{submit();drawMove();}));
 }
 let activeMovePreview=null,movePreviewRequest=0;
 async function sendMovePreview(){
   const target=activeMovePreview,steps=clone(record.animation_steps),request=++movePreviewRequest;
   try{
     const ids=[...new Set(steps.filter(s=>s.kind==='custom_particle').map(s=>s.asset))];
     const assets={tilesets:await Promise.all(ids.map(async id=>clone(pending('assets',id)||(await api('asset?id='+encodeURIComponent(id))).value)))};
     if(request===movePreviewRequest&&target?.isConnected)target.contentWindow.postMessage({type:'studio-animation-preview',steps,assets:clone(assets)},location.origin);
   }catch(e){if(request===movePreviewRequest&&target?.isConnected)target.contentWindow.postMessage({type:'studio-animation-preview-error',message:String(e.message||e)},location.origin);}
 }
 window.addEventListener('message',event=>{if(activeMovePreview?.isConnected&&event.origin===location.origin&&event.source===activeMovePreview.contentWindow&&event.data?.type==='studio-animation-ready')sendMovePreview();});
 function drawMoveSequence(){
   const pane=el('section');pane.className='ability-rule';pane.append(el('h3','招式动画步骤'));
   const enabled=input('','checkbox');enabled.checked=Array.isArray(record.animation_steps);enabled.onchange=()=>{if(enabled.checked)record.animation_steps=[{kind:'particle',preset:'hit',side:'target'}];else delete record.animation_steps;drawMove();};pane.append(field('启用自制动画序列',enabled));
   if(enabled.checked){
     pane.append(el('p','按顺序生成粒子；延时允许粒子重叠，等待会等当前粒子结束。可预览未保存步骤，保存并构建后应用到游戏。'));
     const preview=el('iframe');preview.title='招式动画预览';preview.style.cssText='width:100%;max-width:520px;height:510px;border:1px solid #354b57;display:none';
     activeMovePreview=preview;let opened=false;
     pane.append(btn('预览动画',()=>{if(!opened){opened=true;preview.style.display='block';preview.src='./animation-preview.html?studio_animation_preview=1';}else sendMovePreview();}),preview);
     record.animation_steps.forEach((step,i)=>{
       const row=el('section');row.className='ability-rule';row.append(el('h4','步骤 '+(i+1)));const fields=el('div');fields.className='fields';row.append(fields);
       const kind=select([['particle','粒子'],['custom_particle','自制精灵'],['background','背景'],['palette','变色'],['delay','延时'],['wait','等待粒子结束']],step.kind);
       kind.onchange=()=>{record.animation_steps[i]=kind.value==='particle'?{kind:'particle',preset:'hit',side:'target'}:kind.value==='background'?{kind:'background',id:1,fade:true}:kind.value==='palette'?{kind:'palette',scope:'target',color:'#ffffff',start:0,end:8,delay:0}:kind.value==='delay'?{kind:'delay',frames:12}:kind.value==='custom_particle'?{kind:'custom_particle',asset:uiImages()[0]?.asset||'',sprite:uiImages()[0]?.sprite||'',side:'target',x:0,y:0,duration:24,frame_ticks:4}:{kind:'wait'};drawMove();};fields.append(field(`动画步骤 ${i+1} 类型`,kind));
       if(step.kind==='particle'){
         const preset=select(Object.entries(schema.move_options.animation_sequence.presets),step.preset);preset.onchange=()=>step.preset=preset.value;fields.append(field(`动画步骤 ${i+1} 粒子`,preset));
         const side=select([['attacker','使用者'],['target','目标']],step.side);side.onchange=()=>step.side=side.value;fields.append(field(`动画步骤 ${i+1} 锚点`,side));
       }else if(step.kind==='custom_particle'){
         const art=select([['','选择像素精灵'],...uiImages().map(s=>[s.asset+':'+s.sprite,s.name])],step.asset+':'+step.sprite);art.onchange=()=>{[step.asset,step.sprite]=art.value?art.value.split(':'):['',''];};fields.append(field(`动画步骤 ${i+1} 素材`,art));
         const side=select([['attacker','使用者'],['target','目标']],step.side);side.onchange=()=>step.side=side.value;fields.append(field(`动画步骤 ${i+1} 锚点`,side));
         for(const [key,label,min,max]of [['x','横向偏移',-128,128],['y','纵向偏移',-128,128],['duration','持续帧数',1,600],['frame_ticks','每帧图片停留',1,60]]){const f=input(step[key],'number');f.min=min;f.max=max;f.oninput=()=>step[key]=Number(f.value);fields.append(field(`动画步骤 ${i+1} ${label}`,f));}
       }else if(step.kind==='palette'){
         row.append(el('p','变色完成后继续后面的步骤，可添加延时保持。下一变色步骤接替当前效果，序列结束后恢复原色。队友选项仅在双打生效，可切换双打预览检查。'));
         const scope=select(Object.entries(schema.move_options.animation_sequence.palette.scopes),step.scope);scope.onchange=()=>step.scope=scope.value;fields.append(field(`动画步骤 ${i+1} 变色对象`,scope));
         const color=input(step.color,'color');color.oninput=()=>step.color=color.value;fields.append(field(`动画步骤 ${i+1} 颜色`,color));
         for(const [key,label,max]of [['start','起始强度',16],['end','结束强度',16],['delay','变色间隔',30]]){const f=input(step[key],'number');f.min=0;f.max=max;f.oninput=()=>step[key]=Number(f.value);fields.append(field(`动画步骤 ${i+1} ${label}`,f));}
       }else if(step.kind==='background'){
         row.append(el('p','背景保持到下一次切换或序列结束；可添加延时控制停留。结束时自动恢复场景。'));
         const bg=select(schema.move_options.animation_sequence.backgrounds.map(b=>[b.id,b.id===0?'恢复场景背景':b.name]),step.id);bg.onchange=()=>step.id=Number(bg.value);fields.append(field(`动画步骤 ${i+1} 背景`,bg));
         const fade=input('','checkbox');fade.checked=step.fade;fade.onchange=()=>step.fade=fade.checked;fields.append(field(`动画步骤 ${i+1} 淡入淡出`,fade));
       }else if(step.kind==='delay'){const frames=input(step.frames,'number');frames.min=1;frames.max=600;frames.oninput=()=>step.frames=Number(frames.value);fields.append(field(`动画步骤 ${i+1} 帧数`,frames));}
       row.append(btn('上移动画步骤',()=>{if(i){[record.animation_steps[i-1],record.animation_steps[i]]=[step,record.animation_steps[i-1]];drawMove();}}),btn('删除动画步骤',()=>{record.animation_steps.splice(i,1);drawMove();}));pane.append(row);
     });
     const add=btn('＋ 动画步骤',()=>{record.animation_steps.push({kind:'delay',frames:12});drawMove();});add.disabled=record.animation_steps.length>=64;pane.append(add);
   }
   editor.append(pane);
 }
 let uiPreviewTick=0,stopUiAnimation=()=>{};
 let uiScene='title',uiLoad=0,uiSelected=0,uiBundles=new Map();
 function uiImages(){let rows=[...(schema.ui_images||[])];for(const o of value.operations.filter(o=>o.table==='assets')){rows=rows.filter(r=>r.asset!==o.id);if(o.action!=='delete')for(const s of o.value?.sprites||[])rows.push({asset:o.id,sprite:s.id,name:o.value.name+' / '+s.name,width:s.width,height:s.height,frames:s.frames.length});}return rows;}
 async function uiBundle(asset){const draft=pending('assets',asset);if(draft)return draft;if(!uiBundles.has(asset))uiBundles.set(asset,(await api('asset?id='+encodeURIComponent(asset))).value);return uiBundles.get(asset);}
 function uiImage(l){const b=pending('assets',l.asset)||uiBundles.get(l.asset),s=b?.sprites.find(s=>s.id===l.sprite);return s?{...s,palette:b.palette}:null;}
 async function chooseUiImage(layer,row){form.inert=true;modes.disabled=true;try{await uiBundle(row.asset);delete layer.animation;Object.assign(layer,{asset:row.asset,sprite:row.sprite,frame:0,scale:1});layer.x=Math.min(layer.x,240-row.width);layer.y=Math.min(layer.y,160-row.height);drawUiScene();persistForm();}catch(e){message(e.message);}finally{form.inert=false;modes.disabled=false;}}

 async function loadUiScene(recovered=null){stopUiAnimation();const token=++uiLoad,sceneId=uiScene,sceneControl=form.querySelector('[aria-label="界面场景"]');form.inert=true;modes.disabled=true;if(sceneControl)sceneControl.disabled=true;try{
   const loaded=clone(recovered||pending('ui_scenes',sceneId)||(await api('content?table=ui_scenes&id='+sceneId)).value);
   if(token!==uiLoad||mode!=='ui_scenes'||sceneId!==uiScene)return;
   uiBundles=new Map();await Promise.all([...new Set((sceneId==='title'?loaded.layers.filter(l=>l.kind==='image'):loaded.frame?[loaded.frame]:[]).map(l=>l.asset))].map(uiBundle));
   if(token!==uiLoad||mode!=='ui_scenes'||sceneId!==uiScene)return;
   if(sceneId==='battle_hud')await loadHudImages();if(sceneId==='bag_menu')await loadBagImages();if(sceneId==='party_menu')partyArt=await loadPartyArt(schema.ui_party_menu);if(sceneId==='battle_actions')actionsArt=await loadPartyArt(schema.ui_battle_actions);if(sceneId==='shop')shopArt=await loadPartyArt(schema.ui_bag_menu);if(sceneId==='trainer_card')cardLayoutArt=(await api('authoring-npc-preview',{operations:value.operations})).card_assets;if(sceneId==='pc_storage')pcArt=await loadPartyArt(schema.ui_pc_storage);if(sceneId==='summary')summaryArt=await loadPartyArt(schema.ui_summary);
   if(token!==uiLoad||mode!=='ui_scenes'||sceneId!==uiScene)return;
   record=loaded;uiSelected=0;drawUiScene();rememberForm();
 }catch(e){if(recovered)throw e;message(e.message);}finally{if(token===uiLoad){form.inert=false;modes.disabled=false;if(sceneControl)sceneControl.disabled=false;}}}

 let cardLayoutArt={tilesets:[]};
 let actionsArt={},actionsView={mode:'normal',cursor:0};
 let shopArt={},shopView={kind:'normal',phase:'browse',side:'buy',part:'money'};
 let pcArt={},pcView={slot:0};
 let summaryArt={},summaryView={page:'info'};
 let partyArt={},partyView={layout:'single',slot:0,state:'selected'};
 let bagImages={};
 async function loadBagImages(){bagImages={};await Promise.all(Object.entries(schema.ui_bag_menu.images||{}).map(async([key,src])=>{const image=new Image();image.src=src;await image.decode();bagImages[key]=image;}));}
 function drawBagMenu(){editor.replaceChildren();const meta=schema.ui_bag_menu;
   const enabled=input('','checkbox');enabled.checked=record.enabled;enabled.onchange=()=>record.enabled=enabled.checked;editor.append(field('启用自定义背包',enabled),el('p','野外和战斗背包共用布局。拖动选中的组件；示例道具用于预览，游戏显示实际库存和说明。动作文字可以修改，动作功能沿用游戏规则。'));
   const layout=el('div');layout.className='start-menu-editor';const preview=el('div'),controls=el('div');layout.append(preview,controls);editor.append(layout);
   const canvas=el('canvas');canvas.width=240;canvas.height=160;canvas.style.cssText='width:100%;image-rendering:pixelated;touch-action:none';canvas.setAttribute('aria-label','背包布局画布');preview.append(canvas);
   const keys=Object.keys(meta.positions);uiSelected=Math.min(uiSelected,keys.length-1);const key=keys[uiSelected],p=record.positions[key];
   const chosen=select(keys.map(k=>[k,meta.positions[k]]),key);chosen.onchange=()=>{uiSelected=keys.indexOf(chosen.value);drawBagMenu();};controls.append(field('背包组件',chosen));
   const coords={},fields=el('div');fields.className='fields';for(const axis of ['x','y']){const f=input(p[axis],'number');f.oninput=()=>{p[axis]=Number(f.value);paint();};coords[axis]=f;fields.append(field(axis==='x'?'组件横坐标':'组件纵坐标',f));}
   for(const [key,title] of [['list_width','背包列表宽度'],['rows','背包可见行数'],['row_height','背包行高']]){const f=input(record[key],'number');f.oninput=()=>{record[key]=Number(f.value);paint();};fields.append(field(title,f));}controls.append(fields);
   const sample=select(['ITEMS','POKE_BALLS','TM_CASE','BERRY_POUCH','KEY_ITEMS']);sample.onchange=paint;preview.append(field('预览口袋',sample));const cursor=input(0,'range');cursor.min=0;cursor.max=8;cursor.step=1;cursor.oninput=paint;preview.append(field('预览选中行',cursor));
   const texts=el('div');texts.className='fields';for(const [group,label] of [['pockets','口袋'],['actions','动作']])for(const id of meta[group]){const f=input(record[group][id]);f.oninput=()=>{record[group][id]=f.value;paint();};texts.append(field(label+' '+id,f));}for(const [key,title] of [['cancel_label','背包关闭文字'],['close_description','背包关闭说明']]){const f=input(record[key]);f.oninput=()=>{record[key]=f.value;paint();};texts.append(field(title,f));}controls.append(texts);
   const colors=el('div');colors.className='fields';for(const [key,title] of Object.entries(meta.colors)){const f=input(record.colors[key],'color');f.oninput=()=>{record.colors[key]=f.value;paint();};colors.append(field('背包'+title,f));}controls.append(colors);editor.append(btn('加入草稿',submit));
   function text(ctx,line,x,y,ink,width){let used=0;for(const c of line){const g=schema.ui_font[c];if(!g)continue;if(used+g.width>width)break;for(let gy=0;gy<16;gy++)for(let gx=0;gx<16;gx++){const shade=g.pixels[gy*16+gx];if(shade===1||shade===2){ctx.fillStyle=shade===1?ink:record.colors.shadow;ctx.fillRect(x+used+gx,y+gy,1,1);}}used+=g.width;}}
   function size(k){return k==='list'?[record.list_width,record.rows*record.row_height+8]:({title:[72,16],bag:[64,64],description:[160,44],icon:[24,24]})[k];}
   function paint(){const ctx=canvas.getContext('2d'),s=record,pos=s.positions;ctx.imageSmoothingEnabled=false;ctx.fillStyle=s.colors.background;ctx.fillRect(0,0,240,160);if(bagImages.bag)ctx.drawImage(bagImages.bag,pos.bag.x,pos.bag.y,64,64);ctx.fillStyle=s.colors.border;ctx.fillRect(pos.list.x,pos.list.y,s.list_width,s.rows*s.row_height+8);ctx.fillStyle=s.colors.panel;ctx.fillRect(pos.list.x+2,pos.list.y+2,s.list_width-4,s.rows*s.row_height+4);ctx.fillStyle=s.colors.description;ctx.fillRect(0,112,240,48);
     text(ctx,s.pockets[sample.value],pos.title.x,pos.title.y,s.colors.description_ink,72);const index=Number(cursor.value),first=Math.max(0,index-s.rows+1),names=['POTION','ANTIDOTE','PARLYZ HEAL','AWAKENING','BURN HEAL','ICE HEAL','REPEL','ESCAPE ROPE',s.cancel_label];names.slice(first,first+s.rows).forEach((name,row)=>text(ctx,name,pos.list.x+12,pos.list.y+4+row*s.row_height,s.colors.ink,s.list_width-48));ctx.fillStyle=s.colors.ink;for(let n=0;n<4;n++)ctx.fillRect(pos.list.x+4+n,pos.list.y+10+(index-first)*s.row_height+n,1,7-2*n);
     text(ctx,index===8?s.close_description:'Restores HP.',pos.description.x,pos.description.y,s.colors.description_ink,160);if(index!==8&&bagImages.icon)ctx.drawImage(bagImages.icon,pos.icon.x,pos.icon.y,24,24);const [w,h]=size(key);ctx.strokeStyle='#f8b858';ctx.strokeRect(p.x+.5,p.y+.5,w-1,h-1);
   }
   let drag=null;const point=e=>{const b=canvas.getBoundingClientRect();return{x:(e.clientX-b.left)*240/b.width,y:(e.clientY-b.top)*160/b.height};};canvas.onpointerdown=e=>{const q=point(e),[w,h]=size(key);if(q.x>=p.x&&q.y>=p.y&&q.x<p.x+w&&q.y<p.y+h){drag={x:q.x-p.x,y:q.y-p.y};canvas.setPointerCapture(e.pointerId);}};canvas.onpointermove=e=>{if(!drag)return;const q=point(e),[w,h]=size(key);p.x=Math.max(0,Math.min(240-w,Math.round(q.x-drag.x)));p.y=Math.max(0,Math.min((key==='list'?112:160)-h,Math.round(q.y-drag.y)));coords.x.value=p.x;coords.y.value=p.y;paint();};canvas.onpointerup=()=>drag=null;canvas.onpointercancel=()=>drag=null;paint();
 }

 function drawStartMenu(){editor.replaceChildren();const meta=schema.ui_start_menu;
   const enabled=input('','checkbox');enabled.checked=record.enabled;enabled.onchange=()=>record.enabled=enabled.checked;editor.append(field('启用自定义暂停菜单',enabled),el('p','调整菜单顺序、显示文字和可见动作。选择后仍进入游戏对应页面；B / START 始终可以关闭。{PLAYER} 显示玩家名字。'));
   const layout=el('div');layout.className='start-menu-editor';const preview=el('div'),controls=el('div');layout.append(preview,controls);editor.append(layout);
   const canvas=el('canvas');canvas.width=240;canvas.height=160;canvas.style.cssText='width:100%;image-rendering:pixelated;touch-action:none';canvas.setAttribute('aria-label','暂停菜单画布');preview.append(canvas);
   const fields=el('div');fields.className='fields';const coords={};for(const [key,title] of [['x','菜单横坐标'],['y','菜单纵坐标'],['width','菜单宽度'],['rows','可见行数'],['row_height','菜单行高']]){const f=input(record[key],'number');f.oninput=()=>{record[key]=Number(f.value);paint();};coords[key]=f;fields.append(field(title,f));}controls.append(fields);
   const pick=select(record.entries.map((e,i)=>[String(i),`${i+1} · ${meta.actions[e.action]}${e.visible?'':' · 隐藏'}`]),String(uiSelected));pick.onchange=()=>{uiSelected=Number(pick.value);drawStartMenu();};controls.append(field('菜单动作',pick));const item=record.entries[uiSelected];
   if(item){const label=input(item.label),description=el('textarea');description.value=item.description;label.oninput=()=>{item.label=label.value;paint();};description.oninput=()=>{item.description=description.value;paint();};const visible=input('','checkbox');visible.checked=item.visible;visible.onchange=()=>{item.visible=visible.checked;paint();};controls.append(field('显示文字',label),field('菜单说明',description),field('显示此动作',visible),btn('菜单项上移',()=>{if(uiSelected>0){[record.entries[uiSelected-1],record.entries[uiSelected]]=[item,record.entries[uiSelected-1]];uiSelected--;drawStartMenu();}}),btn('菜单项下移',()=>{if(uiSelected+1<record.entries.length){[record.entries[uiSelected+1],record.entries[uiSelected]]=[item,record.entries[uiSelected+1]];uiSelected++;drawStartMenu();}}));}
   const colors=el('div');colors.className='fields';for(const [key,title] of Object.entries(meta.colors)){const c=input(record.colors[key],'color');c.oninput=()=>{record.colors[key]=c.value;paint();};colors.append(field('菜单'+title,c));}controls.append(colors);editor.append(btn('加入草稿',submit));
   function text(ctx,line,x,y,color){for(const c of line){const g=schema.ui_font[c];if(!g)continue;for(let gy=0;gy<16;gy++)for(let gx=0;gx<16;gx++){const shade=g.pixels[gy*16+gx];if(shade===1||shade===2){ctx.fillStyle=shade===1?color:record.colors.shadow;ctx.fillRect(x+gx,y+gy,1,1);}}x+=g.width;}}
   function paint(){const ctx=canvas.getContext('2d'),s=record,h=16+s.rows*s.row_height;ctx.fillStyle='#315844';ctx.fillRect(0,0,240,160);ctx.fillStyle=s.colors.border;ctx.fillRect(s.x,s.y,s.width,h);ctx.fillStyle=s.colors.background;ctx.fillRect(s.x+2,s.y+2,s.width-4,h-4);ctx.fillStyle=s.colors.help_background;ctx.fillRect(0,120,240,40);
     const entries=s.entries.filter(e=>e.visible),selected=entries.indexOf(s.entries[uiSelected]),first=Math.max(0,selected-s.rows+1);entries.slice(first,first+s.rows).forEach((e,row)=>{text(ctx,e.label==='{PLAYER}'?'PLAYER':e.label,s.x+16,s.y+6+row*s.row_height,s.colors.ink);if(first+row===selected){ctx.fillStyle=s.colors.ink;for(let n=0;n<4;n++)ctx.fillRect(s.x+5+n,s.y+11+row*s.row_height+n,1,7-2*n);}});
     const item=entries[selected];if(item)item.description.split('\n').slice(0,2).forEach((line,i)=>text(ctx,line,2,125+i*15,s.colors.help_ink));
   }
   let drag=null;canvas.onpointerdown=e=>{const b=canvas.getBoundingClientRect(),x=(e.clientX-b.left)*240/b.width,y=(e.clientY-b.top)*160/b.height;if(x>=record.x&&x<record.x+record.width&&y>=record.y&&y<record.y+16+record.rows*record.row_height){drag={x:x-record.x,y:y-record.y};canvas.setPointerCapture(e.pointerId);}};canvas.onpointermove=e=>{if(!drag)return;const b=canvas.getBoundingClientRect();record.x=Math.max(0,Math.min(240-record.width,Math.round((e.clientX-b.left)*240/b.width-drag.x)));record.y=Math.max(0,Math.min(120-16-record.rows*record.row_height,Math.round((e.clientY-b.top)*160/b.height-drag.y)));coords.x.value=record.x;coords.y.value=record.y;paint();};canvas.onpointerup=()=>drag=null;canvas.onpointercancel=()=>drag=null;paint();
 }

 function drawUiScene(){stopUiAnimation();if(uiScene==='trainer_card')return drawCardLayoutEditor({editor,record,schema,art:cardLayoutArt,helpers:{el,input,select,field,btn},submit});if(uiScene==='battle_actions')return drawBattleActionsEditor({editor,record,schema,art:actionsArt,helpers:{el,input,select,field,btn},submit,view:actionsView});if(uiScene==='shop')return drawShopEditor({editor,record,schema,art:shopArt,helpers:{el,input,select,field,btn},submit,view:shopView});if(uiScene==='pc_storage')return drawPcEditor({editor,record,schema,art:pcArt,helpers:{el,input,select,field,btn},submit,view:pcView});if(uiScene==='summary')return drawSummaryEditor({editor,record,schema,art:summaryArt,helpers:{el,input,select,field,btn},submit,view:summaryView});if(uiScene==='party_menu')return drawPartyEditor({editor,record,schema,art:partyArt,helpers:{el,input,select,field,btn},submit,view:partyView});if(uiScene==='bag_menu')return drawBagMenu();if(uiScene==='start_menu')return drawStartMenu();if(uiScene==='battle_hud')return drawHud();if(uiScene!=='title')return drawDialogueStyle();editor.replaceChildren();const font=schema.ui_font;
   const enabled=input('','checkbox');enabled.checked=record.enabled;enabled.onchange=()=>record.enabled=enabled.checked;const bg=input(record.background,'color');bg.oninput=()=>{record.background=bg.value;paint();};editor.append(field('启用自定义标题',enabled),field('背景颜色',bg),el('p','开场动画结束后使用此布局；按键、淡出和菜单沿用游戏流程。支持文字、色块和像素素材图片，文字使用游戏拉丁字体。画布可选中并拖动图层。'));
   const canvas=el('canvas');canvas.width=240;canvas.height=160;canvas.style.cssText='width:720px;max-width:100%;image-rendering:pixelated;touch-action:none';canvas.setAttribute('aria-label','标题布局画布');editor.append(canvas);uiSelected=Math.min(uiSelected,record.layers.length-1);
   const time=input(uiPreviewTick,'number');time.min=0;time.step=1;let raf=0,playing=false;
   const play=btn('播放动画',()=>{if(playing){stopUiAnimation();return;}playing=true;play.textContent='暂停动画';const start=performance.now(),initial=uiPreviewTick;const tick=now=>{if(!canvas.isConnected||container.hidden||document.hidden){stopUiAnimation();return;}uiPreviewTick=initial+Math.floor((now-start)*60/1000);time.value=uiPreviewTick;paint();raf=requestAnimationFrame(tick);};raf=requestAnimationFrame(tick);});
   stopUiAnimation=()=>{cancelAnimationFrame(raf);playing=false;play.textContent='播放动画';};
   time.oninput=()=>{stopUiAnimation();uiPreviewTick=Math.max(0,Math.floor(Number(time.value)||0));paint();};
   editor.append(field('预览时间（游戏帧）',time),play,btn('动画回到开头',()=>{stopUiAnimation();uiPreviewTick=0;time.value=0;paint();}));
   const bounds=l=>({w:l.kind==='rect'?l.width:l.kind==='image'?(uiImage(l)?.width||8)*l.scale:[...l.text].reduce((n,c)=>n+(font[c]?.width||0),0)*l.scale,h:l.kind==='rect'?l.height:l.kind==='image'?(uiImage(l)?.height||8)*l.scale:16*l.scale});
   function paint(){const ctx=canvas.getContext('2d');ctx.fillStyle=record.background;ctx.fillRect(0,0,240,160);for(const l of record.layers){if(l.kind==='image'){const s=uiImage(l);if(s)for(const [i,ink] of (s.frames[imageFrameAt(l,uiPreviewTick)]||[]).entries()){if(!ink)continue;ctx.fillStyle=s.palette[ink];ctx.fillRect(l.x+i%s.width*l.scale,l.y+Math.floor(i/s.width)*l.scale,l.scale,l.scale);}continue;}ctx.fillStyle=l.color;if(l.kind==='rect'){ctx.fillRect(l.x,l.y,l.width,l.height);continue;}if(l.blink&&Math.floor(uiPreviewTick/l.blink)%2)continue;let x=l.x;for(const c of l.text){const glyph=font[c];if(!glyph)continue;for(let y=0;y<16;y++)for(let gx=0;gx<16;gx++)if(glyph.pixels[y*16+gx]===1)ctx.fillRect(x+gx*l.scale,l.y+y*l.scale,l.scale,l.scale);x+=glyph.width*l.scale;}}
     const chosen=record.layers[uiSelected];if(chosen){const b=bounds(chosen);ctx.strokeStyle='#f8b858';ctx.lineWidth=1;ctx.strokeRect(chosen.x+.5,chosen.y+.5,b.w,b.h);}}
   let drag=null;const point=e=>{const b=canvas.getBoundingClientRect();return{x:(e.clientX-b.left)*240/b.width,y:(e.clientY-b.top)*160/b.height};};
   canvas.onpointerdown=e=>{const p=point(e);for(let i=record.layers.length-1;i>=0;i--){const l=record.layers[i],b=bounds(l);if(p.x>=l.x&&p.y>=l.y&&p.x<l.x+b.w&&p.y<l.y+b.h){uiSelected=i;drag={x:p.x-l.x,y:p.y-l.y};canvas.setPointerCapture(e.pointerId);paint();break;}}};
   canvas.onpointermove=e=>{if(!drag)return;const p=point(e),l=record.layers[uiSelected],b=bounds(l);l.x=Math.max(0,Math.min(240-b.w,Math.round(p.x-drag.x)));l.y=Math.max(0,Math.min(160-b.h,Math.round(p.y-drag.y)));paint();};canvas.onpointerup=()=>{drag=null;drawUiScene();};canvas.onpointercancel=()=>{drag=null;};paint();
   const layers=select(record.layers.map((l,i)=>[String(i),`${i+1} · ${l.kind==='rect'?'色块':l.kind==='image'?'图片 · '+l.sprite:l.text}`]),String(uiSelected));layers.onchange=()=>{uiSelected=Number(layers.value);drawUiScene();};editor.append(field('选择界面图层',layers));
   const selected=record.layers[uiSelected];if(selected){const fields=el('div');fields.className='fields';for(const [key,title] of [['x','横坐标'],['y','纵坐标'],...(selected.kind==='rect'?[['width','宽度'],['height','高度']]:selected.kind==='image'?[['scale','图片倍率'],['frame','图片帧（从 0 开始）']]:[['scale','文字倍率'],['blink','闪烁间隔（帧，0 为常亮）']])]){const v=input(selected[key],'number');v.oninput=()=>{selected[key]=Number(v.value);paint();};fields.append(field(title,v));}if(selected.kind==='image'){const rows=uiImages(),images=select(rows.map(r=>[r.asset+'/'+r.sprite,r.name]),selected.asset+'/'+selected.sprite);images.onchange=()=>chooseUiImage(selected,rows.find(r=>r.asset+'/'+r.sprite===images.value));fields.append(field('图片素材',images));const animated=input('','checkbox');animated.checked=!!selected.animation;animated.onchange=()=>{if(animated.checked)selected.animation={frames:Array.from({length:Math.min(64,uiImage(selected)?.frames.length||1)},(_,i)=>i),ticks:10,delay:0,mode:'loop'};else delete selected.animation;drawUiScene();};fields.append(field('启用图片动画',animated));
     if(selected.animation){const a=selected.animation,sequence=input(a.frames.join(','));sequence.oninput=()=>{a.frames=sequence.value.split(',').map(v=>v.trim()===''?NaN:Number(v));paint();};fields.append(field('动画帧序列（从 0 开始，逗号分隔）',sequence));for(const [key,label,max] of [['ticks','每帧持续（游戏帧）',600],['delay','动画延迟（游戏帧）',3600]]){const v=input(a[key],'number');v.min=key==='ticks'?1:0;v.max=max;v.step=1;v.oninput=()=>{a[key]=Number(v.value);paint();};fields.append(field(label,v));}const repeat=select([['loop','循环'],['once','播放一次并停在末帧'],['ping_pong','往返播放']],a.mode);repeat.onchange=()=>{a.mode=repeat.value;paint();};fields.append(field('动画播放方式',repeat));}
}else{const color=input(selected.color,'color');color.oninput=()=>{selected.color=color.value;paint();};fields.append(field('图层颜色',color));}if(selected.kind==='text'){const text=input(selected.text);text.oninput=()=>{selected.text=text.value;paint();};fields.append(field('标题文字',text));}editor.append(fields,btn('图层上移',()=>{if(uiSelected>0){[record.layers[uiSelected-1],record.layers[uiSelected]]=[selected,record.layers[uiSelected-1]];uiSelected--;drawUiScene();}}),btn('图层下移',()=>{if(uiSelected+1<record.layers.length){[record.layers[uiSelected+1],record.layers[uiSelected]]=[selected,record.layers[uiSelected+1]];uiSelected++;drawUiScene();}}),btn('删除图层',()=>{record.layers.splice(uiSelected,1);drawUiScene();}));}
   editor.append(btn('＋ 文字图层',()=>{record.layers.push({kind:'text',x:20,y:20,text:'NEW TEXT',color:'#FFFFFF',scale:1,blink:0});uiSelected=record.layers.length-1;drawUiScene();}),btn('＋ 色块图层',()=>{record.layers.push({kind:'rect',x:10,y:10,width:40,height:20,color:'#386878'});uiSelected=record.layers.length-1;drawUiScene();}),btn('＋ 图片图层',async()=>{const row=uiImages()[0];if(!row){message('请先在像素素材中创建或导入精灵图片，并保存素材或加入同组项目草稿。');return;}const scene=record,layer={kind:'image',x:10,y:10,asset:row.asset,sprite:row.sprite,frame:0,scale:1};form.inert=true;modes.disabled=true;try{await uiBundle(row.asset);if(mode!=='ui_scenes'||record!==scene)return;scene.layers.push(layer);uiSelected=scene.layers.length-1;drawUiScene();}finally{form.inert=false;modes.disabled=false;}}),el('p','每秒 60 游戏帧；延迟期间显示固定图片帧。预览播放和时间不写入游戏，选中描边不写入游戏。保存并构建后生效。'),btn('加入草稿',submit));
 }
 function drawDialogueStyle(){editor.replaceChildren();
   const enabled=input('','checkbox');enabled.checked=record.enabled;enabled.onchange=()=>record.enabled=enabled.checked;
   const y=input(record.y,'number');y.min=0;y.max=112;y.oninput=()=>{record.y=Number(y.value);paint();};
   editor.append(field('启用自定义对话框',enabled),field('对话框纵坐标',y),el('p','拖动预览调整纵向位置。文字区为 208×32，两行分页与控制指令沿用游戏。YES/NO 选项会避开对话框。'));
   const canvas=el('canvas');canvas.width=240;canvas.height=160;canvas.style.cssText='width:720px;max-width:100%;image-rendering:pixelated;touch-action:none';canvas.setAttribute('aria-label','对话框预览画布');editor.append(canvas);
   const sample=el('textarea');sample.value='Hello, TRAINER!\nWelcome to the new town.';sample.oninput=()=>paint();
   const speaker=select([['2','中性文字'],['8','男性角色'],['4','女性角色']],'2');speaker.onchange=()=>paint();
   const choice=input('','checkbox');choice.onchange=()=>paint();editor.append(field('预览对话（不写入游戏）',sample),field('预览角色文字颜色',speaker),field('预览 YES/NO 选项',choice),el('p','YES/NO 预览用于检查位置，选项菜单的边框与颜色沿用游戏设置。'));
   const images=uiImages().filter(s=>s.width===24&&s.height===24),frames=select([['','沿用原版边框'],...images.map(s=>[s.asset+'/'+s.sprite,s.name])],record.frame?record.frame.asset+'/'+record.frame.sprite:'');
   frames.onchange=async()=>{const scene=record;form.inert=true;modes.disabled=true;try{if(!frames.value)scene.frame=null;else{const image=images.find(s=>s.asset+'/'+s.sprite===frames.value);await uiBundle(image.asset);scene.frame={asset:image.asset,sprite:image.sprite,frame:0};}if(record===scene){drawDialogueStyle();persistForm();}}catch(e){message(e.message);}finally{form.inert=false;modes.disabled=false;}};
   editor.append(field('对话框边框素材',frames),el('p','自制边框使用像素素材中的 24×24 精灵，分为九个 8×8 区块：四角固定，边和中心重复。图片使用自身调色板，索引 0 透明。'));
   if(record.frame){const frame=input(record.frame.frame,'number');frame.min=0;frame.oninput=()=>{record.frame.frame=Number(frame.value);paint();};editor.append(field('边框图片帧（从 0 开始）',frame));}
   const palette=el('div');palette.className='fields';const labels=['透明键','文字背景','中性文字','文字阴影','女性 / 红色文字','浅红','绿色','浅绿','男性 / 蓝色文字','浅蓝','边框填充','边框色 B','边框色 C','边框色 D','边框色 E','边框深色'];
   record.palette.forEach((color,i)=>{const c=input(color,'color');c.oninput=()=>{record.palette[i]=c.value;paint();};palette.append(field('对话色 '+i+' · '+labels[i],c));});editor.append(palette,btn('加入草稿',submit));
   function text(ctx,line,x,py,fg,colors=record.palette){for(const c of line){const g=schema.ui_font[c];if(!g)continue;for(let gy=0;gy<16;gy++)for(let gx=0;gx<16;gx++){const shade=g.pixels[gy*16+gx];ctx.fillStyle=colors[shade===1?fg:shade===2?3:1];ctx.fillRect(x+gx,py+gy,1,1);}x+=g.width;}}
   function paint(){const ctx=canvas.getContext('2d');ctx.fillStyle='#315844';ctx.fillRect(0,0,240,160);ctx.fillStyle='#416851';for(let y=0;y<160;y+=16)for(let x=0;x<240;x+=16)ctx.fillRect(x+2,y+2,12,12);
     const source=record.frame&&uiImage(record.frame),py=record.y;
     if(source){const pixels=source.frames[record.frame.frame]||[];for(let y=0;y<48;y++)for(let x=0;x<240;x++){const sx=x<8?x:x>=232?16+x-232:8+(x-8)%8,sy=y<8?y:y>=40?16+y-40:8+(y-8)%8,ink=pixels[sy*24+sx];if(ink){ctx.fillStyle=source.palette[ink];ctx.fillRect(x,py+y,1,1);}}}
     else{for(const [i,ink] of (schema.ui_windows[uiScene]||[]).entries())if(ink){ctx.fillStyle=record.palette[ink];ctx.fillRect(i%240,py+Math.floor(i/240),1,1);}}
     ctx.fillStyle=record.palette[1];ctx.fillRect(16,py+8,208,32);ctx.save();ctx.beginPath();ctx.rect(16,py+8,208,32);ctx.clip();sample.value.split('\n').slice(0,2).forEach((line,i)=>text(ctx,line,16,py+9+i*15,Number(speaker.value)));ctx.restore();
     if(choice.checked){const cy=py>=48?py-40:py+56;ctx.fillStyle='#4a73a5';ctx.fillRect(160,cy-8,64,48);const native=[...record.palette];native[1]='#ffffff';native[2]='#636363';native[3]='#d6d6ce';ctx.fillStyle=native[1];ctx.fillRect(168,cy,48,32);text(ctx,'YES',176,cy+2,2,native);text(ctx,'NO',176,cy+16,2,native);}
   }
   let drag=null;canvas.onpointerdown=e=>{const b=canvas.getBoundingClientRect(),py=(e.clientY-b.top)*160/b.height;if(py>=record.y&&py<record.y+48){drag=py-record.y;canvas.setPointerCapture(e.pointerId);}};canvas.onpointermove=e=>{if(drag===null)return;const b=canvas.getBoundingClientRect();record.y=Math.max(0,Math.min(112,Math.round((e.clientY-b.top)*160/b.height-drag)));y.value=record.y;paint();};canvas.onpointerup=canvas.onpointercancel=()=>drag=null;paint();
 }
 let hudImages=null,hudMode='single',hudRole='single_player';
 async function loadHudImages(){if(hudImages)return;const images={};await Promise.all(Object.entries({...schema.ui_hud.images,...schema.ui_hud.elements}).map(async([id,url])=>{const image=new Image();image.src=url;await image.decode();const c=el('canvas');c.width=image.width;c.height=image.height;const ctx=c.getContext('2d');ctx.drawImage(image,0,0);images[id]={width:c.width,height:c.height,data:ctx.getImageData(0,0,c.width,c.height)};}));hudImages=images;}
 function drawHud(){editor.replaceChildren();const meta=schema.ui_hud,roles=hudMode==='single'?['single_opponent','single_player']:Object.keys(meta.roles).filter(id=>hudMode==='safari'?['single_opponent','safari'].includes(id):id.startsWith(hudMode+'_'));if(!roles.includes(hudRole))hudRole=roles[0];
   const enabled=input('','checkbox');enabled.checked=record.enabled;enabled.onchange=()=>record.enabled=enabled.checked;const kind=select([['single','单打'],['double','双打'],['safari','狩猎区']],hudMode);kind.onchange=()=>{hudMode=kind.value;drawHud();};editor.append(field('启用自定义战斗状态框',enabled),field('预览战斗类型',kind),el('p','拖动整块状态框。名称、等级、血条、异常状态和经验条一起移动；进入、弹跳和数值动画仍由游戏控制。静止位置须位于消息框上方。'));
   const canvas=el('canvas');canvas.width=240;canvas.height=160;canvas.style.cssText='width:720px;max-width:100%;image-rendering:pixelated;touch-action:none';canvas.setAttribute('aria-label','战斗状态框画布');editor.append(canvas);
   const role=select(roles.map(id=>[id,meta.roles[id].label]),hudRole);role.onchange=()=>{hudRole=role.value;drawHud();};editor.append(field('选择状态框',role));
   const fields=el('div');fields.className='fields';const controls={};for(const key of ['x','y']){const f=input(record.positions[hudRole][key],'number');f.min=0;f.max=(key==='x'?240:112)-meta.roles[hudRole][key==='x'?'width':'height'];f.oninput=()=>{record.positions[hudRole][key]=Number(f.value);paint();};controls[key]=f;fields.append(field(key==='x'?'状态框横坐标':'状态框纵坐标',f));}editor.append(fields);
   const hp=input(70,'range');hp.min=0;hp.max=100;hp.oninput=()=>paint();const status=select([['','无异常'],['status_psn','中毒'],['status_par','麻痹'],['status_brn','灼伤'],['status_slp','睡眠'],['status_frz','冰冻']],'');status.onchange=()=>paint();editor.append(field('预览 HP 百分比',hp),field('预览异常状态',status));
   const sources=select(meta.colors.map(c=>[c.id,c.label+' · '+c.id]),'#FFFFDE'),color=input(record.colors[sources.value],'color');sources.onchange=()=>color.value=record.colors[sources.value];color.oninput=()=>{record.colors[sources.value]=color.value;paint();};editor.append(field('选择 HUD 原色',sources),field('替换 HUD 颜色',color),btn('恢复所选原色',()=>{record.colors[sources.value]=sources.value;color.value=sources.value;paint();}),el('p','配色只作用于战斗状态框。原色相同的部位一起换色，人物、背景和其他菜单不受影响。预览为示例数值，保存后读取真实战斗状态。'),btn('加入草稿',submit));
   function paint(){const ctx=canvas.getContext('2d');ctx.fillStyle='#c0d0a0';ctx.fillRect(0,0,240,112);ctx.fillStyle='#253850';ctx.fillRect(0,112,240,48);const tinted={};
     function art(id){if(tinted[id])return tinted[id];const a=hudImages[id];if(!a)return null;const c=el('canvas');c.width=a.width;c.height=a.height;const d=new ImageData(new Uint8ClampedArray(a.data.data),a.width,a.height);for(let i=0;i<d.data.length;i+=4){if(!d.data[i+3])continue;const key='#'+Array.from(d.data.slice(i,i+3)).map(v=>v.toString(16).padStart(2,'0')).join('').toUpperCase(),hex=record.colors[key];if(hex)for(let k=0;k<3;k++)d.data[i+k]=parseInt(hex.slice(1+k*2,3+k*2),16);}c.getContext('2d').putImageData(d,0,0);return tinted[id]=c;}
     function glyph(c,x,y){const g=meta.font[c];if(!g)return 6;for(let gy=0;gy<16;gy++)for(let gx=0;gx<8;gx++){const shade=g.pixels[gy*8+gx];if(shade!==1&&shade!==2)continue;const src=shade===1?'#414141':'#DED5B4';ctx.fillStyle=record.colors[src]||src;ctx.fillRect(x+gx,y+gy,1,1);}return g.width;}
     function text(s,x,y){for(const c of s)x+=glyph(c,x,y);}
     function element(id,x,y){const a=art(id);if(a)ctx.drawImage(a,x,y);}
     function bar(id,x,y,width,filled){const a=art(id);if(!a)return;for(let t=0;t<width/8;t++){const n=Math.max(0,Math.min(8,filled-t*8));ctx.drawImage(a,n*8,0,8,8,x+t*8,y,8,8);}}
     for(const id of roles){const r=meta.roles[id],p=record.positions[id],x=p.x,y=p.y,a=art(r.art);if(a)ctx.drawImage(a,x,y);const foe=id.includes('opponent'),single=id==='single_player',nick=foe?8:16,lv=foe?64:72;
       if(id==='safari'){text('SAFARI BALLS',x+16,y+3);text('Left: 30',x+54,y+19);continue;}
       text(foe?'PIDGEY':'PIKACHU',x+nick,y+3);glyph('<LV>',x+lv+5,y+3);text('25',x+lv+13,y+3);
       const ratio=Number(hp.value),filled=ratio>0?Math.max(1,Math.floor(48*ratio/100)):0;
       bar(ratio>50?'hp_bar_green':ratio>20?'hp_bar_yellow':'hp_bar_red',x+(foe?40:48),y+16,48,filled);element('hp_bar_hp_text',x+(foe?24:32),y+16);
       if(status.value)element(status.value,x+nick,y+(single?23:16));
       if(single){text(String(ratio).padStart(3,' ')+'/',x+60,y+21);text('100',x+80,y+21);bar('exp_bar',x+32,y+32,64,32);}
     }
     const p=record.positions[hudRole],r=meta.roles[hudRole];ctx.strokeStyle='#ffb85c';ctx.strokeRect(p.x+.5,p.y+.5,r.width,r.height);
   }
   let drag=null;canvas.onpointerdown=e=>{const b=canvas.getBoundingClientRect(),x=(e.clientX-b.left)*240/b.width,y=(e.clientY-b.top)*160/b.height;for(const id of [...roles].reverse()){const p=record.positions[id],r=meta.roles[id];if(x>=p.x&&x<p.x+r.width&&y>=p.y&&y<p.y+r.height){hudRole=id;role.value=id;drag={x:x-p.x,y:y-p.y};canvas.setPointerCapture(e.pointerId);paint();break;}}};canvas.onpointermove=e=>{if(!drag)return;const b=canvas.getBoundingClientRect(),r=meta.roles[hudRole],p=record.positions[hudRole];p.x=Math.max(0,Math.min(240-r.width,Math.round((e.clientX-b.left)*240/b.width-drag.x)));p.y=Math.max(0,Math.min(112-r.height,Math.round((e.clientY-b.top)*160/b.height-drag.y)));controls.x.value=p.x;controls.y.value=p.y;paint();};canvas.onpointerup=()=>{if(drag){drag=null;drawHud();}};canvas.onpointercancel=()=>drag=null;paint();
 }
 let activeScenePreview=null,scenePreviewConfig=null,scenePreviewSource=null;
 function sceneObservation(){
  if(!activeScenePreview?.isConnected||activeScenePreview.style.display==='none'||!scenePreviewSource)return null;
  const observed=activeScenePreview.contentWindow?.studioSceneObservation?.(true);if(!observed)return null;
  return {scope:'runtime_observation_only',...clone(observed),source:{kind:scenePreviewSource.kind,revision:scenePreviewSource.revision,initial:clone(scenePreviewSource.initial),form:clone(scenePreviewSource.form)},project_matches:scenePreviewSource.revision===revision&&eq(scenePreviewSource.operations,value.operations),form_matches:scenePreviewSource.form.id===id?.value.trim()&&eq(scenePreviewSource.form.value,record)};
 }
 function rememberSceneSource(initial,built=false,snapshot=null){scenePreviewSource={kind:built?'built':'draft',...(snapshot||{revision,operations:clone(value.operations),form:{id:id.value.trim(),value:clone(record)}}),initial:clone(initial)};}

 window.addEventListener('message',event=>{if(activeScenePreview?.isConnected&&event.origin===location.origin&&event.source===activeScenePreview.contentWindow&&event.data?.type==='studio-scene-ready')activeScenePreview.contentWindow.postMessage({type:'studio-scene-preview',config:scenePreviewConfig},location.origin);});
 function drawChoreography(){
   const panel=el('details');panel.className='choreography-builder';panel.append(el('summary','编排多角色 / 镜头移动'));
   const live=el('details');live.append(el('summary','实际场景预览（构建 / 草稿）'),el('p','打开实际场景播放已构建脚本；两个草稿按钮分别播放当前编排或当前脚本表单。两个草稿入口都读取关联地图的最终尺寸、图块、素材、主要属性、事件及已修改的事件脚本，支持同组新地图；NPC 图片读取整组素材草稿；脚本草稿支持当前地图及传送目的地的音乐绑定草稿；物种、招式、道具、图片、特性和叫声支持项目草稿，初始状态与玩家存档独立。唤出 AI 助手时会附带当前运行状态与按键记录；修改后的旧预览会标记为过期。'));
   const map=select(mapNames(),'PalletTown'),px=input(8,'number'),py=input(8,'number'),owner=input(''),frame=el('iframe');frame.title='游戏场景预览';frame.style.cssText='display:none;width:100%;height:640px;border:1px solid #425460';
   const initial=el('textarea');initial.rows=3;initial.value='{"flags":{},"variables":{}}';
   function sceneConfig(){const context=JSON.parse(initial.value);if(!context||Array.isArray(context)||Object.keys(context).some(k=>!['flags','variables','bag','party','trainer_progress','rematch_ready'].includes(k)))throw Error('初始状态只接受 flags、variables、bag、party、trainer_progress 和 rematch_ready');return {map:map.value,script:id.value.trim(),x:Number(px.value),y:Number(py.value),owner:owner.value.trim()||null,...context};}


   live.append(createSceneSetup({initial,helpers:{el,input,select,field,btn},names,states:()=>[...new Set([...(schema.state_options||[]).map(s=>s.id),...names('states'),...Object.values(record.stmts||{}).flat().flatMap(([,args])=>args.filter(a=>/^(FLAG_|VAR_)/.test(a)))])]}));
   live.append(field('初始剧情状态 JSON',initial),el('p','flags 为 FLAG_名称到 true/false，variables 为 VAR_名称到 0–65535。bag 可指定道具标识到数量，例如 {"POTION":3}；省略沿用新游戏背包，空对象清空。party 示例：[{"species":"CHARMANDER","level":8,"moves":["EMBER","SCRATCH"]}]；队员可增加 held_item 字段指定携带道具，friendship 指定0–255亲密度；省略亲密度使用物种默认值。试玩队员原训练师为本次试玩玩家。trainer_progress 可设置已击败训练师的再战次数，例如 {"YOUNGSTER_CALVIN":0}；rematch_ready 可填写本次已就绪的基础训练师数组。仅作用于本次预览。'));
   live.append(field('场景预览地图',map),field('场景起点 X',px),field('场景起点 Y',py),field('演出 NPC 标识（可留空）',owner),btn('打开 / 刷新实际场景',()=>{scenePreviewConfig=sceneConfig();rememberSceneSource(scenePreviewConfig,true);activeScenePreview=frame;frame.style.display='block';frame.src='./scene-preview.html?studio_scene_preview=1';}),btn('关闭实际场景',()=>{frame.src='about:blank';frame.style.display='none';if(activeScenePreview===frame)activeScenePreview=null;}),frame);panel.append(live);
   live.append(btn('预览当前编排草稿',async()=>{
     const statements=[...choreographySequence(clone(stages),{lock:lock.checked}),['end',[]]];
     const occupied=new Set([...(schema.script_targets||[]),...names('scripts'),...Object.keys(record.stmts)]);
     let synthetic='StudioPreviewChoreography';while(occupied.has(synthetic))synthetic+='_';
     await previewDraft({stmts:{[synthetic]:statements}},synthetic);
   }),el('p','编排和脚本预览共用同组地图、NPC事件、对话及素材草稿。此按钮以当前编排作为入口，演出结束后仍可与草稿NPC互动。'));
   async function previewDraft(source,sourceEntry){
     const sourceSnapshot={revision,operations:clone(value.operations),form:{id:id.value.trim(),value:clone(record)}},operations=sourceSnapshot.operations,previewApi=createPreviewReader(api,operations),finalSpecies=new Set(names('pokemon'));source=clone(source);
   async function soundDraft(ids){const sounds={};for(const name of new Set(ids.filter(n=>n?.startsWith('AUDIO_')))){const data=(await previewApi('authoring-record',{table:'audio',id:name,operations:operations})).value;if(data.kind!=='sfx')throw Error('playse 需要音效类型：'+name);sounds[name]=data;}return sounds;}
     panel.inert=true;try{
       const initial=sceneConfig(),sceneMaps=new Set([initial.map]),eventRoots=new Set();let linked,events={},encounters={},rematches={};
       for(let round=0;round<129;round++){
         linked=await linkSceneScripts(source,sourceEntry,async target=>(await previewApi('authoring-record',{table:'scripts',id:target,operations:operations})).value,[...eventRoots]);
         for(const [cmd,args]of Object.values(linked.branches).flat())if(['warp','warpsilent'].includes(cmd))sceneMaps.add(args[0]);
         if(sceneMaps.size>128)throw Error('预览关联地图超过128张');
         const projected=await previewApi('authoring-events-preview',{operations:operations,maps:[...sceneMaps]});events=projected.events;encounters=projected.encounters||{};rematches=projected.rematches||{};
         let changed=false;for(const target of projected.related_maps||[])if(!sceneMaps.has(target)){sceneMaps.add(target);changed=true;}for(const root of projected.script_roots)if(!eventRoots.has(root)){eventRoots.add(root);changed=true;}
         for(const rows of Object.values(events))for(const target of [...(rows.warps||[]).map(w=>w.dest_map_name),...(rows.connections||[]).map(c=>c.map_name)].filter(Boolean))if(!sceneMaps.has(target)){sceneMaps.add(target);changed=true;}
         if(!changed)break;if(round===128)throw Error('预览事件依赖未收敛');
       }
       for(const rows of Object.values(events))for(const group of ['objects','coord_events','bg_events'])for(const event of rows[group]||[])if(Object.hasOwn(linked.entries,event.script))event.script=linked.entries[event.script];
       const {branches,entry}=linked,statements=Object.values(branches).flat(),movements={},texts={},trainers=[],moves=[];
       const interfaces={},interfaceAssetIds=new Set();
       const interfaceIds=[...new Set(statements.filter(([cmd])=>cmd==='showinterface').map(([,args])=>args[0]))];
       if(interfaceIds.length>64)throw Error('预览界面最多64个');
       for(const id of interfaceIds){const scene=(await previewApi('authoring-record',{table:'ui_scenes',id})).value;interfaces[id]=scene;for(const layer of scene.layout.layers)if(layer.kind==='image')interfaceAssetIds.add(layer.asset);}
       const interface_assets={tilesets:await Promise.all([...interfaceAssetIds].map(async id=>(await previewApi('authoring-record',{table:'assets',id})).value))};
       const trainerIds=new Set([...statements.filter(([cmd])=>cmd.startsWith('trainerbattle_')).map(([,args])=>args[0]),...operations.filter(o=>o.table==='trainers'&&o.action!=='delete').map(o=>o.action==='rename'?o.new_id:o.id)].map(id=>'TRAINER_'+id.replace(/^TRAINER_/,'')));
       for(const chain of Object.values(rematches))if(chain)for(const id of chain.stages)trainerIds.add('TRAINER_'+id);
       if(trainerIds.size>64)throw Error('预览训练师最多64个，请缩小本组试玩范围');
       if(trainerIds.size){const batch=await previewApi('authoring-records',{requests:[...trainerIds].map(id=>({table:'trainers',id})),operations});trainers.push(...batch.records.map(r=>r.value));}

       const speciesIds=new Set(operations.filter(o=>o.table==='pokemon').map(o=>o.action==='rename'?o.new_id:o.id).filter(id=>finalSpecies.has(id)));
       for(const [,args]of statements)for(const arg of args)if(arg.startsWith('SPECIES_')&&finalSpecies.has(arg.slice(8)))speciesIds.add(arg.slice(8));
       for(const mon of [...(initial.party||[]),...trainers.flatMap(t=>t.party)])speciesIds.add(mon.species);
       for(const table of Object.values(encounters))if(table)for(const group of [table,table.water,table.fishing,table.rock_smash])for(const mon of group?.mons||[])speciesIds.add(mon.species);
       const {pokemon,pokemon_assets,abilities,cries}=await previewApi('authoring-pokemon-preview',{species:[...speciesIds],operations:operations});
       const itemIds=new Set(Object.keys(initial.bag||{}));
       for(const mon of initial.party||[])if(mon.held_item)itemIds.add(mon.held_item);
       for(const trainer of trainers){for(const item of trainer.items||[])if(item&&item!=='NONE')itemIds.add(item.replace(/^ITEM_/,''));for(const mon of trainer.party)if(mon.held_item)itemIds.add(mon.held_item);}
       for(const p of pokemon)for(const evolution of p.evolutions||[])if(['EVO_ITEM','EVO_TRADE_ITEM'].includes(evolution.kind))itemIds.add(evolution.param.replace(/^ITEM_/,''));
       for(const [cmd,args]of statements)if(['giveitem','additem','removeitem','checkitem','checkitemspace'].includes(cmd)&&args[0]?.startsWith('ITEM_'))itemIds.add(args[0].slice(5));
       for(const [cmd,args]of statements)if(['setwildbattle','seteventmon','givemon'].includes(cmd)&&args[2]?.startsWith('ITEM_')&&args[2]!=='ITEM_NONE')itemIds.add(args[2].slice(5));
       const {items,item_effects,held_items,item_assets}=await previewApi('authoring-items-preview',{items:[...itemIds],operations:operations});
       const moveRecords=new Map(),moveSources=new Map(),moveAnimations=new Map(),moveData=new Map();
       async function moveSource(name,trail=new Set()){
         if(moveSources.has(name))return moveSources.get(name);if(trail.has(name))throw Error('草稿动画来源循环：'+name);
         const data=moveData.get(name);if(!data)throw Error('草稿招式未加载：'+name);moveRecords.set(name,data);
         if(data.animation_steps){
           const ids=[...new Set(data.animation_steps.filter(step=>step.kind==='custom_particle').map(step=>step.asset))];
           const assets={tilesets:await Promise.all(ids.map(async id=>(await previewApi('authoring-record',{table:'assets',id})).value))};
           const animation=await previewApi('animation-preview',{steps:data.animation_steps,assets});
           moveAnimations.set(name,{commands:animation.commands,assets:animation.assets});
         }
         const source=data.animation_steps?name:(data.animation_source||name),resolved=source===name?name:await moveSource(source,new Set([...trail,name]));if(moveAnimations.has(source))moveAnimations.set(name,moveAnimations.get(source));moveSources.set(name,resolved);return resolved;
       }
       const selectedMoves=new Set([...items.filter(i=>i.teach).map(i=>i.teach),...(initial.party||[]).flatMap(m=>m.moves||[]),...trainers.flatMap(t=>t.party.flatMap(m=>m.moves||[])),...pokemon.flatMap(p=>p.learnset.map(row=>row[1])),...operations.filter(o=>o.table==='moves'&&o.action!=='delete').map(o=>o.action==='rename'?o.new_id:o.id)]);
       let unloaded=[...selectedMoves];
       while(unloaded.length){
         const batch=unloaded.splice(0,256);
         const {records}=await previewApi('authoring-records',{requests:batch.map(id=>({table:'moves',id})),operations:operations});
         for(const row of records)moveData.set(row.id,row.value);
         for(const row of records){const source=row.value.animation_steps?null:row.value.animation_source;if(source&&!moveData.has(source)&&!unloaded.includes(source))unloaded.push(source);}
         if(moveData.size+unloaded.length>1024)throw Error('预览关联招式超过1024项');
       }
       for(const name of selectedMoves)await moveSource(name);
       for(const [name,record]of moveRecords)moves.push({record,animation_source:moveSources.get(name),...(moveAnimations.has(name)?{animation:moveAnimations.get(name)}:{})});
       const sounds=await soundDraft(statements.filter(([cmd])=>cmd==='playse').map(([,args])=>args[0]));
       const {music,map_music}=await previewApi('authoring-music-preview',{operations:operations,maps:[...sceneMaps],music:[...new Set(statements.filter(([cmd])=>['playbgm','savebgm','fadenewbgm'].includes(cmd)).map(([,args])=>args[0]))]});
       await Promise.all([...new Set(statements.filter(([cmd])=>cmd==='applymovement').map(([,args])=>args[1]))].map(async name=>{const op=[...operations].reverse().find(o=>o.table==='movements'&&o.id===name);if(op?.action==='delete')throw Error('移动序列已删除：'+name);if(op)movements[name]=clone(op.action==='clone'?(await previewApi('authoring-record',{table:'movements',id:name,operations:operations})).value:op.value);}));
       await Promise.all([...new Set(statements.flatMap(([cmd,args])=>['msgbox','message'].includes(cmd)?[args[0]]:['trainerbattle_rematch','trainerbattle_rematch_double'].includes(cmd)?args.slice(1):cmd==='trainerbattle_single'?args.slice(1,3):cmd==='trainerbattle_no_intro'?[args[1]]:[]))].map(async name=>{texts[name]=(await previewApi('authoring-record',{table:'texts',id:name,operations:operations})).value;}));
       const map_movements={};for(const name of new Set(operations.filter(o=>o.table==='map_movements').map(o=>o.id))){const op=[...operations].reverse().find(o=>o.table==='map_movements'&&o.id===name);map_movements[name]=op.action==='delete'?{}:(await previewApi('authoring-record',{table:'map_movements',id:name,operations})).value;}
       const {npc_assets,card_assets,card_layout}=await previewApi('authoring-npc-preview',{operations:operations});
       const {layouts,templates}=await previewApi('authoring-maps-preview',{operations:operations,maps:[...sceneMaps]});
       // The linker namespaces external roots; callbacks need the same mapping as NPC events.
       for(const layout of Object.values(layouts))for(const [tag,binding]of Object.entries(layout.settings?.callbacks||{})){
         if(typeof binding==='string')layout.settings.callbacks[tag]=linked.entries[binding]||binding;
         else if(Array.isArray(binding))for(const row of binding)row.script=linked.entries[row.script]||row.script;
       }
       if(!panel.isConnected)return;rememberSceneSource(initial,false,sourceSnapshot);scenePreviewConfig={...initial,draft:{interfaces,interface_assets,entry,branches,texts,events,encounters,rematches,layouts,templates,movements,map_movements,sounds,music,map_music,npc_assets,card_assets,card_layout,trainers,moves,pokemon,abilities,cries,items,item_effects,held_items,...(items.length?{item_assets}:{}),...(pokemon.length?{pokemon_assets}:{})}};activeScenePreview=frame;frame.style.display='block';frame.src='./scene-preview.html?studio_scene_preview=1';
     }finally{panel.inert=false;}
   }
   live.append(btn('预览当前脚本草稿',()=>previewDraft(record,recordEntry)),el('p','脚本草稿预览会读取关联脚本的项目草稿，支持跨脚本调用/返回、局部条件分支、对话、开关与数值变量。领取道具、增减道具、容量检查和战斗用药使用整组草稿中的道具、效果、携带规则及图标；支持传送到同组草稿地图并继续执行；切图后原 NPC 上下文失效。传送前需等待移动结束并恢复跟随镜头。支持训练师草稿、战前/战败文本及战后脚本；双打由训练师的双打选项启用，需填写至少两只初始队员。招式草稿参数、自制动画与粒子素材可直接参与单打和双打预览；物种草稿的属性、成长、学习表、进化、显示名称与图鉴可直接参与预览；正背图与图标使用项目草稿中的最终素材绑定；特性规则、叫声、playse 普通音效和 playbgm/savebgm/fadenewbgm 脚本音乐也读取同组草稿；支持音乐循环点、立体声及音量。预览默认静音，可在预览内启用声音；时间轴跳转保持静音。'));
   const available=movementNames(),preferred=names('movements').find(n=>!n.startsWith('Common_')&&value.operations.some(o=>o.table==='movements'&&o.id===n))||available.find(n=>n==='Common_Movement_Delay32')||available[0]||'';
   let stages=[{tracks:[{target:'VAR_LAST_TALKED',movement:preferred},{target:'LOCALID_PLAYER',movement:preferred}],sound:'',waitSound:false,delay:0}];
   const branch=select(Object.keys(record.stmts),recordEntry),position=input(0,'number'),rows=el('div'),length=input(1,'number');length.min=1;let loaded=null;
   const defaultPosition=()=>{const commands=record.stmts[branch.value];position.max=commands.length;position.value=['end','return'].includes(commands.at(-1)?.[0])?commands.length-1:commands.length;length.value=Math.max(1,commands.length-Number(position.value)-(['end','return'].includes(commands.at(-1)?.[0])?1:0));};branch.onchange=defaultPosition;defaultPosition();
   panel.append(el('p','每段内的对象同时移动，全部结束后进入下一段。音效在段首播放，停顿在段尾执行；镜头跨段保持，整场结束后恢复跟随玩家。'),field('演出所在分支',branch),field('插入指令位置（从 0 开始）',position));
   const lock=input('','checkbox');lock.checked=true;panel.append(field('演出期间锁定角色，完成后释放',lock),el('p','若外层剧情已经管理锁定，请取消此项以保留外层的控制。'));
   const loadHint=el('p'),replace=btn('替换已载入演出',()=>{
     if(!loaded||branch.value!==loaded.branch||Number(position.value)!==loaded.start||Number(length.value)!==loaded.length||!eq(record.stmts[loaded.branch],loaded.before))throw Error('原指令或选择范围已变化，请重新载入后替换');
     const group=choreographySequence(stages,{lock:lock.checked}),commands=record.stmts[loaded.branch];if(commands.length-loaded.length+group.length>1024)throw Error('替换后超过分支 1024 条指令上限');commands.splice(loaded.start,loaded.length,...group);drawScript();message('已替换选中演出，范围外的指令保持；请加入草稿。');
   });replace.disabled=true;
   panel.append(field('载入指令数量',length),btn('从指令范围载入演出',()=>{
     const at=Number(position.value),count=Number(length.value),commands=record.stmts[branch.value];if(!Number.isInteger(at)||!Number.isInteger(count)||at<0||count<1||at+count>commands.length)throw Error('载入范围超出分支');
     const decoded=readChoreography(commands.slice(at,at+count));stages=decoded.stages;lock.checked=decoded.lock;loaded={branch:branch.value,start:at,length:count,before:clone(commands)};replace.disabled=false;loadHint.textContent=`已载入 ${stages.length} 段；替换仅修改指令 ${at}–${at+count-1}。`;draw();
   }),replace,loadHint);
   const preview=el('section'),canvas=el('canvas'),scrub=input(0,'range'),caption=el('p'),poses=el('div');let timeline=null,previewRequest=0;
   canvas.width=800;canvas.height=100;canvas.style.cssText='width:100%;touch-action:none';canvas.setAttribute('aria-label','演出动作时间线');scrub.min=0;scrub.max=1;scrub.step=1;scrub.disabled=true;canvas.hidden=true;
   const previewStatus=el('p','点击更新，按当前段落与移动序列绘制时间线。');
   function invalidatePreview(){previewRequest++;timeline=null;scrub.disabled=true;canvas.hidden=true;poses.replaceChildren();caption.textContent='';previewStatus.textContent='编排已改变，请更新时间线。';}
   const timelineMap=select(mapNames(),map.value);timelineMap.onchange=()=>{map.value=timelineMap.value;invalidatePreview();};map.addEventListener('change',()=>{timelineMap.value=map.value;invalidatePreview();});preview.append(field('时间线地图',timelineMap));
   rows.addEventListener('input',invalidatePreview);rows.addEventListener('change',invalidatePreview);
   function paintTimeline(){if(!timeline)return;const ctx=canvas.getContext('2d'),span=Math.max(1,timeline.duration),left=210,width=570,frame=Number(scrub.value),colors=['#7ec6ae','#e2b66d','#91a9e5','#d492c0'];canvas.height=70+timeline.targets.length*36;
     ctx.fillStyle='#14232b';ctx.fillRect(0,0,800,canvas.height);ctx.font='12px sans-serif';ctx.textBaseline='middle';
     for(const beat of timeline.beats){const x=left+beat.start/span*width;ctx.strokeStyle='#425460';ctx.beginPath();ctx.moveTo(x,22);ctx.lineTo(x,canvas.height);ctx.stroke();ctx.fillStyle='#dce7ed';ctx.fillText(String(beat.index+1),x+3,12);}
     timeline.targets.forEach((row,i)=>{const y=35+i*36;ctx.fillStyle='#dce7ed';ctx.fillText(row.target,6,y+10,196);for(const clip of row.clips){ctx.fillStyle=colors[clip.stage%colors.length];ctx.fillRect(left+clip.start/span*width,y,Math.max(2,(clip.end-clip.start)/span*width),20);}});
     const sy=40+timeline.targets.length*36;ctx.fillStyle='#e2b66d';ctx.fillText('音效',6,sy);for(const sound of timeline.sounds){const x=left+sound.start/span*width;ctx.fillStyle=sound.started===false?'#de7777':'#e2b66d';ctx.fillRect(x,sy-5,Math.max(3,((Math.min(sound.end??sound.start,timeline.duration)-sound.start)/span)*width),10);}
     ctx.strokeStyle='#ffffff';ctx.beginPath();ctx.moveTo(left+frame/span*width,20);ctx.lineTo(left+frame/span*width,canvas.height);ctx.stroke();
     caption.textContent=`预计第 ${frame} / ${timeline.duration} 帧 · 相对各自起点的位移`;
     poses.replaceChildren(...choreographyPose(timeline,frame).map(p=>el('p',`${p.target}：(${p.x.toFixed(2)}, ${p.y.toFixed(2)}) · ${p.action}`)),...timeline.sounds.map(s=>el('p',`${s.sound}：第 ${s.start} 帧 · ${s.started===false?'被同声道高优先级音效阻止':s.end===null?'时长未知':`${s.end-s.start} 帧${s.end>timeline.duration?'（延续至演出结束后）':''}`}`)));
   }
   scrub.oninput=paintTimeline;let dragging=false;
   const seek=e=>{if(!timeline)return;const b=canvas.getBoundingClientRect(),x=(e.clientX-b.left)*800/b.width;scrub.value=Math.round(Math.max(0,Math.min(1,(x-210)/570))*timeline.duration);paintTimeline();};
   canvas.onpointerdown=e=>{if(!timeline)return;dragging=true;canvas.setPointerCapture(e.pointerId);seek(e);};canvas.onpointermove=e=>{if(dragging)seek(e);};canvas.onpointerup=()=>dragging=false;canvas.onpointercancel=()=>dragging=false;
   preview.append(el('h3','动作时间线'),el('p','按动作标称帧数预览并行关系与相对位移；不模拟碰撞、人物外观或引擎调度。音效按游戏声道、优先级和等待长度排程；无法识别的音效等待按时长下限显示。'),btn('更新时间线',async()=>{
     const request=++previewRequest,snapshot=clone(stages),data={},soundTimings=clone(schema.sfx_timing||{});choreographySequence(snapshot,{lock:lock.checked});previewStatus.textContent='正在读取移动序列…';
     try{const local=(await api('authoring-record',{table:'map_movements',id:timelineMap.value,operations:value.operations})).value;await Promise.all([...new Set(snapshot.flatMap(s=>s.tracks.map(t=>t.movement.trim())))].map(async name=>{if(Object.hasOwn(local,name)){const rows=local[name],end=rows.indexOf('step_end');data[name]=clone(end<0?rows:rows.slice(0,end+1));return;}const op=[...value.operations].reverse().find(o=>o.table==='movements'&&o.id===name);if(op?.action==='delete')throw Error('移动序列已在草稿中删除：'+name);data[name]=clone(op?.action==='clone'?(await api('authoring-record',{table:'movements',id:name,operations:value.operations})).value:pending('movements',name)||(await api('authoring-template?table=movements&template='+encodeURIComponent(name)+'&id='+encodeURIComponent(name))).value);}));
       await Promise.all([...new Set(snapshot.map(s=>s.sound).filter(n=>n?.startsWith('AUDIO_')))].map(async name=>{const op=[...value.operations].reverse().find(o=>o.table==='audio'&&o.id===name);if(op?.action==='delete')throw Error('音效已在草稿中删除：'+name);if(op){const audio=op.action==='clone'?(await api('authoring-record',{table:'audio',id:name,operations:value.operations})).value:op.value;soundTimings[name]=choreographySoundTiming(audio);}else if(!soundTimings[name])throw Error('自制音效不存在或类型不是 sfx：'+name);}));
       if(request!==previewRequest||!panel.isConnected)return;timeline=choreographyTimeline(snapshot,data,schema.movement_options,soundTimings);scrub.max=Math.max(1,timeline.duration);scrub.value=0;scrub.disabled=false;canvas.hidden=false;previewStatus.textContent=timeline.uncertain?'存在未知音效：等待时间为下限，后续段落可能更晚。':'已计入音效声道与等待长度；动作调度及场景外声音仍以试玩为准。';paintTimeline();
     }catch(e){if(request===previewRequest){timeline=null;scrub.disabled=true;canvas.hidden=true;poses.replaceChildren();caption.textContent='';previewStatus.textContent=e.message;}}
   }),previewStatus,canvas,field('演出预览帧',scrub),caption,poses);panel.append(preview);
   function draw(){invalidatePreview();rows.replaceChildren();stages.forEach((stage,n)=>{
     const section=el('fieldset');section.append(el('legend','演出段落 '+(n+1)));const prefix=stages.length===1?'':'段落 '+(n+1)+' ';
     stage.tracks.forEach((track,i)=>{const row=el('div');row.className='movement-step';const target=input(track.target),list=el('datalist');list.id='choreography-target-'+n+'-'+i;for(const name of ['VAR_LAST_TALKED','LOCALID_PLAYER','LOCALID_CAMERA']){const option=el('option');option.value=name;list.append(option);}target.setAttribute('list',list.id);target.oninput=()=>track.target=target.value;const sequence=select(available,track.movement);sequence.onchange=()=>track.movement=sequence.value;row.append(field(prefix+'演出对象 '+(i+1),target),list,field(prefix+'对象移动序列 '+(i+1),sequence),btn('移除对象',()=>{stage.tracks.splice(i,1);draw();}));section.append(row);});
     const sound=input(stage.sound),delay=input(stage.delay,'number'),wait=input('','checkbox');sound.placeholder='SE_SELECT 或自制 AUDIO_ 音效';sound.oninput=()=>stage.sound=sound.value;delay.min=0;delay.max=65535;delay.oninput=()=>stage.delay=Number(delay.value);wait.checked=stage.waitSound;wait.onchange=()=>stage.waitSound=wait.checked;
     section.append(field('段落 '+(n+1)+' 音效',sound),field('段落 '+(n+1)+' 等待音效结束',wait),field('段落 '+(n+1)+' 结束停顿（帧）',delay),btn('＋ 演出对象',()=>{if(stage.tracks.length>=8)throw Error('每段最多 8 个对象');stage.tracks.push({target:'',movement:preferred});draw();}),btn('段落上移',()=>{if(n){[stages[n-1],stages[n]]=[stages[n],stages[n-1]];draw();}}),btn('段落下移',()=>{if(n+1<stages.length){[stages[n+1],stages[n]]=[stages[n],stages[n+1]];draw();}}),btn('复制段落',()=>{if(stages.length>=32)throw Error('最多 32 个段落');stages.splice(n+1,0,clone(stage));draw();}),btn('删除段落',()=>{stages.splice(n,1);draw();}));rows.append(section);
   });}
   draw();panel.append(rows,btn('＋ 演出段落',()=>{if(stages.length>=32)throw Error('最多 32 个段落');stages.push({tracks:[],sound:'',waitSound:false,delay:16});draw();}),btn('插入移动组',()=>{const at=Number(position.value),commands=record.stmts[branch.value];if(!Number.isInteger(at)||at<0||at>commands.length)throw Error('插入位置超出分支范围');const group=choreographySequence(stages,{lock:lock.checked});if(commands.length+group.length>1024)throw Error('插入后超过分支 1024 条指令上限');commands.splice(at,0,...group);drawScript();message('已插入分段演出；请加入草稿并校验整组。');}));editor.append(panel);
 }
 function movementNames(){return [...new Set([...(schema.movement_labels||[]),...names('movements'),...value.operations.filter(o=>o.table==='map_movements'&&o.action!=='delete').flatMap(o=>Object.keys(o.value||{}))])];}
 function drawMapMovements(selected=null){
   editor.replaceChildren(el('p','序列仅在当前地图内生效。同名序列可在其他地图拥有不同动作；删除仍被脚本引用的序列会被校验拒绝。'));
   const labels=Object.keys(record);selected=labels.includes(selected)?selected:labels[0];
   const choice=select(labels,selected),name=input('Studio_Local_Movement');choice.onchange=()=>drawMapMovements(choice.value);
   editor.append(field('地图内序列',choice),field('新序列标识',name),btn('＋ 新增序列',()=>{const key=name.value.trim();if(!/^[A-Za-z_][A-Za-z0-9_]{0,127}$/.test(key)||Object.hasOwn(record,key))throw Error('填写唯一的有效序列标识');record[key]=['step_end'];drawMapMovements(key);}));
   if(selected){editor.append(btn('复制当前序列',()=>{const key=name.value.trim();if(!/^[A-Za-z_][A-Za-z0-9_]{0,127}$/.test(key)||Object.hasOwn(record,key))throw Error('填写唯一的有效序列标识');record[key]=clone(record[selected]);drawMapMovements(key);}),btn('删除当前序列',()=>{delete record[selected];drawMapMovements();}));const host=el('div');editor.append(host);drawMovement(record[selected],host,()=>drawMapMovements(selected),true);}
   editor.append(btn('加入草稿',submit));
 }
 function drawMovement(sequence=record,host=editor,onChange=()=>drawMovement(),scoped=false){host.replaceChildren();
   const options=schema.movement_options,meta=new Map(options.map(o=>[o.id,o])),canvas=el('canvas');canvas.width=540;canvas.height=200;canvas.style.maxWidth='100%';canvas.setAttribute('aria-label','移动路线预览');
   const step=input(0,'range');step.min=0;step.max=sequence.length;step.step=1;const caption=el('p');
   function preview(){const points=[{x:0,y:0}];let frames=0;for(const action of sequence){const m=meta.get(action)||{dx:0,dy:0,frames:0},p=points.at(-1);points.push({x:p.x+m.dx,y:p.y+m.dy});frames+=m.frames;}
     const xs=points.map(p=>p.x),ys=points.map(p=>p.y),minX=Math.min(...xs)-1,minY=Math.min(...ys)-1,maxX=Math.max(...xs)+1,maxY=Math.max(...ys)+1,scale=Math.min(40,500/(maxX-minX),160/(maxY-minY));const xy=p=>[(540-(maxX-minX)*scale)/2+(p.x-minX)*scale,(200-(maxY-minY)*scale)/2+(p.y-minY)*scale];const ctx=canvas.getContext('2d');ctx.fillStyle='#14232b';ctx.fillRect(0,0,540,200);ctx.strokeStyle='#314650';
     for(let x=minX;x<=maxX;x++){const a=xy({x,y:minY}),b=xy({x,y:maxY});ctx.beginPath();ctx.moveTo(...a);ctx.lineTo(...b);ctx.stroke();}for(let y=minY;y<=maxY;y++){const a=xy({x:minX,y}),b=xy({x:maxX,y});ctx.beginPath();ctx.moveTo(...a);ctx.lineTo(...b);ctx.stroke();}
     ctx.strokeStyle='#7ec6ae';ctx.lineWidth=3;ctx.beginPath();points.forEach((p,i)=>i?ctx.lineTo(...xy(p)):ctx.moveTo(...xy(p)));ctx.stroke();const current=points[Math.min(Number(step.value),points.length-1)],a=xy(current);ctx.fillStyle='#ffd275';ctx.beginPath();ctx.arc(...a,6,0,Math.PI*2);ctx.fill();ctx.fillStyle='#e2eef0';ctx.font='13px sans-serif';ctx.fillText('起点',...xy(points[0]));ctx.lineWidth=1;
     caption.textContent=`第 ${step.value} / ${sequence.length} 步 · 相对位置 (${current.x}, ${current.y}) · 动作时长合计 ${frames} 帧${Number(step.value)>0?' · '+(meta.get(sequence[Number(step.value)-1])?.label||sequence[Number(step.value)-1]):''}`;
   }step.oninput=preview;host.append(el('p',(scoped?'当前地图专用序列。':'可复用的公共移动序列。')+'路线为相对坐标示意，可拖动滑块逐步检查；不检测地图障碍、角色外观或实际演出时序。保存构建后用脚本调试器试玩。'),canvas,field('预览步骤',step),caption);preview();
   sequence.forEach((action,i)=>{const row=el('div');row.className='movement-step';const choice=select([...new Set([...options.map(o=>o.id),action])].map(id=>[id,meta.get(id)?.label||id]),action);choice.onchange=()=>{sequence[i]=choice.value;onChange();};row.append(field('动作 '+(i+1),choice));row.append(btn('↑',()=>{if(i){[sequence[i-1],sequence[i]]=[sequence[i],sequence[i-1]];onChange();}}),btn('↓',()=>{if(i+1<sequence.length){[sequence[i+1],sequence[i]]=[sequence[i],sequence[i+1]];onChange();}}),btn('复制动作',()=>{sequence.splice(i+1,0,action);onChange();}),btn('删除动作',()=>{sequence.splice(i,1);onChange();}));host.append(row);});
   host.append(btn('＋ 移动动作',()=>{sequence.splice(sequence.at(-1)==='step_end'?sequence.length-1:sequence.length,0,'walk_up');onChange();}),...(!scoped?[btn('加入草稿',submit),btn('删除移动序列',()=>add({action:'delete',table:'movements',id:id.value.trim()}))]:[]),el('p','在事件脚本中使用“执行移动序列”，目标为 VAR_LAST_TALKED（当前 NPC）或 LOCALID_PLAYER（玩家），再接“等待移动完成”。结束动作必须恰好位于最后一行。'));
 }
 function drawNarrativeRename(){
   const name=input(''),details=el('details');details.append(el('summary','重命名与引用迁移'),field('新内容标识',name),el('p',mode==='trainers'?'先将表单修改加入草稿。同步脚本、NPC 与再战阶段的训练师引用，保留表内编号。保存并构建后迁移旧存档的胜利记录和再战次数。原生及未登记训练师暂不支持改名。':mode==='abilities'?'先将表单修改加入草稿。同步物种特性引用；保存构建后迁移队伍、盒子和培育屋中的旧特性标识。旧标识保留，不能重新使用。':mode==='items'?'先将表单修改加入草稿。保留道具编号，同步商店、初始物品、进化、图标和支持的脚本引用；构建后迁移背包、携带物和捕获球。原生及未登记旧道具暂不支持改名。':mode==='moves'?'先将表单修改加入草稿。保留招式编号，同步学习表、配招、教学道具、动画和支持的脚本引用；构建后迁移旧存档并保留PP。原生及旧版未登记招式暂不支持改名。':mode==='pokemon'?'先将表单修改加入草稿。保留物种编号，同步队伍、遭遇、进化、素材和支持的脚本引用，构建后迁移旧存档。原生物种暂不支持改名。':'先将表单修改加入草稿。重命名同步地图绑定及脚本引用；原生引擎依赖会阻止迁移。保存并重新构建后生效。'),btn('重命名内容',async()=>{
     const table=mode,old=id.value.trim(),newId=name.value.trim();form.inert=true;modes.disabled=true;try{
     const current=await api('authoring-record',{table,id:old,operations:value.operations});
     const comparable=clone(record);if(table==='pokemon'){comparable.species.tmhm=[comparable.machines.filter(n=>n<=32).reduce((v,n)=>(v+2**(n-1)),0),comparable.machines.filter(n=>n>32).reduce((v,n)=>(v+2**(n-33)),0)];}
     if(table==='items')for(const key of ['item_type','field_use_func','pocket','battle_usage','heal','cures','ball_bonus','teach']){delete current.value[key];delete comparable[key];}
     if(!eq(current.value,comparable))throw Error('表单有未加入草稿的修改，请先加入草稿再重命名');
     const op={action:'rename',table,id:old,new_id:newId};
     const next=await api('authoring-record',{table,id:newId,operations:[...value.operations,op]});
     change(()=>value.operations.push(op));id.value=newId;action.value='put';record=clone(next.value);recordEntry=newId;
     template.replaceChildren(...names(table).map(n=>{const o=el('option',n);o.value=n;return o;}));template.value=newId;
     if(table==='trainers')drawTrainer();else if(table==='abilities')drawAbility();else if(table==='texts')drawText();else if(table==='pokemon')drawPokemon();else if(table==='moves')drawMove();else if(table==='items')drawItem();else drawScript();rememberForm();message('重命名和引用迁移已加入草稿，尚未保存');
     }finally{form.inert=false;modes.disabled=false;}
   }));editor.append(details);
 }
 function drawText(){editor.replaceChildren();if(scriptTextOrigin?.text===id.value.trim()){const back=scriptTextOrigin;editor.append(btn('返回来源脚本 · '+back.id,()=>openRelatedContent(back,editor)));}drawNarrativeRename();const t=el('textarea');t.value=record;t.rows=8;t.oninput=()=>record=t.value;editor.append(field('对话内容',t),el('p','支持游戏原有的换行和文本变量。文本末尾可保留 $ 结束符。'),btn('加入草稿',submit));}
 const commands={setwildbattle:['设置野生遭遇','SPECIES_物种标识','等级（1–100）','ITEM_携带道具（可留空）'],dowildbattle:['开始野生战斗'],seteventmon:['设置事件宝可梦遭遇','SPECIES_物种标识','等级（1–100）','ITEM_携带道具（可留空）'],givemon:['赠送宝可梦','SPECIES_物种标识或 VAR_变量','等级（1–100）','ITEM_携带道具（可留空）'],getpartysize:['查询队伍数量'],giveegg:['给予宝可梦蛋','SPECIES_物种标识'],specialvar:['查询场景状态','VAR_RESULT','服务名称'],waitstate:['等待场景服务结束'],trainerbattle_rematch:['训练师再战','TRAINER_标识','战前文本','战败文本'],trainerbattle_rematch_double:['训练师双打再战','TRAINER_标识','战前文本','战败文本','队员不足文本'],showinterface:['打开自定义界面','自定义界面标识'],delay:['等待指定帧数','帧数'],lockall:['锁定全部角色'],releaseall:['释放全部角色'],warp:['传送到地图','地图标识（自制名称或 MAP_ 常量）','X','Y'],warpsilent:['静默传送到地图','地图标识（自制名称或 MAP_ 常量）','X','Y'],setescapewarp:['设置脱离落点','地图标识（自制名称或 MAP_ 常量）','X','Y'],setdynamicwarp:['设置动态出口','地图标识（自制名称或 MAP_ 常量）','出口编号','X','Y'],applymovement:['执行移动序列','目标对象','移动序列'],waitmovement:['等待移动完成','目标对象（0 表示等待）'],playbgm:['播放背景音乐','音乐标识','参数（0）'],savebgm:['保存地图音乐替换','音乐标识'],playse:['播放音效','音效标识'],waitse:['等待音效结束'],special:['执行场景服务','服务名称'],setrespawn:['设置复活点','HEAL_LOCATION_标识'],pokemart:['打开商店','商品表标识'],lock:['锁定角色'],faceplayer:['面向玩家'],msgbox:['显示对话','文本标识'],giveitem:['给予道具','ITEM_道具标识','数量'],setflag:['设置状态','FLAG_标识'],clearflag:['清除状态','FLAG_标识'],goto_if_set:['状态成立时跳转','FLAG_标识','目标标签'],goto_if_unset:['状态未成立时跳转','FLAG_标识','目标标签'],setvar:['设置变量','VAR_标识','值'],goto_if_eq:['相等时跳转','变量','值','目标标签'],goto_if_ne:['不相等时跳转','变量','值','目标标签'],goto_if_lt:['小于时跳转','变量','值','目标标签'],goto_if_ge:['大于等于时跳转','变量','值','目标标签'],call_if_set:['状态成立时调用','FLAG_标识','目标标签'],call_if_unset:['状态未成立时调用','FLAG_标识','目标标签'],trainerbattle_single:['训练师战斗','TRAINER_标识','战前文本','失败文本','战后脚本（可留空）'],goto:['跳转','目标标签'],call:['调用','目标标签'],release:['释放角色'],end:['结束'],return:['返回']};
 function drawScript(){editor.replaceChildren();drawNPCOrigin();drawNarrativeRename();const textIds=new Set(names('texts'));
   // Keep the entry label in sync with a newly chosen script ID.
   const entry=recordEntry;if(action.value==='create'&&entry!==id.value&&record.stmts[entry]){record.stmts[id.value]=record.stmts[entry];delete record.stmts[entry];for(const steps of Object.values(record.stmts))for(const step of steps)step[1]=step[1].map(a=>a===entry?id.value:a);recordEntry=id.value;}
   drawChoreography();
   const chart=el('div');editor.append(chart);
   const refreshFlow=()=>chart.replaceChildren(flowView({record,entry:recordEntry,externals:[...names('scripts'),...(schema.script_targets||[])],onSelect:(label,index)=>{const section=[...editor.querySelectorAll('.authoring-script')].find(e=>e.dataset.label===label);const row=section?.querySelectorAll('.authoring-step')[index];(row||section)?.scrollIntoView({block:'center',behavior:'smooth'});row?.querySelector('select')?.focus({preventScroll:true});},onConnect:(label,index,arg,target)=>{record.stmts[label][index][1][arg]=target;drawScript();}}));
   refreshFlow();
   for(const [label,steps]of Object.entries(record.stmts)){const box=el('section');box.dataset.label=label;box.className='authoring-script';box.append(el('h3',label));
     steps.forEach((step,i)=>{const row=el('div');row.className='authoring-step';const cmd=select([...new Set([...Object.keys(commands),step[0]])].map(k=>[k,commands[k]?.[0]||k]),step[0]);cmd.onchange=()=>{steps[i]=[cmd.value,cmd.value==='special'?['HealPlayerParty']:(commands[cmd.value]||[]).slice(1).map(()=> '')];drawScript();};row.append(cmd);
       step[1].forEach((a,j)=>{const arg=input(a);arg.placeholder=commands[step[0]]?.[j+1]||`参数 ${j+1}`;arg.setAttribute('aria-label',`${label} 指令 ${i+1} ${arg.placeholder}`);arg.oninput=()=>{step[1][j]=arg.value;refreshFlow();};if(arg.placeholder==='服务名称'){const list=el('datalist');list.id='script-service-'+label+'-'+i;for(const name of schema.script_services?.names||[]){const option=el('option');option.value=name;list.append(option);}arg.setAttribute('list',list.id);arg.title='请选择已实现的服务；部分服务需要预设变量、NPC或地图状态，草稿场景支持其中一部分';row.append(list);}if(arg.placeholder==='自定义界面标识'){const dl=el('datalist');dl.id='interface-arg-'+label+'-'+i;for(const name of names('ui_scenes').filter(n=>n.startsWith('STUDIO_UI_'))){const o=el('option');o.value=name;dl.append(o);}arg.setAttribute('list',dl.id);row.append(dl);}if(arg.placeholder==='移动序列'||arg.placeholder==='目标对象'){const dl=el('datalist');dl.id='movement-arg-'+label+'-'+i+'-'+j;for(const name of arg.placeholder==='移动序列'?movementNames():['VAR_LAST_TALKED','LOCALID_PLAYER','LOCALID_CAMERA']){const o=el('option');o.value=name;dl.append(o);}arg.setAttribute('list',dl.id);row.append(dl);}if(['音效标识','音乐标识'].includes(arg.placeholder)){const list=el('datalist');list.id='script-audio-'+label+'-'+i;for(const name of names('audio').filter(id=>(pending('audio',id)?.kind||schema.audio_kinds?.[id])===(arg.placeholder==='音乐标识'?'bgm':'sfx'))){const option=el('option');option.value=name;list.append(option);}arg.setAttribute('list',list.id);row.append(list);}if(arg.placeholder.includes('FLAG_')||arg.placeholder.includes('VAR_')||arg.placeholder==='变量'){const list=el('datalist');list.id='script-state-'+label+'-'+i+'-'+j;const prefix=arg.placeholder.includes('FLAG_')?'FLAG_':'VAR_';for(const name of new Set([...(schema.state_options||[]).map(s=>s.id),...names('states')].filter(v=>v.startsWith(prefix)))){const option=el('option');option.value=name;list.append(option);}arg.setAttribute('list',list.id);row.append(list);}row.append(arg);const textArgs={msgbox:[0],message:[0],messageautoscroll:[0],braillemessage:[0],trainerbattle_single:[1,2],trainerbattle_no_intro:[1],trainerbattle_double:[1,2,3],trainerbattle_rematch:[1,2],trainerbattle_rematch_double:[1,2,3]};if(textArgs[step[0]]?.includes(j)){const edit=btn('编辑文本',()=>openRelatedContent({table:'texts',id:arg.value,sourcePath:['stmts',label,i]},row));edit.setAttribute('aria-label',`${label} 指令 ${i+1} 参数 ${j+1} 编辑文本`);const sync=()=>{edit.disabled=!textIds.has(arg.value);edit.title=arg.value;};const update=arg.oninput;arg.oninput=()=>{update();sync();};sync();row.append(edit);}});
       row.append(btn('↑',()=>{if(i){[steps[i-1],steps[i]]=[steps[i],steps[i-1]];drawScript();}}),btn('↓',()=>{if(i+1<steps.length){[steps[i+1],steps[i]]=[steps[i],steps[i+1]];drawScript();}}),btn('删除',()=>{steps.splice(i,1);drawScript();}));box.append(row);
     });box.append(btn('＋ 指令',()=>{steps.push(['msgbox',['']]);drawScript();}));editor.append(box);
   }
   const label=input('');editor.append(field('新分支标签',label),btn('＋ 分支',()=>{if(!/^[A-Za-z_][A-Za-z0-9_]*$/.test(label.value)||record.stmts[label.value])throw Error('填写唯一的分支标签');record.stmts[label.value]=[['end',[]]];drawScript();}),btn('加入草稿',()=>{drawScript();submit();}));
 }
 function abilityNames(){return [...new Set([...schema.pokemon_options.abilities.filter(n=>!value.operations.some(o=>o.table==='abilities'&&['rename','delete'].includes(o.action)&&o.id===n)),...names('abilities')])];}
 function damageWeatherField(r,label){const f=select([['any','任意天气'],['clear','无有效天气'],['rain','雨'],['sun','晴天'],['sandstorm','沙尘暴'],['hail','冰雹']],r.weather||'any');f.onchange=()=>{if(f.value==='any')delete r.weather;else r.weather=f.value;};return field(label,f);}
 function damageOpponentHpFields(r,prefix){return [['opponent_hp_at_least','对手 HP 不低于 (%)',0],['opponent_hp_at_most','对手 HP 不高于 (%)',100]].map(([key,label,fallback])=>{const f=input(r[key]??fallback,'number');f.min=key==='opponent_hp_at_least'?0:1;f.max=100;f.step=1;f.oninput=()=>{if(f.value!==''&&Number(f.value)===fallback)delete r[key];else r[key]=f.value===''?null:Number(f.value);};return field(`${prefix} ${label}`,f);});}
 function damageOpponentHpCopy(r){return Object.fromEntries(['opponent_hp_at_least','opponent_hp_at_most'].filter(key=>Object.hasOwn(r,key)).map(key=>[key,r[key]]));}
 function damageStatusField(r,label,key='self_status'){const f=select([['any','任意状态'],['healthy','无主要异常状态'],['afflicted','任意主要异常状态'],['poison','中毒（含剧毒）'],['burn','灼伤'],['paralysis','麻痹'],['sleep','睡眠'],['freeze','冰冻']],r[key]||'any');f.onchange=()=>{if(f.value==='any')delete r[key];else r[key]=f.value;};return field(label,f);}
 function drawAbility(){
   editor.replaceChildren();drawNarrativeRename();
   for(const [key,label] of [['name','特性显示名称'],['description','特性说明']]){const f=input(record[key]);f.oninput=()=>record[key]=f.value;editor.append(field(label,f));}
   editor.append(el('p','组合造成伤害和受到伤害的倍率。天气条件读取有效天气，无关天气／气闸抑制时视为无有效天气。按列表顺序相乘；自身 HP 条件读取持有者当前值；对手 HP 范围读取本次攻击另一方结算伤害前的血量，边界包含在内。属性与物理/特殊类别沿用 Gen3 规则。双方特性的最终伤害倍率限制为 1%–1600%。登场/回合末回复按最大 HP 比例恢复，至少 1 HP，不复活；多条规则依次读取更新后的 HP。回复可叠加自身异常状态条件；不会解除状态或免除中毒等伤害。回合末回复在道具和中毒伤害之前。每个特性可加一条登场天气；0 回合表示持续，其他天气可覆盖，同种持续天气不被缩短。自身能力规则在同阶段回复后执行，阶级限制为 -6 至 +6。固定伤害、变化招式及野外效果尚不支持；显示名称和说明使用游戏可显示的 ASCII。'));
   record.rules.forEach((r,i)=>{const row=el('section');row.className='ability-rule';row.append(el('h3','规则 '+(i+1)));const fields=el('div');fields.className='fields';row.append(fields);
     const healing=['entry_heal','turn_end_heal'].includes(r.kind);
     const timing=select([['damage_dealt','造成伤害'],['damage_taken','受到伤害'],['entry_heal','登场回复'],['turn_end_heal','回合末回复'],['entry_weather','登场天气'],['entry_stat','登场自身能力'],['turn_end_stat','回合末自身能力']],r.kind);
     timing.onchange=()=>{const kind=timing.value;if(kind==='entry_weather')record.rules[i]={kind,weather:'rain',turns:5};else if(['entry_stat','turn_end_stat'].includes(kind))record.rules[i]={kind,stat:r.stat||'speed',stages:r.stages||1,hp_at_most:r.hp_at_most||100};else if(['entry_heal','turn_end_heal'].includes(kind))record.rules[i]={kind,hp_at_most:r.hp_at_most||100,percent:Math.min(r.percent||10,100),...(r.self_status?{self_status:r.self_status}:{})};else record.rules[i]={kind,move_type:r.move_type||null,category:r.category||'any',hp_at_most:r.hp_at_most||100,percent:r.percent||150,...(['damage_dealt','damage_taken'].includes(r.kind)&&r.weather?{weather:r.weather}:{}),...(r.self_status?{self_status:r.self_status}:{}),...(['damage_dealt','damage_taken'].includes(r.kind)&&r.opponent_status?{opponent_status:r.opponent_status}:{}),...(['damage_dealt','damage_taken'].includes(r.kind)?damageOpponentHpCopy(r):{})};drawAbility();};fields.append(field(`规则 ${i+1} 作用时机`,timing));
     if(r.kind==='entry_weather'){
       const weather=select([['rain','雨'],['sun','晴天'],['sandstorm','沙尘暴'],['hail','冰雹']],r.weather);weather.onchange=()=>r.weather=weather.value;fields.append(field(`规则 ${i+1} 天气`,weather));
       const turns=input(r.turns,'number');turns.min=0;turns.max=8;turns.oninput=()=>r.turns=Number(turns.value);fields.append(field(`规则 ${i+1} 持续回合（0 为持续）`,turns));
     }else if(['entry_stat','turn_end_stat'].includes(r.kind)){
       const stat=select([['attack','攻击'],['defense','防御'],['speed','速度'],['sp_atk','特攻'],['sp_def','特防'],['accuracy','命中'],['evasion','闪避']],r.stat);stat.onchange=()=>r.stat=stat.value;fields.append(field(`规则 ${i+1} 能力`,stat));
       for(const [key,label,min,max] of [['stages','变化阶级（非零）',-6,6],['hp_at_most','HP 不高于 (%)',1,100]]){const f=input(r[key],'number');f.min=min;f.max=max;f.oninput=()=>r[key]=Number(f.value);fields.append(field(`规则 ${i+1} ${label}`,f));}
     }else{
     if(healing)fields.append(damageStatusField(r,`规则 ${i+1} 自身状态条件`));
     if(!healing)fields.append(damageWeatherField(r,`规则 ${i+1} 天气条件`),damageStatusField(r,`规则 ${i+1} 自身状态条件`),damageStatusField(r,`规则 ${i+1} 对手状态条件`,'opponent_status'),...damageOpponentHpFields(r,`规则 ${i+1}`));
     if(!healing)for(const [key,label,options] of [['move_type','招式属性',[['','任意属性'],...schema.pokemon_options.types]],['category','招式类别',[['any','任意'],['physical','物理'],['special','特殊']]]]){const f=select(options,r[key]??'');f.onchange=()=>r[key]=f.value||null;fields.append(field(`规则 ${i+1} ${label}`,f));}
     for(const [key,label] of [['hp_at_most','HP 不高于 (%)'],['percent',healing?'回复最大 HP (%)':'伤害倍率 (%)']]){const f=input(r[key],'number');f.min=1;f.max=key==='percent'&&!healing?400:100;f.oninput=()=>r[key]=Number(f.value);fields.append(field(`规则 ${i+1} ${label}`,f));}
     }
     row.append(btn('上移规则',()=>{if(i){[record.rules[i-1],record.rules[i]]=[r,record.rules[i-1]];drawAbility();}}),btn('删除规则',()=>{record.rules.splice(i,1);drawAbility();}));editor.append(row);
   });editor.append(btn('＋ 效果规则',()=>{record.rules.push({kind:'damage_taken',move_type:null,category:'any',hp_at_most:100,percent:50});drawAbility();}),btn('加入草稿',submit));drawAbilityDelete();
 }
 function drawAbilityDelete(){
   const replacement=select([['','请选择替代特性'],...abilityNames().filter(n=>n!==id.value.trim())]);
   const details=el('details');details.append(el('summary','删除特性与存档迁移'),field('删除后的替代特性',replacement),el('p','物种引用、旧存档和此前改名的别名都会迁移到替代特性；选择 NONE 表示无特性。旧标识保留，不能复用。'),btn('删除特性并迁移引用',async()=>{
     form.inert=true;modes.disabled=true;try{
       if(!replacement.value)throw Error('请选择删除后的替代特性');
       const op={action:'delete',table:'abilities',id:id.value.trim(),replacement:replacement.value},candidate={operations:[...value.operations,op]};
       await api('content-preview',{plan:{summary:'删除特性与存档迁移',operations:[{tool:'content.batch',target:'project',args_json:JSON.stringify(candidate)}]},context:{table:'project',id:'content',value:{operations:[]},revision}});
       change(()=>{value=candidate;});await baseForm();message('特性删除和替代迁移已加入草稿，尚未保存');
     }finally{form.inert=false;modes.disabled=false;}
   }));editor.append(details);
 }
 function drawPokemon(){editor.replaceChildren();const opts=schema.pokemon_options,s=record.species;
   const habitat=select([['','默认（原生分类 / 新物种素材模板分类）'],...['草原','森林','水边','海洋','洞穴','山地','崎岖地形','城市','稀有'].map((label,id)=>[String(id),label])],record.habitat==null?'':String(record.habitat));habitat.onchange=()=>record.habitat=habitat.value===''?null:Number(habitat.value);editor.append(field('图鉴生境',habitat));
   const display=input(record.display_name||'');display.maxLength=10;display.setAttribute('aria-label','宝可梦显示名称');display.placeholder='留空使用默认名称';display.oninput=()=>record.display_name=display.value||null;editor.append(field('宝可梦显示名称',display),el('p','最多 10 个游戏字体字符、60 像素；内部标识与玩家昵称保持独立。'));

   if(!opts.native_species.includes(id.value.trim()))drawNarrativeRename();
   const section=title=>{editor.append(el('h2',title));const rows=el('div');rows.className='fields';editor.append(rows);return rows;};
   const number=(rows,obj,k,title)=>{const f=input(obj[k],'number');f.oninput=()=>obj[k]=Number(f.value);rows.append(field(title,f));};
   const choice=(rows,obj,k,title,choices)=>{const f=select(choices,obj[k]);f.onchange=()=>obj[k]=f.value;rows.append(field(title,f));};
   let rows=section('基础属性');for(const [k,t]of [['base_hp','HP'],['base_atk','攻击'],['base_def','防御'],['base_speed','速度'],['base_spatk','特攻'],['base_spdef','特防'],['catch_rate','捕获率'],['exp_yield','经验收益'],['flee_rate','逃跑率'],['gender_ratio','性别比例（255 无性别）'],['base_friendship','基础亲密度'],['egg_cycles','孵化周期']])number(rows,s,k,t);
   for(const [k,t,values]of [['types','属性',opts.types],['abilities','特性',abilityNames()],['egg_groups','蛋组',opts.egg_groups]])for(let i=0;i<2;i++)choice(rows,s[k],i,t+' '+(i+1),values);
   for(let i=0;i<6;i++)number(rows,s.ev_yield,i,'努力值收益 '+['HP','攻击','防御','速度','特攻','特防'][i]);
   rows=section('图鉴');for(const [k,t]of [['category','分类'],['desc','说明']]){const f=k==='desc'?el('textarea'):input('');f.value=record.dex[k];f.oninput=()=>record.dex[k]=f.value;rows.append(field(t,f));}
   for(const [k,t]of [['height','身高（分米）'],['weight','体重（0.1 kg）'],['pokemon_scale','宝可梦比较比例'],['pokemon_offset','宝可梦比较偏移'],['trainer_scale','训练师比较比例'],['trainer_offset','训练师比较偏移']])number(rows,record.dex,k,t);
   rows=section('素材与成长');choice(rows,record,'graphics_source','模板图片来源',opts.native_species);choice(rows,record,'cry_source','叫声来源',[...opts.native_species,...names('audio').filter(id=>(pending('audio',id)?.kind||schema.audio_kinds?.[id])==='cry')]);choice(rows,record,'growth_rate','成长曲线',opts.growth_rates);
   editor.append(el('p','可先沿用模板资源，再在像素素材中绑定此物种标识以使用自制正背图和图标。'));
   section('升级学习表');record.learnset.forEach((row,i)=>{const r=el('div');r.className='fields';number(r,row,0,'等级');choice(r,row,1,'招式',names('moves'));r.append(btn('删除学习项',()=>{record.learnset.splice(i,1);drawPokemon();}));editor.append(r);});editor.append(btn('＋ 学习项',()=>{record.learnset.push([record.learnset.at(-1)?.[0]||1,'TACKLE']);drawPokemon();}));
   section('进化路线');record.evolutions.forEach((e,i)=>{const r=el('div');r.className='fields';choice(r,e,'kind','进化方式',opts.evolution_kinds);const p=input(e.param);p.oninput=()=>e.param=p.value;r.append(field('参数（等级 / ITEM_道具 / 0）',p));choice(r,e,'to','进化目标',names('pokemon'));r.append(btn('删除进化',()=>{record.evolutions.splice(i,1);drawPokemon();}));editor.append(r);});editor.append(btn('＋ 进化',()=>{record.evolutions.push({kind:'EVO_LEVEL',param:'16',to:'PIDGEOTTO'});drawPokemon();}));
   rows=section('招式机器兼容');opts.machines.forEach((move,i)=>{const f=input('','checkbox');f.checked=record.machines.includes(i+1);f.onchange=()=>{record.machines=record.machines.filter(n=>n!==i+1);if(f.checked)record.machines.push(i+1);record.machines.sort((a,b)=>a-b);};rows.append(field(`${i<50?'TM'+String(i+1).padStart(2,'0'):'HM'+String(i-49).padStart(2,'0')} ${move}`,f));});
   editor.append(btn('加入草稿',()=>{s.name=id.value.trim();submit();}));
 }
 async function openDiagnostic(ref){
   if(!['events','scripts','texts','trainers','rematches'].includes(ref.table))throw Error('此类内容暂不支持检查定位');
   const release=protectForm('定位检查问题'),operations=clone(value.operations);
   try{
     const destination=await api('authoring-record',{table:ref.table,id:String(ref.id),operations});
     if(destination.revision!==revision)throw Error('项目来源已变化，请重新载入后检查');
     if(!eq(value.operations,operations))throw Error('载入期间草稿已变化，请重新检查');
     mode=ref.table;modes.value=mode;baseForm();id.value=String(ref.id);template.value=String(ref.id);action.value='put';
     npcRelatedOrigin=null;scriptTextOrigin=null;
     if(mode==='events'){
       events=clone(destination.value);eventGroup=ref.path?.[0]||'objects';renderNPCs();
       const row=editor.querySelectorAll('.authoring-script')[ref.path?.[1]];row?.scrollIntoView({block:'center'});row?.querySelector('select,input')?.focus({preventScroll:true});
     }else{
       record=clone(destination.value);recordEntry=String(ref.id);
       if(mode==='scripts'){
         drawScript();const group=[...editor.querySelectorAll('.authoring-script')].find(e=>e.dataset.label===ref.path?.[1]);
         const row=group?.querySelectorAll('.authoring-step')[ref.path?.[2]];(row||group)?.scrollIntoView({block:'center'});row?.querySelector('input')?.focus({preventScroll:true});
       }else if(mode==='texts')drawText();else if(mode==='trainers')drawTrainer();else drawRematches();
     }
     rememberForm();message('已定位检查内容，读取当前项目草稿；原生动态行为仍需实际试玩核查');
   }finally{release();}
 }
 async function openRelatedContent(ref,origin){
   if(!['scripts','events','rematches','trainers','texts'].includes(ref.table))return;
   const sourceTable=mode,sourceId=id.value.trim(),operations=clone(value.operations);form.inert=true;modes.disabled=true;
   try{
     const current=await api('authoring-record',{table:sourceTable,id:sourceId,operations});
     // NPC text and trainer_id are derived from script bindings, not editable fields here.
     const comparable=v=>{const result=clone(v);if(sourceTable==='events')for(const npc of result.objects||[]){delete npc.text;delete npc.trainer_id;}return result;};
     if(!eq(comparable(current.value),comparable(sourceTable==='events'?events:record)))throw Error('当前表单有未加入草稿的修改，请先加入草稿再打开关联内容');
     if(sourceTable==='events'&&ref.table==='trainers'){
       const trainer=current.value.objects?.[ref.npcIndex]?.trainer_id;
       if(!trainer)throw Error('当前草稿中的此 NPC 已没有训练师绑定，请载入最新地图事件');
       ref={...ref,id:'TRAINER_'+trainer.replace(/^TRAINER_/,'')};
     }
     const destination=await api('authoring-record',{table:ref.table,id:String(ref.id),operations});
     if(!origin.isConnected||mode!==sourceTable||id.value.trim()!==sourceId||!eq(value.operations,operations))return;
     if(sourceTable==='events'&&['trainers','scripts'].includes(ref.table))npcRelatedOrigin={targetTable:ref.table,targetId:String(ref.id),table:'events',id:sourceId,path:['objects',ref.npcIndex]};
     if(sourceTable==='scripts'&&ref.table==='texts')scriptTextOrigin={text:String(ref.id),table:'scripts',id:sourceId,path:ref.sourcePath};
     mode=ref.table;modes.value=mode;baseForm();id.value=String(ref.id);template.value=String(ref.id);action.value='put';
     if(mode==='scripts'){
       record=clone(destination.value);recordEntry=String(ref.id);drawScript();
       const section=[...editor.querySelectorAll('.authoring-script')].find(e=>e.dataset.label===ref.path?.[1]);
       const row=section?.querySelectorAll('.authoring-step')[ref.path?.[2]];
       (row||section)?.scrollIntoView({block:'center'});row?.querySelector('input')?.focus({preventScroll:true});
     }else if(mode==='texts'){record=clone(destination.value);recordEntry=String(ref.id);drawText();
     }else if(mode==='rematches'||mode==='trainers'){
       record=clone(destination.value);recordEntry=String(ref.id);
       if(mode==='trainers')drawTrainer();
       else{drawRematches();const stage=editor.querySelectorAll('[data-rematch-stage]')[ref.path?.[1]];stage?.scrollIntoView({block:'center'});stage?.querySelector('select')?.focus({preventScroll:true});}
     }else{
       events=clone(destination.value);eventGroup=ref.path?.[0]||'objects';renderNPCs();
       const section=editor.querySelectorAll('.authoring-script')[ref.path?.[1]];
       section?.scrollIntoView({block:'center'});section?.querySelector('select')?.focus({preventScroll:true});
     }
     rememberForm();
     message('已打开关联内容，读取当前项目草稿；修改后可加入同一组草稿');
   }finally{form.inert=false;modes.disabled=false;}
 }
 function drawTrainerReferences(){
   const refs=el('div');refs.className='authoring-state-references';
   editor.append(btn('检查训练师引用（含草稿）',async()=>{
     const buttonId=id.value.trim(),operations=clone(value.operations),target=refs;
     target.replaceChildren(el('p','正在检查引用…'));
     const data=await api('authoring-references',{id:buttonId,operations});
     if(!target.isConnected||id.value.trim()!==buttonId||!eq(value.operations,operations))return;
     target.replaceChildren(el('h3',`${data.references.length} 处训练师引用`));
     for(const r of data.references){
       const row=el('div');row.append(el('p',`${r.table||r.source} ${r.id??''} · ${(r.path||[]).join(' → ')}${r.kind==='trainer_numeric'?'（数字编号）':''}`));
       if(r.table==='scripts'||r.table==='rematches'||r.table==='events'&&r.path?.[0]==='objects')row.append(btn(`打开${r.table==='scripts'?'脚本':r.table==='rematches'?'再战':'NPC'} ${r.id}`,()=>openRelatedContent(r,target)));
       target.append(row);
     }
     if(!data.references.length)target.append(el('p','没有找到引用；保存时仍会执行完整校验。'));
   }),refs);
 }
 function drawTrainerDelete(){
   const details=el('details'),confirm=input('','checkbox');
   details.append(el('summary','删除训练师与存档策略'),el('p','先解除剧情和 NPC 的训练师引用，可在同一组草稿处理。删除后保留编号占位，旧标识不能复用。'),field('遗忘旧存档中此训练师的胜利和再战记录',confirm),btn('删除训练师',async()=>{
     if(!confirm.checked)throw Error('请明确选择遗忘此训练师的旧存档记录');
     const old=id.value.trim(),op={action:'delete',table:'trainers',id:old,save_policy:'forget'};form.inert=true;modes.disabled=true;
     try{
       const current=await api('authoring-record',{table:'trainers',id:old,operations:value.operations});
       if(!eq(current.value,record))throw Error('表单有未加入草稿的修改，请先加入草稿');
       await api('content-preview',{plan:{summary:'删除训练师并处理旧存档',operations:[{tool:'content.batch',target:'project',args_json:JSON.stringify({operations:[...value.operations,op]})}]},context:{table:'project',id:'content',value:{operations:[]},revision}});
       change(()=>value.operations.push(op));baseForm();message('训练师删除已加入草稿，尚未保存');
     }finally{form.inert=false;modes.disabled=false;}
   }));editor.append(details);
 }
 function drawRematches(){
   editor.replaceChildren(el('p','标识填写基础训练师的 ID（不带 TRAINER_）。第一阶段是初战队伍，之后逐级再战，最后一阶段重复使用。删除配置只关闭再战，保留训练师和旧存档进度；重新添加会沿用进度。保存并构建后生效。'));
   const map=select([...new Set([record.map,...mapNames()])],record.map);map.onchange=()=>record.map=map.value;editor.append(field('所属地图（原生常量或地图名称）',map));
   const trainers=names('trainers').map(n=>n.replace(/^TRAINER_/,''));
   record.stages.forEach((name,i)=>{const row=el('div'),choice=select(trainers,name);row.dataset.rematchStage=String(i);choice.onchange=()=>record.stages[i]=choice.value;row.append(field(i===0?'初战训练师':'再战阶段 '+i,choice),btn('编辑此阶段训练师',()=>openRelatedContent({table:'trainers',id:'TRAINER_'+choice.value},row)));if(i>0)row.append(btn('移除阶段',()=>{record.stages.splice(i,1);drawRematches();}));editor.append(row);});
   editor.append(btn('＋ 再战阶段',()=>{if(record.stages.length>=64)throw Error('最多 64 个阶段');record.stages.push(record.stages.at(-1));drawRematches();}),btn('加入草稿',()=>submit()),btn('将再战配置删除加入草稿',()=>add({action:'delete',table:'rematches',id:id.value.trim()})));
 }
 function drawTrainer(){editor.replaceChildren();drawNPCOrigin();drawTrainerReferences();if(customTrainers().includes(id.value.trim())){drawNarrativeRename();drawTrainerDelete();}const rows=el('div');rows.className='fields';
   for(const [k,title]of [['name','训练师姓名'],['class_display','称号'],['money_mult','奖金倍率']]){const f=input(record[k],typeof record[k]==='number'?'number':'text');f.onchange=()=>record[k]=typeof record[k]==='number'?Number(f.value):f.value;rows.append(field(title,f));}editor.append(rows);
   const double=input('','checkbox');double.checked=!!record.double_battle;double.onchange=()=>record.double_battle=double.checked;rows.append(field('双打战斗',double));editor.append(el('p','双打双方需要至少两只可战斗宝可梦；脚本场景预览会使用当前训练师及招式草稿。'));
   const portrait=select([...new Set([record.pic,...(schema.trainer_pics||[]),...draftGraphics('trainer_pic')])],record.pic);portrait.onchange=()=>record.pic=portrait.value;rows.append(field('训练师立绘',portrait));
   record.party.forEach((m,i)=>{const box=el('section');box.className='authoring-script';box.append(el('h3',`队员 ${i+1}`));const fields=el('div');fields.className='fields';const species=select(names('pokemon'),m.species);species.onchange=()=>m.species=species.value;fields.append(field('宝可梦',species));for(const [k,title]of [['level','等级'],['iv','个体值']]){const f=input(m[k]||0,'number');f.onchange=()=>m[k]=Number(f.value);fields.append(field(title,f));}
     const held=select(['',...names('items')],m.held_item||'');held.onchange=()=>m.held_item=held.value||null;fields.append(field('携带道具',held));
     for(let j=0;j<4;j++){const move=select(['',...names('moves')],m.moves?.[j]||'');move.onchange=()=>{m.moves??=[];m.moves[j]=move.value;};fields.append(field('招式 '+(j+1),move));}box.append(fields,btn('移除队员',()=>{record.party.splice(i,1);drawTrainer();}));editor.append(box);});
   editor.append(btn('＋ 队员',()=>{if(record.party.length>=6)throw Error('队伍最多 6 位');record.party.push({species:'PIDGEY',level:5,iv:0,moves:[]});drawTrainer();}),btn('加入草稿',()=>{record.id=id.value.trim().replace(/^TRAINER_/,'');for(const m of record.party)m.moves=(m.moves||[]).filter(Boolean);submit();drawTrainer();}));
 }
 let npcRelatedOrigin=null,scriptTextOrigin=null;
 function drawNPCOrigin(){if(npcRelatedOrigin?.targetTable===mode&&npcRelatedOrigin.targetId===id.value.trim()){const back=npcRelatedOrigin;editor.append(btn('返回来源 NPC · '+back.id,()=>openRelatedContent(back,editor)));}}
 let encounterKind='land';
 function drawEncounters(){
   editor.replaceChildren();const types=[['land','陆地',12],['water','水面',5],['fishing','钓鱼',10],['rock_smash','碎岩',5]],kind=encounterKind,count=types.find(t=>t[0]===kind)[2];
   const tabs=el('div');tabs.setAttribute('role','tablist');tabs.setAttribute('aria-label','遭遇类型');for(const [key,label] of types){const tab=btn(label,()=>{encounterKind=key;drawEncounters();});tab.setAttribute('role','tab');tab.setAttribute('aria-selected',String(key===kind));tabs.append(tab);}editor.append(tabs);
   const group=kind==='land'?record:record[kind],enabled=input('','checkbox');enabled.checked=!!group?.mons?.length;
   enabled.onchange=()=>{if(enabled.checked){const fresh={rate:20,mons:Array.from({length:count},()=>({species:kind==='land'?'PIDGEY':kind==='rock_smash'?'GEODUDE':'MAGIKARP',min_level:3,max_level:5}))};if(kind==='land')Object.assign(record,fresh);else record[kind]=fresh;}else if(kind==='land')Object.assign(record,{rate:0,mons:[]});else record[kind]=null;drawEncounters();};editor.append(field('启用此类遭遇',enabled));
   if(enabled.checked){const rate=input(group.rate,'number');rate.min=0;rate.max=100;rate.onchange=()=>group.rate=Number(rate.value);if(kind==='fishing')editor.append(el('p','钓鱼咬钩沿用游戏规则，不使用步行遭遇率；下方概率决定咬钩后的物种。'));else editor.append(field('遭遇率',rate));
     const weights=kind==='land'?[20,20,10,10,10,10,5,5,4,4,1,1]:kind==='water'?[20,20,20,20,20]:kind==='fishing'?[70,30,60,20,20,40,40,15,4,1]:[20,20,20,20,20];
     for(const [i,m]of group.mons.entries()){const row=el('div');row.className='fields';const rod=kind==='fishing'?(i<2?'旧钓竿':i<5?'好钓竿':'超级钓竿')+' · ':'';row.append(el('span',rod+'槽位 '+(i+1)+' · '+weights[i]+'%'));const sp=select(names('pokemon'),m.species);sp.onchange=()=>m.species=sp.value;row.append(field('槽位 '+(i+1),sp));for(const [k,title]of [['min_level','最低等级'],['max_level','最高等级']]){const f=input(m[k],'number');f.min=1;f.max=100;f.onchange=()=>m[k]=Number(f.value);row.append(field(title+' '+(i+1),f));}editor.append(row);}
   }
   editor.append(el('p','各类型分别启用；钓鱼概率在每种钓竿的槽位组内计算。保存整张地图的遭遇配置，其他类型会保留。'),btn('加入草稿',submit));
 }

 function renderMapCallbacks(){
   const panel=el('details');panel.className='map-callbacks';panel.append(el('summary','地图自动脚本（进入地图、读档与每帧事件）'));const list=el('div');list.textContent='正在读取当前草稿的地图脚本…';panel.append(list);editor.append(panel);
   const map=id.value.trim(),operations=clone(value.operations);
   api('authoring-record',{table:'events',id:map,operations}).then(data=>{
     if(!panel.isConnected||id.value.trim()!==map||!eq(value.operations,operations))return;
     list.replaceChildren();if(data.revision!==revision){list.textContent='项目来源已变化，请重新载入后查看。';return;}
     list.append(el('p','这些脚本可能在进入地图或读档时改变 NPC 位置、外观和显隐。修改 NPC 交互脚本不会自动取消地图初始化。'));
     const labels={on_transition:'进入地图（对象生成前）',on_load:'载入地图',on_resume:'恢复地图',on_frame:'每帧条件',on_warp_into_map:'传送进入',on_return_to_field:'返回场景',on_dive_warp:'潜水传送'};
     for(const hook of data.map_callbacks||[]){const row=el('p');row.append(el('span',`${labels[hook.tag]||hook.tag}${hook.condition?` (${hook.condition.var} = ${hook.condition.value})`:''} · ${hook.script} `));if(hook.editable)row.append(btn('编辑自动脚本 · '+hook.script,()=>openRelatedContent({table:'scripts',id:hook.script},panel)));else row.append(el('span','尚未接入脚本编辑'));if(!hook.runnable)row.append(el('span',' · 尚未转换为可执行脚本'));list.append(row);}
     if(!data.map_callbacks?.length)list.append(el('p','此地图没有已登记的自动脚本。'));
   }).catch(e=>{if(panel.isConnected)list.textContent='无法读取地图自动脚本：'+e.message;});
 }
 function renderNPCs(){editor.replaceChildren();events.objects??=[];renderMapCallbacks();
   const tabs=el('div');tabs.setAttribute('role','tablist');tabs.setAttribute('aria-label','地图事件类型');
   for(const [group,title]of [['objects','NPC'],['coord_events','踩格触发'],['bg_events','调查 / 隐藏道具'],['marts','商店'],['connections','地图连接'],['warps','出入口']]){const tab=btn(title,()=>{eventGroup=group;renderNPCs();});tab.setAttribute('role','tab');tab.setAttribute('aria-selected',String(eventGroup===group));tabs.append(tab);}editor.append(tabs);
   if(eventGroup!=='objects'){if(eventGroup==='marts')renderShops();else if(['connections','warps'].includes(eventGroup))renderLinks();else renderOtherEvents();editor.append(btn('加入草稿',submit));return;}

   events.objects.forEach((o,i)=>{const box=el('section');box.className='authoring-script';box.append(el('h3',o.local_id||`NPC ${i+1}（原始编号）`));const fields=el('div');fields.className='fields';
     for(const [k,title,options]of [['graphics_id','外观',[...schema.graphics,...draftGraphics('npc')]],['movement_type','移动行为',schema.movements],['script','事件脚本',['0',...names('scripts')]]]){const s=select([...new Set([String(o[k]),...options])],String(o[k]));s.onchange=()=>o[k]=s.value;fields.append(field(title,s));if(k==='graphics_id'){
       const hint=el('p'),sync=()=>{const slot=s.value.match(/^OBJ_EVENT_GFX_VAR_([0-9A-F])$/)?.[1];hint.textContent=slot?`动态外观：由 VAR_OBJ_GFX_ID_${slot} 控制。用 setvar 指定外观，并在实际场景预览中确认；地图缩略图不执行脚本。`:'';hint.hidden=!slot;};
       s.onchange=()=>{o[k]=s.value;sync();};sync();fields.append(hint);
     }if(k==='script'){const edit=btn('编辑 NPC 事件脚本',()=>openRelatedContent({table:'scripts',id:o.script,npcIndex:i},box));const sync=()=>edit.disabled=!names('scripts').includes(o.script);s.onchange=()=>{o[k]=s.value;sync();};sync();fields.append(edit);}}
     if(o.trainer_id){const trainer='TRAINER_'+o.trainer_id.replace(/^TRAINER_/,'');fields.append(el('p','绑定训练师：'+trainer),btn('编辑 NPC 训练师队伍',()=>openRelatedContent({table:'trainers',id:trainer,npcIndex:i},box)));}
     for(const [k,title]of [['x','X'],['y','Y'],['elevation','高度'],['movement_range_x','横向移动范围'],['movement_range_y','纵向移动范围']]){const f=input(o[k]||0,'number');f.onchange=()=>o[k]=Number(f.value);fields.append(field(title,f));}
     const battle=select([['TRAINER_TYPE_NONE','交谈时执行脚本'],['TRAINER_TYPE_NORMAL','视线内主动挑战']],o.trainer_type);battle.onchange=()=>{o.trainer_type=battle.value;if(battle.value==='TRAINER_TYPE_NORMAL'&&!Number(o.trainer_sight_or_berry_tree_id))o.trainer_sight_or_berry_tree_id='3';};fields.append(field('训练师触发',battle));const sight=input(o.trainer_sight_or_berry_tree_id||'0','number');sight.onchange=()=>o.trainer_sight_or_berry_tree_id=sight.value;fields.append(field('视线距离',sight));const flag=input(o.flag||'0');flag.onchange=()=>o.flag=flag.value;fields.append(field('隐藏条件 FLAG（0 = 常驻）',flag));box.append(fields,btn('删除 NPC',()=>{events.objects.splice(i,1);renderNPCs();}));editor.append(box);
   });editor.append(btn('＋ NPC',()=>{let n=1;while(events.objects.some(o=>o.local_id==='STUDIO_NPC_'+n))n++;events.objects.push({local_id:'STUDIO_NPC_'+n,type:'object',graphics_id:schema.graphics.includes('OBJ_EVENT_GFX_BOY')?'OBJ_EVENT_GFX_BOY':schema.graphics[0],x:0,y:0,elevation:3,movement_type:'MOVEMENT_TYPE_FACE_DOWN',movement_range_x:0,movement_range_y:0,trainer_type:'TRAINER_TYPE_NONE',trainer_sight_or_berry_tree_id:'0',script:'0',flag:'0',text:''});renderNPCs();}),btn('加入草稿',submit));
 }
 function renderLinks(){const group=eventGroup;events[group]??=[];const title=group==='connections'?'连接':'出入口';editor.append(el('p',group==='connections'?'连接用于跨越地图边界。偏移沿相接边计算；需要双向通行时，在目标地图添加相反方向和相反偏移。':'出入口编号从 0 开始，与目标地图的出入口编号配对。地形仍需使用对应的门、楼梯或传送格。'));
   events[group].forEach((link,i)=>{const box=el('section');box.className='authoring-script';box.append(el('h3',`${title} ${i}`));const fields=el('div');fields.className='fields';const key=group==='connections'?'map_name':'dest_map_name';const target=select([...new Set([link[key]||'',...mapNames()])],link[key]||'');target.onchange=()=>link[key]=target.value;fields.append(field(`${title} ${i} 目标地图`,target));
     if(group==='connections'){const direction=select([['up','上'],['down','下'],['left','左'],['right','右']],link.direction);direction.onchange=()=>link.direction=direction.value;fields.append(field(`${title} ${i} 方向`,direction));}
     for(const [k,label]of group==='connections'?[['offset','偏移']]:[['x','X'],['y','Y'],['elevation','高度'],['dest_warp_id','目标入口编号']]){const n=input(link[k]??0,'number');n.oninput=()=>link[k]=Number(n.value);fields.append(field(`${title} ${i} ${label}`,n));}
     box.append(fields,btn(`删除${title} ${i}`,()=>{events[group].splice(i,1);renderNPCs();}));editor.append(box);
   });editor.append(btn('添加'+title,()=>{events[group].push(group==='connections'?{direction:'right',offset:0,map_name:''}:{x:0,y:0,elevation:0,dest_map_name:'',dest_warp_id:0});renderNPCs();}));
 }
 function renderShops(){events.marts??={};const mutateStock=(stock,fn)=>{const linked=JSON.stringify(events.mart)===JSON.stringify(stock);fn();if(linked)events.mart=[...stock];};editor.append(el('p','商品表由本地图脚本的“打开商店”指令使用。价格、图标和使用效果来自道具记录，可引用同组新建道具。'));
   for(const [name,stock]of Object.entries(events.marts)){const box=el('section');box.className='authoring-script';box.append(el('h3',name));stock.forEach((item,i)=>{const row=el('div');row.className='fields';const choice=select([...new Set([item,...names('items')])],item);choice.onchange=()=>mutateStock(stock,()=>{stock[i]=choice.value;});row.append(field(`${name} 商品 ${i+1}`,choice),btn('↑',()=>{if(i){mutateStock(stock,()=>{[stock[i-1],stock[i]]=[stock[i],stock[i-1]];});renderNPCs();}}),btn('移除商品',()=>{mutateStock(stock,()=>stock.splice(i,1));renderNPCs();}));box.append(row);});box.append(btn('＋ 商品',()=>{const item=[...names('items')].find(v=>v!=='NONE'&&!stock.includes(v));if(item)mutateStock(stock,()=>stock.push(item));renderNPCs();}),btn('设为默认商品表',()=>{events.mart=[...stock];message('已设为本地图默认商品；加入草稿后统一保存');}),btn('删除商品表',()=>{if(JSON.stringify(events.mart)===JSON.stringify(stock))events.mart=[];delete events.marts[name];renderNPCs();}));editor.append(box);}
   const name=input('Studio_Shop_Items');editor.append(field('新商品表标识',name),btn('＋ 商品表',()=>{if(!/^[A-Za-z_][A-Za-z0-9_]*$/.test(name.value)||events.marts[name.value])throw Error('填写唯一的商品表标识');events.marts[name.value]=['POTION'];renderNPCs();}));
 }
 function renderOtherEvents(){
   for(const [group,title]of [['coord_events','踩格触发'],['bg_events','调查 / 隐藏道具']]){if(group!==eventGroup)continue;events[group]??=[];editor.append(el('h2',title));
     events[group].forEach((e,i)=>{const box=el('section');box.className='authoring-script';box.append(el('h3',`${title} ${i+1}`));const fields=el('div');fields.className='fields';
       const textInput=(key,label,type='text')=>{const f=input(e[key]??'',type);if(key==='var'||key==='flag'){const list=el('datalist');list.id='story-state-'+group+'-'+i+'-'+key;for(const item of [...(schema.state_options||[]).map(s=>s.id),...names('states')].filter(v=>v.startsWith(key==='var'?'VAR_':'FLAG_'))){const option=el('option');option.value=item;list.append(option);}f.setAttribute('list',list.id);fields.append(list);}f.oninput=()=>e[key]=type==='number'?Number(f.value):f.value;fields.append(field(`${title} ${i+1} ${label}`,f));};
       textInput('x','X','number');textInput('y','Y','number');textInput('elevation','高度（0 = 任意）','number');
       if(group==='bg_events'){const kind=select([['sign','调查脚本'],['hidden_item','隐藏道具']],e.type);kind.onchange=()=>{e.type=kind.value;if(e.type==='hidden_item'){e.item='ITEM_POTION';e.flag='FLAG_STUDIO_HIDDEN_'+id.value.toUpperCase()+'_'+i;e.quantity=1;e.underfoot=false;e.script='0';}else e.script='0';renderNPCs();};fields.append(field(`${title} ${i+1} 类型`,kind));}
       if(group==='bg_events'){const facing=select([['ANY','任意'],['NORTH','向上'],['SOUTH','向下'],['WEST','向左'],['EAST','向右']].map(([v,label])=>['BG_EVENT_PLAYER_FACING_'+v,label]),e.player_facing_dir||'BG_EVENT_PLAYER_FACING_ANY');facing.onchange=()=>e.player_facing_dir=facing.value;fields.append(field(`${title} ${i+1} 玩家朝向`,facing));}
       if(e.type==='hidden_item'){const it=select([...new Set([...names('items')])],(e.item||'').replace(/^ITEM_/,''));it.onchange=()=>e.item='ITEM_'+it.value;fields.append(field(`${title} ${i+1} 道具`,it));textInput('flag','收集状态');textInput('quantity','数量','number');const foot=input('','checkbox');foot.checked=Boolean(e.underfoot);foot.onchange=()=>e.underfoot=foot.checked;fields.append(field(`${title} ${i+1} 在脚下拾取`,foot));}
       else {const script=select([['0','未绑定'],...new Set([e.script,...names('scripts')].filter(v=>v&&v!=='0'))],e.script||'0');script.onchange=()=>e.script=script.value;fields.append(field(`${title} ${i+1} 脚本`,script));}
       if(group==='coord_events'){textInput('var','条件变量（空 = 总是触发）');const v=input(e.var_value||'0','number');v.min=0;v.max=65535;v.oninput=()=>e.var_value=v.value;fields.append(field(`${title} ${i+1} 条件值`,v));}
       box.append(fields,btn('删除 '+title+' '+(i+1),()=>{events[group].splice(i,1);renderNPCs();}));editor.append(box);
     });editor.append(btn('＋ '+title,()=>{events[group].push(group==='coord_events'?{type:'trigger',x:0,y:0,elevation:0,var:'',var_value:'0',script:'0'}:{type:'sign',x:0,y:0,elevation:0,script:'0',text:null});renderNPCs();}));
   }
 }
 async function open(){container.inert=true;modes.disabled=true;recoveryPaused=true;try{schema=await api('authoring-schema');const fresh=await api('content?table=project&id=content');revision=fresh.revision;value={operations:[]};undo=[];redo=[];
   try{const saved=await readProjectDraft();if(saved){const history=projectHistory(saved);value=saved.value;revision=saved.revision;({undo,redo}=history);if(revision!==fresh.revision)message('项目已变化，创作草稿保留。保存会检查冲突，请先导出并重新校验。');}}catch(e){message('无法恢复创作草稿，请先备份浏览器数据：'+e.message);throw e;}await baseForm();await offerFormRecovery();mark();}finally{recoveryPaused=false;container.inert=false;form.inert=!!recoveryPending;modes.disabled=!!recoveryPending;}}
 let saving=false;
 async function save(){
  if(saving)return;saving=true;header.save.disabled=true;
  const submitted=clone(value),sentRevision=revision;let committed=false;
  try{
   const before=await readProjectDraft({checkVersion:true});
   await api('content-save',{drafts:[{table:'project',id:'content',value:submitted,revision:sentRevision}]});committed=true;
   const after=await readProjectDraft({checkVersion:true});
   if(!eq(value,submitted)||revision!==sentRevision||!eq(before,after)){
    message('提交的内容整组已保存；新草稿已保留，请先导出并重新载入核对');return;
   }
   const deleted=submitted.operations.filter(o=>o.table==='assets'&&o.action==='delete').map(o=>o.id);
   for(const id of deleted){const local=await readPixelDraft(id,{checkVersion:true});if(local&&local.dirty!==false)await archivePixelDraft(id,local);await writePixelDraft(id,null);if(localStorage.getItem('firered.studio.pixel.active')===id)localStorage.removeItem('firered.studio.pixel.active');}
   // Asset backup work can yield; check the live form once more before clearing.
   await readProjectDraft({checkVersion:true});
   if(!eq(value,submitted)||revision!==sentRevision){message('提交的内容整组已保存；新草稿已保留，请先导出并重新载入核对');return;}
   await writeProjectDraft(null);await onSaved({deletedAssets:deleted});await open();message('内容整组已保存；构建试玩后生效');
  }catch(e){message((committed?'提交的内容整组已保存；本机恢复未完成，请先导出草稿并重新载入核对：':'')+e.message);}
  finally{saving=false;header.save.disabled=!!persistenceError||!!pendingPersistence||!value.operations.length;}
 }
 function undoChange(back=false){const from=back?redo:undo,to=back?undo:redo;if(from.length){to.push(clone(value));value=from.pop();mark();}}
 modes.onchange=()=>{try{protectForm('切换内容类型')();mode=modes.value;record=null;events=null;baseForm();}catch(e){modes.value=mode;message(e.message);}};
 async function newPokemon(source='BULBASAUR',base=null){mode='pokemon';modes.value=mode;baseForm();id.value=source+'_NEW';template.value=source;record=(await api('authoring-template?table=pokemon&template='+encodeURIComponent(source)+'&id='+encodeURIComponent(id.value))).value;if(base){record.species=clone(base);record.species.name=id.value;}drawPokemon();rememberForm();}
 async function stageRegion(regionValue,nodes,sourceRevision){const operations=[{action:'put',table:'regions',id:'layout',source_revision:sourceRevision,value:{regions:clone(regionValue.regions)}}];
   for(const node of nodes){const links=regionValue.links.filter(l=>l.source===node.id).map(l=>({direction:l.direction,offset:l.offset,map_name:l.target}));const warps=regionValue.warps?.[node.id];if(eq(links,node.connections)&&(!warps||eq(warps,node.warps)))continue;
     const v=clone((hasMapRenames()?(await api('authoring-record',{table:'events',id:node.id,operations:value.operations})).value:null)||pending('events',node.id)||(pending('maps',node.id)&&!schema.maps.includes(node.id)?emptyEvents():(await api('record?table=events&id='+encodeURIComponent(node.id))).value));v.connections=links;if(warps)v.warps=clone(warps);operations.push({action:'put',table:'events',id:node.id,value:v});
   }
   change(()=>{for(const op of operations){const index=value.operations.findIndex(o=>o.table===op.table&&o.id===op.id);if(index<0)value.operations.push(op);else value.operations[index]=op;}});message('区域布局和连接已加入内容草稿，校验后可与剧情一起保存。区域原草稿仍保留。');
 }
 async function createMap(mapId,geometry){
   await open();
   if(value.operations.some(o=>o.table==='maps'&&o.id===mapId))throw Error('地图标识已在草稿中，请继续编辑已有草稿');
   const op={action:'create',table:'maps',id:mapId,value:clone(geometry)};
   const candidate=clone(value.operations);candidate.push(op);
   const layout=candidate.find(o=>o.table==='regions'&&o.id==='layout');
   if(layout?.value.regions?.length)layout.value.regions[0].positions[mapId]={x:0,y:0};
   await api('authoring-map',{id:mapId,operations:candidate});
   change(()=>{value.operations=candidate;});
 }
 async function stageMap(mapId,geometry,sourceRevision){
   await open();
   if(value.operations.some(o=>o.table==='maps'&&o.id===mapId))throw Error('地图已在内容草稿中，请打开该草稿继续编辑');
   const op={action:'put',table:'maps',id:mapId,value:clone(geometry),source_revision:sourceRevision};
   await api('authoring-map',{id:mapId,operations:[...value.operations,op]});
   add(op);
 }
 async function editMapEvents(mapId){mode='events';modes.value=mode;baseForm();id.value=mapId;template.value=mapId;action.value='put';events=clone((hasMapRenames()?(await api('authoring-record',{table:'events',id:mapId,operations:value.operations})).value:null)||pending('events',mapId)||(pending('maps',mapId)&&!schema.maps.includes(mapId)?emptyEvents():(await api('record?table=events&id='+encodeURIComponent(mapId))).value));renderNPCs();rememberForm();}
 return {open,save,protectForm,sceneObservation,editMapDeletion:mapId=>{mode='map_delete';modes.value=mode;baseForm();const source=form.querySelector('[aria-label="需要删除的地图"]');source.value=resolvedMap(mapId);source.onchange();rememberForm();},editMapIdentity:mapId=>{mode='map_identity';modes.value=mode;baseForm();form.querySelector('[aria-label="需要重命名的地图"]').value=resolvedMap(mapId);rememberForm();},selectKind:kind=>{mode=kind;modes.value=kind;record=null;events=null;baseForm();},stop:()=>{stopAudio();stopUiAnimation();},createMap,stageMap,editMapSettings,newPokemon,stageRegion,editMapEvents,updateMap:(id,geometry,{allowCreate=false,removeIfUnchanged=false}={})=>{const renamed=value.operations.findLastIndex(o=>o.table==='maps'&&o.action==='rename'&&o.new_id===id);const op=value.operations.findLast((o,i)=>i>renamed&&o.table==='maps'&&o.id===id&&o.action!=='rename');if(!op){if(renamed<0){if(!value.operations.some(o=>o.table==='events'&&o.id===id&&o.action!=='delete'))throw Error('地图已从内容草稿移除');if(!allowCreate)return;}add({action:'put',table:'maps',id,value:clone(geometry)});return;}if(op.action==='delete')throw Error('此地图已加入删除草稿');if(removeIfUnchanged&&op.action==='put'){value.operations.splice(value.operations.indexOf(op),1);mark();return;}const next={...op.value,...clone(geometry)};if(!eq(next,op.value)){op.value=next;mark();}},stageWorld:(atlas,sourceRevision)=>add({action:'put',table:'world_maps',id:'atlas',value:clone(atlas),source_revision:sourceRevision}),undo:()=>undoChange(),redo:()=>undoChange(true),selectionContext:()=>({scope:'selection_only',table:mode,id:id?.value.trim()||null,action:action?.value||null,path:clone(editingPath),form_values_included:false,...(mode==='events'?{event_group:eventGroup}:{}),...(npcRelatedOrigin?.targetTable===mode&&npcRelatedOrigin.targetId===id?.value.trim()?{source_npc:clone(npcRelatedOrigin)}:{}),...(mode==='texts'&&scriptTextOrigin?.text===id?.value.trim()?{source_script:clone(scriptTextOrigin)}:{})}),context:()=>({table:'project',id:'content',value:clone(value),revision}),dirty:()=>value.operations.length>0};
}

// Audition the same intro/loop boundaries and gain used by the game backend.
export function createMusicPreview(getRecord,onPlay=()=>{}) {
 const element=document.createElement('section');element.className='music-preview';
 const status=document.createElement('p');status.setAttribute('role','status');status.textContent='循环试听尚未播放';
 const full=document.createElement('button'),loop=document.createElement('button'),halt=document.createElement('button');
 full.textContent='试听前奏与循环';loop.textContent='仅试听循环段';halt.textContent='停止试听';halt.disabled=true;
 element.append(full,loop,halt,status);
 let context,source,gain,frame=0,generation=0,disposed=false;
 function stop(text='试听已停止') {
   ++generation;cancelAnimationFrame(frame);frame=0;
   if(source){source.onended=null;try{source.stop();}catch{}source.disconnect();source=null;}
   if(gain){gain.disconnect();gain=null;}
   halt.disabled=true;full.disabled=false;loop.disabled=false;status.textContent=text;
 }
 async function play(loopOnly) {
   stop();const request=generation;
   try {
     const r=getRecord(),channels=r.channels||1,frames=r.samples.length/channels;
     if(!Number.isInteger(r.loop_start)||!Number.isInteger(r.loop_end)||r.loop_start<0||r.loop_start>=r.loop_end||r.loop_end>frames)throw Error('循环点无效：起点必须小于终点，且都在音频范围内');
     if(!Number.isInteger(r.volume)||r.volume<0||r.volume>127)throw Error('音乐音量需要 0–127');
     const Audio=globalThis.AudioContext||globalThis.webkitAudioContext;if(!Audio)throw Error('当前浏览器不支持循环试听');
     context ||= new Audio();await context.resume();
     if(disposed||generation!==request||document.hidden)return;
     onPlay();
     const buffer=context.createBuffer(channels,r.loop_end,r.rate);
     for(let c=0;c<channels;c++){const lane=buffer.getChannelData(c);for(let i=0;i<r.loop_end;i++)lane[i]=r.samples[i*channels+c]/32768;}
     source=context.createBufferSource();gain=context.createGain();gain.gain.value=r.volume/127*.55;
     source.buffer=buffer;source.loop=true;source.loopStart=r.loop_start/r.rate;source.loopEnd=r.loop_end/r.rate;
     source.connect(gain);gain.connect(context.destination);
     const begin=source.loopStart,end=source.loopEnd,offset=loopOnly?begin:0,started=context.currentTime;
     source.start(0,offset);halt.disabled=false;full.disabled=true;loop.disabled=true;
     const update=()=>{if(!source)return;const elapsed=context.currentTime-started+offset;const at=elapsed<end?elapsed:begin+(elapsed-begin)%(end-begin);status.textContent=`${at<begin?'前奏':'循环段'} · ${at.toFixed(2)} 秒 · 循环 ${begin.toFixed(2)}–${end.toFixed(2)} 秒`;frame=requestAnimationFrame(update);};update();
   }catch(e){stop(e.message);}
 }
 full.onclick=()=>play(false);loop.onclick=()=>play(true);halt.onclick=()=>stop();
 const hidden=()=>{if(document.hidden)stop('页面隐藏，试听已停止');};document.addEventListener('visibilitychange',hidden);
 return {element,stop,dispose:()=>{disposed=true;stop();document.removeEventListener('visibilitychange',hidden);if(context){context.close().catch(()=>{});context=null;}}};
}
