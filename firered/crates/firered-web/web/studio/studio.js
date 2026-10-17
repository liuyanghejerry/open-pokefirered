import {createScriptDebugger} from './script-debugger.js';
import {persistDraftBatch,readProjectDraft,writeProjectDraft,projectDraftChange,readPixelDraft,writePixelDraft,pixelDraftChange,readEditorDraft,writeEditorDraft,recordHistory,recordDraftChange} from './project-draft.js';
import {createContentAuthoring} from './content-authoring.js';
import {mapCapacity} from './map-capacity.js';
import {mapPaletteEditor} from './map-palette-editor.js';
import {sameContent} from './content-equality.js';
import {fieldAnimationEditor} from './field-animation-editor.js';
import {newGameEditor} from './new-game-editor.js';
import {easyChatEditor,newChatDialog} from './easy-chat-editor.js';
import {machineCompatibilityEditor} from './machine-compatibility-editor.js';
import {prizeEditor} from './prize-editor.js';
import {recordIdentity} from './record-identity.js';
import {abilityHitFilter,defaultHitFilter} from './ability-hit-filter.js';
import {newFerryDialog,ferryCaptainDialog,ferryRequirementsEditor} from './ferry-editor.js';
import {healLocationEditor} from './heal-location-editor.js';
import {abilityDamageEditor} from './ability-damage-editor.js';
import {moveAnimationEditor} from './move-animation-editor.js';
import {creditsTimelineEditor} from './credits-timeline-editor.js';
import {creditsScenesEditor} from './credits-scenes-editor.js';
import {creditsEditor} from './credits-editor.js';
import {moveStatEditor,configureStatMove} from './move-stat-editor.js';
import {battlePreview} from './battle-preview.js';
import {starterEditor} from './starter-editor.js';
import {menuEditor} from './menu-editor.js';
import {tradeEditor} from './trade-editor.js';
import {shopEditor} from './shop-editor.js';
import {musicPreview,audioPlayer,stopAudio,chooseAudio} from './audio-tools.js';
import {tilesetEditor} from './tileset-editor.js';
import {scriptFlow,mapBindingsEditor} from './script-flow.js';
import {monGiftFields} from './mon-gift-dialog.js';
import {borderEditor,caveBorderEditor} from './border-editor.js';
import {choiceEditor} from './choice-editor.js';
import {growthEditor} from './growth-editor.js';
import {trainerParty} from './trainer-party.js';
import {createRegionEditor} from './region-editor.js';
import {createAssistant} from './assistant.js';
import {relatedEditor} from './related.js';
const $ = id => document.getElementById(id);
const clone = value => structuredClone(value);
const MT=globalThis.StudioMapTools;
const state = {activity:'maps', entries:[], selected:null, value:null, baseline:null, revision:null, undo:[], redo:[], generation:0, dirty:false, map:null, image:null, tile:1, stroke:null};
const cave=globalThis.StudioCave?.create({state,$,message,render,dirty,beginChange});
let pixelMapTarget=null,inspectorFocus=null,assistant=null;
function notifyContextChanged(){assistant?.refreshFocus();}
const pixels=globalThis.StudioPixels?.create({container:$('pixel-editor'),api,onContextChange:notifyContextChanged,mount:mountPixelAsset,message,openTarget:openContent,bindSource:async({target,asset,sprite})=>{const plan={summary:'绑定宝可梦图片',operations:[{tool:'species.bind-art',target:target.id,args_json:JSON.stringify({slot:target.slot,asset,sprite})}]};assistant.review(await api('content-preview',{plan,context:await contentContext()}));}});
const regions=createRegionEditor({onContextChange:notifyContextChanged,openSettings:async(id,pending)=>{await activate('project');$('content-authoring').inert=true;try{if(pending)await authoring.stageRegion(pending.value,pending.nodes,pending.revision);await authoring.editMapSettings(id);}finally{$('content-authoring').inert=false;}},stageContent:async(value,nodes,revision,kind)=>{await activate('project');if(kind==='world_maps')authoring.stageWorld(value,revision);else await authoring.stageRegion(value,nodes,revision);},container:$('region-editor'),api:regionApi,message,newMap:newMapDialog,openMap:async(id,events=false)=>{if(authoring.context().value.operations.some(o=>o.table==='maps'&&o.action!=='delete'&&(o.action==='rename'?o.new_id:o.id)===id)){if(events){await activate('project');await authoring.editMapEvents(id);}else await openDraftMap(id);}else{await activate(events?'events':'maps');await load(state.entries.find(e=>e.id===id));}},header:{save:$('save'),undo:$('undo'),redo:$('redo'),dirty:$('dirty')}});
const authoring=createContentAuthoring({openDraftMap,onSaved:async({deletedAssets=[]}={})=>{for(const id of deletedAssets)pixels?.invalidate(id);state.catalog=await api('catalog');},container:$('content-authoring'),api,message,header:{save:$('save'),undo:$('undo'),redo:$('redo'),dirty:$('dirty')}});
const locked = new Set(['name','id','local_id','object_id','graphics_id','movement_type','script','flag','trainer_type','gap','runnable']);
const abilityHealFields=['entry_heal_percent','turn_end_heal_percent','damage_taken_heal_percent','damage_dealt_heal_percent'];
const hasAbilityHealing=v=>abilityHealFields.some(k=>(v[k]||0)>0);
const labels = {machine_compatibility:"技能机兼容性",teach:"教授招式",damage_taken_filter:'受到伤害触发条件',damage_dealt_filter:'造成伤害触发条件',on_damage_taken:'受到招式伤害后自身能力变化',on_damage_dealt:'造成招式伤害后自身能力变化',damage_rules:'伤害修正规则',entry_heal_percent:'登场回复最大 HP（%，0 表示关闭）',damage_taken_heal_percent:'受到招式伤害后回复最大 HP（%，0 表示关闭）',damage_dealt_heal_percent:'造成招式伤害后回复最大 HP（%，0 表示关闭）',turn_end_heal_percent:'回合结束回复最大 HP（%，0 表示关闭）',on_turn_end:'回合结束时自身能力变化',on_entry:'登场时自身能力变化',stat:'能力项',stages:'变化等级',effect:'招式效果',secondary_effect_chance:'追加效果概率（%）',words:'正文（每行两段，末行一段）',requested_species:'需要交出的宝可梦',nickname:'收到的宝可梦昵称',ot_name:'原训练家名字',ot_id:'原训练家 ID',ot_gender:'原训练家性别',held_item:'携带道具',ivs:'个体值（HP / 攻 / 防 / 速 / 特攻 / 特防）',conditions:'华丽大赛状态（帅气 / 美丽 / 可爱 / 聪明 / 强壮）',ability_num:'特性槽位',personality:'性格值',mail_num:'邮件编号',sheen:'光泽',map_type:'地图类型',battle_scene:'战斗背景',music:'背景音乐',allow_running:'允许跑步',allow_cycling:'允许骑车',flag:'隐藏标记（0 表示始终出现）',movement_range_x:'横向活动范围（格）',movement_range_y:'纵向活动范围（格）',script:'执行脚本',var:'触发变量',var_value:'触发变量值',front_sprite:'正面精灵',back_sprite:'背面精灵',icon_sprite:'菜单精灵',footprint_sprite:'图鉴足迹',cry:'叫声资源',template_species:'种族模板',behavior:'效果模板',icon:'道具图标',heal:'回复 HP',animation:'动画模板',double_battle:'双打战斗',graphics_id:'角色外观',movement_type:'移动 / 朝向',base_hp:'HP',base_atk:'攻击',base_def:'防御',base_speed:'速度',base_spatk:'特攻',base_spdef:'特防',catch_rate:'捕获率',exp_yield:'经验',types:'属性',abilities:'特性',party:'队伍',species:'宝可梦',moves:'招式',level:'等级',power:'威力',accuracy:'命中率',price:'价格',description:'说明',display:'显示名称',name:'标识',stmts:'指令',mons:'遭遇槽位',rate:'遭遇率',min_level:'最低等级',max_level:'最高等级'};
function message(text) { $('status').textContent=text; }
async function pendingRecordVersions(){
 const result=[],allowed=new Set(['maps','assets','regions','world-maps',...(state.catalog?.tables||[]).map(t=>t.id)]);
 for(const key of Object.keys(localStorage)){
  if(!key.startsWith('firered.studio.draft.v1.')||key.endsWith('.conflict'))continue;
  const rest=key.slice('firered.studio.draft.v1.'.length),dot=rest.indexOf('.'),table=rest.slice(0,dot);
  if(dot<=0||!allowed.has(table))continue;
  try{const draft=await readEditorDraft(key,{observe:false});if(typeof draft?.revision==='string')result.push({table,id:rest.slice(dot+1),revision:draft.revision,key});}catch{}
 }
 return result;
}
async function rebasePendingRecords(records,pending){
 for(const d of records){const descriptor=pending.find(p=>p.table===d.table&&p.id===d.id);if(!descriptor)continue;
  try{const local=await readEditorDraft(descriptor.key,{observe:false,checkVersion:true});if(local?.revision===d.previous_revision)await writeEditorDraft(descriptor.key,{...local,revision:d.revision});}
  catch(e){message('项目版本已更新；已有草稿保持原样，请载入后核对：'+e.message);}
 }
 const id=recordIdentity(state.activity,state.value,recordIdentity(state.activity,state.baseline,state.selected));
 const active=records.find(d=>d.table===state.activity&&(d.id===state.selected||d.id===id)&&d.previous_revision===state.revision);
 if(active){state.revision=active.revision;dirty();}
 for(const editor of document.querySelectorAll('.related-editor'))editor.rebasePending?.(records);
}
async function api(path, body, receiptKeys) {
 const saving=body!==undefined&&['content-save','save-record','save-map','save-asset','save-regions','save-world-maps'].includes(path),pending=saving?await pendingRecordVersions():[];
 const serialized=body===undefined?undefined:JSON.stringify(saving?{...body,pending_records:pending.map(({key,...d})=>d)}:body);
 const response=await fetch('/api/studio/'+path,serialized===undefined?{}:{method:'POST',headers:{'Content-Type':'application/json'},body:serialized});
 const data=await response.json();if(!response.ok){const error=Error(data.error||response.statusText);error.status=response.status;error.code=data.code;throw error;}
 if(saving){
  const {pending_records,...sent}=JSON.parse(serialized);await rebasePendingRecords(data.rebased||[],pending);let values=[],records=[];
  if(path==='content-save'){values=sent.drafts;records=data.saved;}
  else if(path==='save-record'){values=[sent];records=[{table:sent.table,id:sent.id,revision:data.revision}];}
  else if(path==='save-map'){const {id,revision,...value}=sent;values=[{table:'maps',id,value,revision}];records=[{table:'maps',id,revision:data.revision}];}
  else if(path==='save-asset'){values=[{table:'assets',id:sent.value.id,...sent}];records=[{table:'assets',id:sent.value.id,revision:data.revision}];}
  else if(['save-regions','save-world-maps'].includes(path)){const table=path.slice(5);values=[{table,id:'overview',...sent}];records=[{table,id:'overview',revision:data.revision}];}
  if(records.length&&receiptKeys)await acknowledgeSaved(records,values.map(d=>({...d,storage_key:receiptKeys?.get(d.table+':'+d.id)})));
 }
 return data;
}
function draftKey(){return `firered.studio.draft.v1.${state.activity}.${recordIdentity(state.activity,state.value,recordIdentity(state.activity,state.baseline,state.selected))}`;}
function dirty(){
  state.dirty=JSON.stringify(state.value)!==JSON.stringify(state.baseline);
  $('dirty').textContent=state.dirty?'未保存 · 草稿留在本机':'已保存';
  const animationGroup=state.revision==='new'&&(state.activity==='move-animations'||state.activity==='moves'&&state.value?.animation===state.value?.name&&Boolean(localStorage.getItem('firered.studio.draft.v1.move-animations.'+state.value.name)));
  $('save').disabled=!state.dirty || Boolean(state.map?.readonly)||animationGroup;$('save').title=animationGroup?'新招式与独立动画需使用保存全部草稿':'';
  $('undo').disabled=!state.undo.length; $('redo').disabled=!state.redo.length;
  if(state.draftMap){const geometry=JSON.stringify(state.value);if(geometry!==state.projectMapGeometry){authoring.updateMap(state.selected,state.value,{allowCreate:state.dirty,removeIfUnchanged:!state.dirty&&!state.mapGeometryInProject});state.projectMapGeometry=geometry;}$('dirty').textContent='内容草稿 · 尚未写入项目';$('save').disabled=false;}
  if(state.stroke)return;
  if(state.selected){const key=state.draftMap?'firered.studio.map-history.v1.'+state.selected:draftKey();
    const snapshot=state.dirty||state.undo.length||state.redo.length||state.draftMap?{...(state.contentWorkflow?{_content_workflow:state.contentWorkflow}:{}),value:state.value,revision:state.revision,dirty:state.dirty,history:{undo:state.undo,redo:state.redo}}:null;
    writeEditorDraft(key,snapshot).catch(()=>message('浏览器草稿未持久化，请导出当前修改'));
  }
  if(state.activity==='moves')populateList();speciesTabStatus();notifyContextChanged();
}
function beginChange(){state.undo.push(clone(state.value));if(state.undo.length>60)state.undo.shift();state.redo=[];}
function atPath(path){let obj=state.value;for(const k of path)obj=obj[k];return obj;}
function setPath(path,value){if(!path.length)state.value=value;else{const parent=atPath(path.slice(0,-1));parent[path.at(-1)]=value;}}
function buildFields(value,path=[],depth=0){
  if(state.activity==='scripts'&&!path.length){const editor=choiceEditor(state.selected,value,next=>{beginChange();state.value=next;dirty();});if(editor)return editor;}
  if(state.activity==='items'&&path.length===1&&path[0]==='machine_compatibility')return machineCompatibilityEditor(value,state.choices.species||[],next=>{beginChange();setPath(path,next);dirty();renderForm();});
  if(state.activity==='trainers'&&path.length===1&&path[0]==='party')return trainerParty(value,state.choices||{},next=>{beginChange();setPath(path,next);renderForm();dirty();});
  if(state.activity==='abilities'&&path.length===1&&['damage_taken_filter','damage_dealt_filter'].includes(path[0]))return abilityHitFilter(value,state.choices.damage_type,next=>{beginChange();state.value[path[0]]=next;dirty();renderForm();},()=>{beginChange();delete state.value[path[0]];dirty();renderForm();});
  if(state.activity==='abilities'&&path.length===1&&path[0]==='damage_rules')return abilityDamageEditor(value,state.choices.damage_type,Boolean(state.value.on_entry?.length||state.value.on_turn_end?.length||state.value.on_damage_taken?.length||state.value.on_damage_dealt?.length||hasAbilityHealing(state.value)),next=>{beginChange();state.value.damage_rules=next;dirty();renderForm();});
  if(state.activity==='abilities'&&path.length===1&&['on_entry','on_turn_end','on_damage_taken','on_damage_dealt'].includes(path[0])){
   const group=document.createElement('div');group.className='fields';
   value.forEach((change,index)=>{
    const row=document.createElement('div');row.append(buildFields(change,[...path,String(index)],depth+1));
    const remove=document.createElement('button');remove.textContent='移除此能力变化';remove.disabled=(state.value.on_entry?.length||0)+(state.value.on_turn_end?.length||0)+(state.value.on_damage_taken?.length||0)+(state.value.on_damage_dealt?.length||0)<=1&&!hasAbilityHealing(state.value)&&!state.value.damage_rules?.length;
    remove.onclick=()=>{beginChange();value.splice(index,1);if(!value.length&&['on_damage_taken','on_damage_dealt'].includes(path[0])&&!state.value[path[0].replace('on_','')+'_heal_percent'])delete state.value[path[0].replace('on_','')+'_filter'];dirty();renderForm();};row.append(remove);group.append(row);
   });
   const add=document.createElement('button');add.textContent=path[0]==='on_turn_end'?'添加回合结束能力变化':'添加能力变化';add.style.alignSelf='start';add.style.justifySelf='start';const next=(state.choices.stat||[]).find(stat=>!value.some(c=>c.stat===stat));add.disabled=!next;
   add.onclick=()=>{beginChange();value.push({stat:next,stages:1});dirty();renderForm();};group.append(add);return group;
  }
  if(value!==null && typeof value==='object'){
    const group=document.createElement('div'); group.className='fields';
    const entries=Object.entries(value);if(state.activity==='moves'&&!path.length){const order={description:0,display:1,name:2};entries.sort(([a],[b])=>(order[a]??3)-(order[b]??3));}if(state.activity==='abilities'&&!path.length){const order={display:0,description:1,damage_rules:2,on_entry:3,entry_heal_percent:4,on_turn_end:5,turn_end_heal_percent:6,on_damage_taken:7,damage_taken_heal_percent:8,damage_taken_filter:9,on_damage_dealt:10,damage_dealt_heal_percent:11,damage_dealt_filter:12};entries.sort(([a],[b])=>(order[a]??10)-(order[b]??10));}
    for(const [key,child] of entries) {
      if((state.activity==='moves'&&key==='stat_change')||key.startsWith('_studio_')||(state.activity==='events'&&!path.length&&key==='marts'))continue;
      if(child!==null && typeof child==='object'){
        const details=document.createElement('details');if(!path.length)details.dataset.recordField=key;details.style.gridColumn='1 / -1';details.open=depth<1;
        const title=document.createElement('summary'); title.textContent=`${state.activity==='menus'&&key==='items'?'选项':labels[key]||key} · ${Object.keys(child).length}`;details.append(title);
        // Lazy fields keep large script records responsive.
        let mounted=false;const mount=()=>{if(!mounted){details.append(buildFields(child,[...path,key],depth+1));mounted=true;}};
        if(details.open)mount();else details.addEventListener('toggle',()=>{if(details.open)mount();});
        group.append(details);
      }else{const field=buildFields(child,[...path,key],depth+1);if(!path.length)field.dataset.recordField=key;group.append(field);}
    }return group;
  }
  const field=document.createElement('label');field.className='field';const label=document.createElement('span');label.textContent=state.activity==='trainers'&&path.length===1&&path[0]==='name'?'显示名称':labels[path.at(-1)]||path.at(-1)||'文本内容';
  const optionKey=path.filter(k=>!/^\d+$/.test(k)).at(-1);
  const options=typeof value==='string'?state.choices?.[state.activity==='events'&&optionKey==='script'&&['bg_events','coord_events'].includes(path[0])?'event_script':optionKey]:null;
  const input=document.createElement(options?'select':typeof value==='string' && (value.length>70 || value.includes('\n') || !path.length || (['items','moves'].includes(state.activity)&&optionKey==='description'))?'textarea':'input');
  if(options){for(const item of [...new Set([value,...options])]){const opt=document.createElement('option');opt.value=item;opt.textContent=state.activity==='abilities'&&optionKey==='stat'?({attack:'攻击',defense:'防御',speed:'速度',sp_atk:'特攻',sp_def:'特防',accuracy:'命中率',evasion:'闪避率'}[item]||item):['front_sprite','back_sprite','icon_sprite','footprint_sprite','pic','icon'].includes(optionKey)?(item?(state.choices.sprite_labels?.[item]||item):(state.activity==='species'&&!state.value.template_species?'使用原作图片':'沿用模板图片')):optionKey==='graphics_id'?(state.choices.graphics_labels?.[item]||item):optionKey==='movement_type'?(state.choices.movement_labels?.[item]||item):item;input.append(opt);}input.value=value;}
  else if(typeof value==='boolean'){input.type='checkbox';input.checked=value;}
  else if(typeof value==='number'){input.type='number';input.step='1';input.value=value;}
  else input.value=value===null?'null':value;
  if(state.activity==='abilities'&&abilityHealFields.includes(optionKey)){input.min=0;input.max=100;}
  if(state.activity==='species'&&optionKey==='display'){input.maxLength=10;input.required=true;input.title='游戏中显示的名称，最多 10 个字符';}
  const eventScript=state.activity==='events'&&path.at(-1)==='script'&&['bg_events','coord_events'].includes(path[0])&&['sign','studio_sign','trigger','studio_trigger'].includes(atPath(path.slice(0,-1))?.type);
  // Script opcodes and IDs remain stable; operands have typed controls.
  input.disabled=(state.activity==='moves'&&state.value.effect==='EFFECT_STUDIO_STAT'&&['power','secondary_effect_chance','target','target_user','makes_contact','kings_rock','protect_affected','magic_coat','snatch','mirror_move'].includes(optionKey))||path.includes('retired_hidden_flags')||(state.activity==='events'&&path.at(-1)==='type')||(state.activity==='species'&&path.includes('tmhm')) || value===null || path.at(-1)==='template_species' || (state.activity==='items' && state.value?.behavior && ['behavior','pocket','item_type','field_use_func','battle_usage'].includes(path.at(-1))) || ((locked.has(path.at(-1))&&!(state.activity==='trainers'&&path.length===1&&path[0]==='name')&&!(state.activity==='events'&&(['graphics_id','movement_type'].includes(path.at(-1))||(path[0]==='objects'&&path.at(-1)==='flag')||eventScript)))||path.at(-1)==='type_id') || (['scripts','map-scripts','trigger-scripts'].includes(state.activity) && path.includes('stmts') && path.at(-1)==='0' && path.length===4);

  input.addEventListener('change',()=>{let next=typeof value==='boolean'?input.checked:typeof value==='number'?Number(input.value):input.value;
    if(typeof value==='number'&&(!Number.isInteger(next)||input.value==='')){message('请输入整数');input.value=atPath(path);return;}
    if(state.activity==='abilities'&&abilityHealFields.includes(optionKey)&&(next<0||next>100)){message('回复比例需要 0–100 的整数');input.value=atPath(path);return;}
    if(Object.is(atPath(path),next))return;
    beginChange();setPath(path,next);if(state.activity==='abilities'&&['damage_taken_heal_percent','damage_dealt_heal_percent'].includes(optionKey)&&next===0&&!state.value['on_'+optionKey.replace('_heal_percent','')]?.length)delete state.value[optionKey.replace('_heal_percent','_filter')];if(state.activity==='moves'&&optionKey==='effect'){if(next==='EFFECT_STUDIO_STAT'&&!state.value.stat_change)state.value=configureStatMove(state.value,'attack',1,16);else if(next!=='EFFECT_STUDIO_STAT')delete state.value.stat_change;}if(eventScript)setPath([...path.slice(0,-1),'type'],path[0]==='bg_events'?'studio_sign':'studio_trigger');if(optionKey==='move_type'){setPath([...path.slice(0,-1),'type_id'],state.choices.type_ids[next]);renderForm();}else if(state.activity==='trades'||(state.activity==='species'&&path[0]==='abilities')||[...abilityHealFields,'effect','animation','icon','cry','front_sprite','back_sprite','icon_sprite','footprint_sprite','pic','music','battle_scene','map_type'].includes(optionKey))renderForm();dirty();});
  input.setAttribute('aria-label',label.textContent);field.append(label,input);
  if(state.activity==='moves'&&optionKey==='display'){input.maxLength=12;input.placeholder=state.choices.move_display_default||state.value.name;const hint=document.createElement('small');hint.textContent='留空使用原名称。最多12个字符、72像素；内部标识及引用保持不变。';field.append(hint);}
  if(state.activity==='moves'&&optionKey==='description'){input.rows=4;field.style.gridColumn='1 / -1';const hint=document.createElement('small');hint.textContent='招式说明最多四行，每行108像素。用于能力页、招式遗忘与回忆界面；修改效果后请同步修改说明。';field.append(hint);}
  if(state.activity==='items'&&optionKey==='description'){
   input.rows=3;const hint=document.createElement('small');hint.textContent='背包说明最多 3 行。修改回复量、招式等效果后，请同步修改说明。';field.append(hint);
  }
  if(state.activity==='map-settings'&&optionKey==='music'){
   const wrap=document.createElement('div'),pick=document.createElement('button');wrap.className='field';pick.type='button';pick.textContent='选择或编辑音乐…';pick.onclick=()=>{const selected=state.selected;chooseAudio('bgm',atPath(path),name=>{if(state.activity!=='map-settings'||state.selected!==selected)return;beginChange();state.choices.music=[...new Set([...(state.choices.music||[]),name])];setPath(path,name);renderForm();dirty();});};wrap.append(field,pick);return wrap;
  }
  if(state.activity==='species'&&optionKey==='cry'){
   const wrap=document.createElement('div'),pick=document.createElement('button');wrap.className='field';pick.type='button';pick.textContent='选择或导入叫声…';
   pick.onclick=()=>{const selected=state.selected;chooseAudio('sfx',atPath(path),name=>{
    if(state.activity!=='species'||state.selected!==selected)return;
    beginChange();state.choices.cry=[...new Set([...(state.choices.cry||[]),name])];setPath(path,name);renderForm();dirty();
   },{importedOnly:true});};wrap.append(field,pick);return wrap;
  }
  return field;
}
function recordResourceContext(){
 const drafts=[];for(const key of Object.keys(localStorage))if(!key.endsWith('.conflict')){try{if(key.startsWith('firered.studio.pixel.v1.'))drafts.push({table:'assets',id:key.slice('firered.studio.pixel.v1.'.length),...JSON.parse(localStorage.getItem(key))});else if(key.startsWith('firered.studio.draft.v1.')){const parts=key.slice('firered.studio.draft.v1.'.length).split('.'),table=parts.shift();if(['species','moves','move-animations'].includes(table))drafts.push({table,id:parts.join('.'),...JSON.parse(localStorage.getItem(key))});}}catch{}}
 return {drafts};
}
function resourceGallery(){
 const gallery=document.createElement('section');gallery.className='resource-gallery'+(state.activity==='map-settings'?' map-settings-previews':'');gallery.setAttribute('aria-label','资源预览');
 if(state.activity==='moves'){
  const edit=document.createElement('button');edit.textContent='编辑此招式动画';edit.onclick=()=>openContent({table:'move-animations',id:state.value.animation||state.value.name}).catch(e=>message(e.message));gallery.append(edit);
  if(state.revision==='new'){const create=document.createElement('button');create.textContent='制作独立动画';create.onclick=async()=>{try{const id=state.value.name,template=state.value.animation;if(localStorage.getItem('firered.studio.draft.v1.move-animations.'+id)){await openContent({table:'move-animations',id});return;}const source=await api('record?table=move-animations&id='+encodeURIComponent(template));if(!source.value)throw Error('请先选择一个已有动画模板');const program={...clone(source.value),enabled:true,template};const proposal=await api('content-preview',{plan:{summary:'为新招式制作独立动画',operations:[{tool:'animation.program',target:id,args_json:JSON.stringify(program)}]},context:await contentContext()});assistant.review(proposal);}catch(e){message(e.message);}};gallery.append(create);}
 }
 const resources=state.activity==='map-settings'?{cards:[]}:state.resources||{cards:[]};
 if(state.activity==='map-settings')gallery.append(musicPreview(state.value.music),battlePreview(state.value,state.resources,async terrain=>{try{const proposal=await api('content-preview',{plan:{summary:'复制战斗背景为像素预制件',operations:[{tool:'assets.copy-battle-background',target:'battle_'+terrain+'_'+Date.now().toString(36),args_json:JSON.stringify({terrain})}]},context:await contentContext()});assistant.review(proposal);}catch(e){message(e.message);}}));
 if(resources.cards.length||resources.note||resources.sounds?.length){
  const title=document.createElement('h3');title.textContent='资源预览';gallery.append(title);
  if(resources.note){const note=document.createElement('p');note.textContent=resources.note;gallery.append(note);}
  const cards=document.createElement('div');cards.className='resource-cards';
  for(const asset of resources.cards){
   const figure=document.createElement('figure'),img=document.createElement('img'),caption=document.createElement('figcaption'),source=document.createElement('small');
   img.src=asset.image;img.alt=asset.label;img.width=asset.width*2;img.height=asset.height*2;
   caption.textContent=asset.label;source.textContent=asset.source;figure.append(img,caption,source);
   if(asset.width>=8&&asset.width<=128&&asset.height>=8&&asset.height<=128){
    const edit=document.createElement('button');edit.textContent=asset.edit_target?'编辑像素素材':'复制到像素编辑器';edit.setAttribute('aria-label',asset.edit_target?'编辑'+asset.label+'像素素材':'复制'+asset.label+'到像素编辑器');
    const name=(state.value?.display||state.value?.name||state.selected)+' · '+asset.label;
    const slot={正面:'front',背面:'back',菜单图标:'icon',图鉴足迹:'footprint'}[asset.label],source_target=state.activity==='species'&&slot?{table:'species',id:state.value.name,slot}:null;
    edit.onclick=async()=>{try{if(asset.edit_target){await openContent(asset.edit_target);return;}await activate('assets');await pixels.importDraft({name,image:asset.image,source:asset.source,...(source_target?{source_target}:{}),frame_width:asset.width,frame_height:asset.height,columns:1,rows:1});}catch(e){message(e.message);}};
    figure.append(edit);
   }
   cards.append(figure);
  }gallery.append(cards);
  for(const sound of resources.sounds||[])gallery.append(audioPlayer(sound));
 }
 return {gallery,resources};
}
const speciesVisualFields=new Set(['front_sprite','back_sprite','icon_sprite','footprint_sprite','cry']);
const speciesSectionKey='firered.studio.species-section.v1';
function rememberSpeciesSection(id){try{sessionStorage.setItem(speciesSectionKey,id);}catch{}}
function speciesTabStatus(){
 if(state.activity!=='species')return;
 const status={basic:'',resources:'',growth:'',dex:''},changed=Object.keys(state.value||{}).filter(k=>JSON.stringify(state.value[k])!==JSON.stringify(state.baseline?.[k]));
 if(changed.some(k=>!speciesVisualFields.has(k)))status.basic='未保存';if(changed.some(k=>speciesVisualFields.has(k)))status.resources='未保存';
 for(const [section,record] of [['growth',state.growth],['dex',state.related]])if(record)try{const draft=JSON.parse(localStorage.getItem(`firered.studio.draft.v1.${section}.${record.id}`)||'null');if(draft)status[section]=draft.revision!==record.revision?'版本冲突':JSON.stringify(draft.value)!==JSON.stringify(record.value)?'未保存':'';}catch{}
 for(const button of $('form').querySelectorAll('.species-tabs button')){const badge=button.querySelector('small');badge.textContent=status[button.dataset.section]||'';badge.hidden=!badge.textContent;}
}
function chooseSpeciesSection(id,{scroll=false,focus=false}={}){
 const tabs=$('form').querySelector('.species-tabs');if(!tabs)return false;const selected=tabs.querySelector(`[data-section="${id}"]`);if(!selected)return false;
 rememberSpeciesSection(id);for(const button of tabs.querySelectorAll('button')){const active=button===selected;button.setAttribute('aria-selected',String(active));button.tabIndex=active?0:-1;const panel=$(button.getAttribute('aria-controls'));if(!active&&!panel.hidden)stopAudio(panel);panel.hidden=!active;}
 if(focus)selected.focus();if(scroll){const main=$('form').closest('main');main.scrollTop=Math.max(0,main.scrollTop+$('form').getBoundingClientRect().top-main.getBoundingClientRect().top-8);}
 speciesTabStatus();notifyContextChanged();return true;
}
function renderSpeciesSections(){
 const form=$('form'),children=[...form.children],gallery=children.find(c=>c.classList.contains('resource-gallery')),growth=children.find(c=>c.classList.contains('growth-editor')),dex=children.find(c=>c.classList.contains('dex-editor')),fields=children.find(c=>c.classList.contains('fields'));
 const visuals=document.createElement('div');visuals.className='fields';if(fields)for(const field of [...fields.children])if(speciesVisualFields.has(field.dataset.recordField))visuals.append(field);
 const definitions=[['basic','基础数值',children.filter(c=>![gallery,growth,dex].includes(c))],['resources','图片与声音',[gallery,visuals].filter(Boolean)],...(growth?[['growth','成长与进化',[growth]]]:[]),...(dex?[['dex','图鉴说明',[dex]]]:[])];
 const tabs=document.createElement('div');tabs.className='species-tabs';tabs.setAttribute('role','tablist');tabs.setAttribute('aria-label','宝可梦编辑分区');const panels=[];
 for(const [id,label,nodes] of definitions){const button=document.createElement('button'),name=document.createElement('span'),badge=document.createElement('small'),panel=document.createElement('section');button.type='button';button.id='species-tab-'+id;button.dataset.section=id;button.setAttribute('role','tab');button.setAttribute('aria-label',label);button.setAttribute('aria-controls','species-panel-'+id);name.textContent=label;badge.id='species-status-'+id;button.setAttribute('aria-describedby',badge.id);button.append(name,badge);button.onpointerdown=e=>{if(e.button===0)rememberSpeciesSection(id);};button.onclick=()=>chooseSpeciesSection(id,{scroll:true});button.onkeydown=e=>{const buttons=[...tabs.children],index=buttons.indexOf(button),next=e.key==='ArrowRight'?(index+1)%buttons.length:e.key==='ArrowLeft'?(index+buttons.length-1)%buttons.length:e.key==='Home'?0:e.key==='End'?buttons.length-1:null;if(next!==null){e.preventDefault();chooseSpeciesSection(buttons[next].dataset.section,{scroll:true,focus:true});}};panel.id='species-panel-'+id;panel.className='species-panel';panel.setAttribute('role','tabpanel');panel.setAttribute('aria-labelledby',button.id);panel.append(...nodes);tabs.append(button);panels.push(panel);}
 form.replaceChildren(tabs,...panels);let preferred='basic';try{preferred=sessionStorage.getItem(speciesSectionKey)||preferred;}catch{}if(!chooseSpeciesSection(preferred))chooseSpeciesSection('basic');
}
for(const event of ['change','click'])$('form').addEventListener(event,()=>queueMicrotask(speciesTabStatus));
function renderForm(){
 if(state.activity==='field-animation'){ $('form').replaceChildren(fieldAnimationEditor(state.value,state.choices,next=>{if(JSON.stringify(next)===JSON.stringify(state.value))return;beginChange();state.value=next;dirty();renderForm();message(state.dirty?'秘传技动画已更新到本机草稿':'秘传技动画与已保存内容一致');},{api,context:contentContext}));return;}
 if(state.activity==='new-game'){ $('form').replaceChildren(newGameEditor(state.value,state.choices,next=>{if(JSON.stringify(next)===JSON.stringify(state.value))return;beginChange();state.value=next;dirty();renderForm();message(state.dirty?'开局配置已更新到本机草稿':'开局配置与已保存内容一致');},id=>openContent({table:'maps',id})));return;}
 if(state.activity==='easy-chat'){ $('form').replaceChildren(easyChatEditor(state.value,next=>{if(JSON.stringify(next)===JSON.stringify(state.value))return;beginChange();state.value=next;dirty();renderForm();}));return;}

 stopAudio($('form'));
 $('rename-text').hidden=!['texts','scripts','map-scripts','trigger-scripts'].includes(state.activity)||state.revision==='new';$('rename-text').textContent=state.activity==='texts'?'重命名文本':'重命名脚本';$('rename-text').disabled=Boolean(state.value?._studio_delete);
 $('remove-record').hidden=!(state.activity==='maps'?state.catalog.maps.some(m=>m.id===state.selected&&m.custom):(['abilities','texts','scripts','map-scripts','trigger-scripts','trainers','movements'].includes(state.activity)||(state.activity==='heal-locations'&&state.selected?.startsWith('STUDIO_'))||(state.activity==='ferry-routes')||(state.activity==='ferry-ports'&&Number(state.selected)>=11)||(state.activity==='items'&&Boolean(state.value?.behavior))||(state.activity==='moves'&&Number(state.selected)>=355)||(state.activity==='species'&&Boolean(state.value?.template_species))||(state.activity==='trades'&&Number(state.selected)>=9)||(state.activity==='menus'&&Number(state.selected)>=65)||(state.activity==='trade-mail'&&Number(state.selected)>=1)))||state.revision==='new';$('remove-record').disabled=Boolean(state.value?._studio_delete);$('remove-record').textContent=state.activity==='maps'?'删除地图':'删除记录';
 if(state.activity==='move-animations'){ if(state.revision==='new')$('notice').textContent='独立动画与新招式是同一组未保存内容；请使用保存全部草稿。';$('form').replaceChildren(moveAnimationEditor(state.value,state.choices,next=>{beginChange();state.value=next;dirty();},{id:state.selected,api,context:contentContext}));return;}
 if(state.activity==='credits-timeline'){ $('form').replaceChildren(creditsTimelineEditor(state.value,state.choices,(next,redraw=true,focus=null)=>{if(focus!==null){state.timelinePage=null;state.timelineFocusIndex=focus;}beginChange();state.value=next;dirty();if(redraw)renderForm();},api,message,state.timelinePage,state.timelineFocusIndex??null,openContent,contentContext));return;}
 if(state.activity==='credits-scenes'){ $('form').replaceChildren(creditsScenesEditor(state.value,state.choices,(next,redraw=true)=>{beginChange();state.value=next;dirty();if(redraw)renderForm();},api,message));return;}
 if(state.activity==='credits'){ $('form').replaceChildren(creditsEditor(state.value,(next,redraw=true)=>{beginChange();state.value=next;dirty();if(redraw)renderForm();},state.resources,page=>openContent({table:'credits-timeline',id:'overview',page})));return;}
 if(state.activity==='movements'&&!state.value?._studio_delete){ $('form').replaceChildren(movementFields());return;}
 if(state.value?._studio_delete){const note=document.createElement('p');note.className='notice';note.textContent='此记录待删除，尚未改写项目。可在 Codex 面板撤销整组应用；保存时会重新检查引用。';$('form').replaceChildren(note);return;}
 if(['trainers','moves','items','species','trades','prizes'].includes(state.activity)){
  const key=JSON.stringify([state.activity,state.selected,state.value]);
  if(state.trainerPreviewKey!==key){
   state.trainerPreviewKey=key;
   api(state.activity==='prizes'?'prizes-preview':state.activity==='trades'?'trade-preview':state.activity==='species'?'species-preview':state.activity==='items'?'item-preview':state.activity==='moves'?'move-preview':'trainer-preview',{id:state.selected,value:clone(state.value),...(['moves','species'].includes(state.activity)?{context:recordResourceContext()}:{})}).then(resources=>{
    if(JSON.stringify([state.activity,state.selected,state.value])===key){state.resources=resources;const current=['species','moves'].includes(state.activity)&&$('form').querySelector('.resource-gallery');if(current){stopAudio(current);current.replaceWith(resourceGallery().gallery);}else renderForm();}
   }).catch(e=>message(e.message));
  }
 }

 const {gallery,resources}=resourceGallery();
 if(state.activity==='typechart'){
  const section=document.createElement('section'),note=document.createElement('p'),grid=document.createElement('div');grid.className='fields';note.textContent='当前行是攻击属性；选择对各防守属性的倍率。双属性按游戏规则组合，特性及战斗状态仍可能影响结果。保存后构建试玩生效。';section.append(note,grid);
  for(const [defense,value] of Object.entries(state.value)){const label=document.createElement('label'),select=document.createElement('select');label.textContent='对 '+defense.replace('TYPE_','');select.setAttribute('aria-label','对 '+defense.replace('TYPE_',''));for(const [n,text] of [[0,'0× · 无效'],[5,'½× · 抵抗'],[10,'1× · 普通'],[20,'2× · 克制']])select.add(new Option(text,n));select.value=value;select.onchange=()=>{beginChange();state.value[defense]=Number(select.value);dirty();};label.append(select);grid.append(label);}
  $('form').replaceChildren(section);return;
 }
 if(state.activity==='ferry-menu'){
  const panel=document.createElement('section'),note=document.createElement('p'),fields=document.createElement('div');panel.className='ferry-route-editor';fields.className='fields';note.textContent='共享渡轮菜单文案：其他目的地用于原作菜单翻页；退出用于原作和自制航线菜单。只修改文字，保留选项编号与取消行为。每项1–14个英文字符，宽度最多80像素。';panel.append(note,fields);
  for(const [key,label] of [['other','其他目的地文案'],['exit','退出文案']]){const wrap=document.createElement('label'),input=document.createElement('input');wrap.textContent=label;input.setAttribute('aria-label',label);input.maxLength=14;input.value=state.value[key];input.onchange=()=>{beginChange();state.value[key]=input.value;dirty();};wrap.append(input);fields.append(wrap);}$('form').replaceChildren(panel);return;
 }
 if(state.activity==='ferry-routes'){
  const panel=document.createElement('section'),grid=document.createElement('div'),note=document.createElement('p'),east=document.createElement('input'),number=document.createElement('input');note.textContent='这是单向航线；返程需建立反向航线，并在另一端配置船员。原作船票菜单保持独立。';panel.className='ferry-route-editor';grid.className='fields';panel.append(note,grid);const syncTitle=()=>{const label=state.selected+' · '+(state.value.eastbound?'向东':'向西')+' · '+state.value.number+'号',entry=state.entries.find(e=>e.id===state.selected);if(entry)entry.label=label;$('title').textContent=label;populateList();};syncTitle();
  for(const [input,label,key,type] of [[east,'向东航行','eastbound','checkbox'],[number,'船号','number','number']]){const wrap=document.createElement('label');wrap.textContent=label;input.type=type;input.setAttribute('aria-label',label);if(type==='checkbox')input.checked=state.value[key];else{input.value=state.value[key];input.min=1;input.max=99;input.step=1;}input.onchange=()=>{beginChange();state.value[key]=type==='checkbox'?input.checked:Number(input.value);dirty();syncTitle();};wrap.append(input);grid.append(wrap);}
  panel.append(ferryRequirementsEditor(state.value.requirements,state.choices.item,next=>{beginChange();state.value.requirements=next;dirty();}));
  for(const id of state.selected.split(':')){const button=document.createElement('button');button.textContent='打开港口 '+id;button.onclick=()=>openContent({table:'ferry-ports',id}).catch(e=>message(e.message));panel.append(button);}$('form').replaceChildren(panel);return;
 }
 if(state.activity==='ferry-ports'){
  const panel=document.createElement('section'),note=document.createElement('p'),fields=document.createElement('div');fields.className='fields';note.textContent=Number(state.selected)<11?'港口编号沿用原作剧情与船票分支；自制航线独立配置。特殊目的地不占普通菜单行。':'自制港口使用渡轮航线和船员剧情。配置反向航线，并在两端分别绑定船员，才能往返。';panel.append(note,fields);
  const commit=(key,value)=>{if(state.value[key]===value)return;beginChange();state.value[key]=value;dirty();};
  const list=document.createElement('datalist');list.id='ferry-port-maps';for(const map of state.choices.maps)list.append(new Option(map,map));panel.append(list);
  for(const [key,label] of [['name','菜单名称'],['map','靠岸地图'],['x','靠岸 X'],['y','靠岸 Y']]){
   if(key==='name'&&state.value.name===null)continue;const wrap=document.createElement('label'),input=document.createElement('input');wrap.textContent=label;input.setAttribute('aria-label',label);input.type=['x','y'].includes(key)?'number':'text';input.value=state.value[key];if(input.type==='number'){input.min=0;input.step=1;}if(key==='name')input.maxLength=14;if(key==='map')input.setAttribute('list',list.id);input.onchange=()=>commit(key,input.type==='number'?Number(input.value):input.value);wrap.append(input);fields.append(wrap);
  }
  const open=document.createElement('button');open.textContent='打开靠岸地图';open.onclick=()=>openContent({table:'maps',id:state.value.map}).catch(e=>message(e.message));panel.append(open);const captain=document.createElement('button');captain.textContent='配置渡轮船员';captain.onclick=()=>ferryCaptainDialog({id:state.selected,value:clone(state.value),api,context:contentContext,review:p=>assistant.review(p)}).catch(e=>message(e.message));panel.append(captain);$('form').replaceChildren(panel);return;
 }
 if(state.activity==='heal-locations'){
  const panel=healLocationEditor(state.value,state.choices,{api,change:next=>{beginChange();state.value=next;dirty();},open:(table,id)=>openContent({table,id}),activate:async map=>{try{const p=await api('content-preview',{plan:{summary:'激活治疗点 '+state.selected,operations:[{tool:'heal.activate',target:map,args_json:JSON.stringify({location:state.selected})}]},context:await contentContext()});assistant.review(p);}catch(e){message(e.message);}}});$('form').replaceChildren(panel);return;
 }
 const flow=['scripts','map-scripts','trigger-scripts'].includes(state.activity)?scriptFlow({id:state.selected,value:state.value,targets:state.scriptTargets,commands:state.scriptCommands,operands:state.scriptOperands,movements:state.movementTargets,change:next=>{beginChange();state.value=next;dirty();renderForm();},open:async(table,id)=>{try{await activate(table);await load(state.entries.find(e=>e.id===id));}catch(e){message(e.message);}}}):null;
 const bindings=state.activity==='map-bindings'?mapBindingsEditor(state.value,state.choices,next=>{beginChange();state.value=next;dirty();}):null;
 const starter=state.activity==='scripts'?starterEditor(state.selected,state.value,state.choices,currentContent,async operation=>{const proposal=await api('content-preview',{plan:{operations:[operation]},context:await contentContext()});assistant.review(proposal);},message):null;
 let resourcePanel=gallery;
 if(state.activity==='prizes'){resourcePanel=document.createElement('details');const summary=document.createElement('summary');summary.textContent=`奖品资源预览 · ${resources.cards.length}`;resourcePanel.append(summary,gallery);}
 $('form').replaceChildren(resourcePanel,...(state.activity==='moves'?[moveStatEditor(state.value,next=>{beginChange();state.value=next;dirty();renderForm();})]:[]),...(starter?[starter]:[]),...(bindings?[bindings]:flow?[flow]:[state.activity==='prizes'?prizeEditor(state.value,state.choices,next=>{beginChange();state.value=next;dirty();renderForm();}):buildFields(state.value)]));
 if(state.activity==='abilities'&&!Object.hasOwn(state.value,'damage_rules')){const add=document.createElement('button');add.textContent='配置伤害修正规则';add.onclick=()=>{beginChange();state.value.damage_rules=[];dirty();renderForm();};$('form').prepend(add);}
 if(state.activity==='abilities')for(const [key,label]of [['entry_heal_percent','登场'],['turn_end_heal_percent','回合结束'],['damage_taken_heal_percent','受伤'],['damage_dealt_heal_percent','造成伤害']])if(!Object.hasOwn(state.value,key)){const add=document.createElement('button');add.textContent='配置'+label+'回复';add.onclick=()=>{beginChange();state.value[key]=0;dirty();renderForm();};$('form').prepend(add);}
 if(state.activity==='abilities')for(const [key,trigger,title]of [['damage_taken_filter','on_damage_taken','配置受伤触发条件'],['damage_dealt_filter','on_damage_dealt','配置造成伤害触发条件']])if((state.value[trigger]?.length||state.value[trigger.replace('on_','')+'_heal_percent'])&&!Object.hasOwn(state.value,key)){const add=document.createElement('button');add.textContent=title;add.onclick=()=>{beginChange();state.value[key]=defaultHitFilter();dirty();renderForm();};$('form').prepend(add);}
 if(state.activity==='abilities')for(const [key,title] of [['on_damage_taken','配置受伤触发效果'],['on_damage_dealt','配置造成伤害触发效果']])if(!Object.hasOwn(state.value,key)){const add=document.createElement('button');add.textContent=title;add.onclick=()=>{beginChange();state.value[key]=[];dirty();renderForm();};$('form').prepend(add);}
 if(state.activity==='abilities'&&!Object.hasOwn(state.value,'on_turn_end')){const add=document.createElement('button');add.textContent='配置回合结束效果';add.onclick=()=>{beginChange();state.value.on_turn_end=[];dirty();renderForm();};$('form').prepend(add);}
 if(state.activity==='events')$('form').prepend(menuEditor(state.value,state.choices,async({menu,npc,script,responses,cancel})=>{
  const op=(tool,target,args)=>({tool,target,args_json:JSON.stringify(args)}),labels=responses.map((_,i)=>script+'_Text_'+i),cancelLabel=script+'_Text_Cancel';
  const operations=responses.map((value,i)=>op('text.create',labels[i],{value}));operations.push(op('text.create',cancelLabel,{value:cancel}),op('script.menu',script,{menu,responses:labels,cancel:cancelLabel}),op('npc.bind-script',state.selected,{local_id:npc,script}));assistant.review(await api('content-preview',{plan:{summary:'配置 NPC 多选对话：'+script,operations},context:await contentContext()}));
 },message));
 if(state.activity==='events')$('form').prepend(tradeEditor(state.value,state.choices,async({trade,npc,script,texts})=>{
  const op=(tool,target,args)=>({tool,target,args_json:JSON.stringify(args)}),args={trade},operations=[];
  for(const [key,value] of Object.entries(texts)){args[key]=script+'_Text_'+key;operations.push(op('text.create',args[key],{value}));}
  operations.push(op('script.trade',script,args),op('npc.bind-script',state.selected,{local_id:npc,script}));
  assistant.review(await api('content-preview',{plan:{summary:'配置 NPC 交换：'+script,operations},context:await contentContext()}));
 },message));
 if(state.activity==='events')$('form').prepend(shopEditor(state.value,state.choices,next=>{beginChange();state.value=next;dirty();renderForm();},async(label,items,npc,script)=>{
  const op=(tool,target,args)=>({tool,target,args_json:JSON.stringify(args)}),plan={summary:'配置商店：'+label,operations:[op('shop.stock',state.selected,{label,items}),op('script.program',script,{stmts:{[script]:[['lock',[]],['faceplayer',[]],['pokemart',[label]],['release',[]],['end',[]]]}}),op('npc.bind-script',state.selected,{local_id:npc,script})]};assistant.review(await api('content-preview',{plan,context:await contentContext()}));
 },message));
 if(flow&&state.activity==='scripts'){const editor=choiceEditor(state.selected,state.value,next=>{beginChange();state.value=next;render();});if(editor)$('form').prepend(editor);}
 if(state.activity==='encounters'){const controls=document.createElement('div');controls.className='assistant-actions';for(const [kind,name,count] of [['land','草地',12],['water','水面',5],['fishing','钓鱼',10],['rock_smash','碎岩',5]]){const enabled=kind==='land'?state.value.mons.length>0:Boolean(state.value[kind]);const b=document.createElement('button');b.textContent=(enabled?'移除':'启用')+name+'遭遇';b.onclick=()=>{beginChange();if(enabled){if(kind==='land'){state.value.rate=0;state.value.mons=[];}else delete state.value[kind];}else{const group={rate:kind==='land'?20:kind==='water'?2:20,mons:Array.from({length:count},()=>({species:'RATTATA',min_level:5,max_level:5}))};if(kind==='land')Object.assign(state.value,group);else state.value[kind]=group;}render();};controls.append(b);}$('form').prepend(controls);}
 if(state.activity==='ability-text'){const note=document.createElement('p');note.className='hint';note.textContent='显示在宝可梦能力页的一行说明，最多32个字符；此处修改文案，特性效果沿用游戏规则。';$('form').prepend(note);}
 if(state.activity==='species'){const abilities=document.createElement('section');abilities.className='related-editor';const title=document.createElement('h3');title.textContent='特性说明';abilities.append(title);for(const name of [...new Set(state.value.abilities||[])].filter(n=>n!=='NONE')){const button=document.createElement('button');button.textContent='编辑 '+name+' 的说明';button.onclick=async()=>{button.disabled=true;try{const data=await api('record?table=ability-text&id='+encodeURIComponent(name));const panel=relatedEditor({table:'ability-text',id:name,label:'特性说明 · '+name,path:[],...data},api);button.replaceWith(panel);}catch(e){button.disabled=false;message(e.message);}};abilities.append(button);}$('form').append(abilities);}
 if(state.related)$('form').append(relatedEditor(state.related,api,undefined,undefined,undefined,{showResources:state.activity!=='species'}));
 if(state.growth){
  const generation=state.generation,selected=state.selected;
  $('form').append(growthEditor(state.growth,api,async()=>{
   const fresh=await api('record?table=species&id='+encodeURIComponent(selected));
   if(generation!==state.generation||selected!==state.selected)return;
   const before=clone(state.baseline),after=clone(fresh.value);delete before.tmhm;delete after.tmhm;
   if(JSON.stringify(before)!==JSON.stringify(after)){message('成长已保存，但基础数据也有变化，请重新载入宝可梦');return;}
   state.revision=fresh.revision;state.baseline.tmhm=clone(fresh.value.tmhm);state.value.tmhm=clone(fresh.value.tmhm);
   state.undo=[];state.redo=[];state.growth=fresh.growth;dirty();renderForm();message('成长数据已保存');
  },state.revision==='new'?{saveDraft:saveNewSpecies}:{}));
 }

 if(state.activity==='events'&&needsNpcIdentity(state.value)){const button=document.createElement('button');button.textContent='补齐 NPC 标识';button.onclick=identifyCurrentNpcs;$('form').prepend(button);}
 if(state.activity==='species')renderSpeciesSections();
}
function paintMap(){
  if(!state.map||!state.image)return;
  if(!syncLayout())return;
  const {width,height}=state.map, canvas=$('map'), zoom=Number($('zoom').value);
  canvas.width=width*16;canvas.height=height*16;canvas.style.width=`${width*16*zoom}px`;canvas.style.height=`${height*16*zoom}px`;
  canvas.dataset.npcCount=String((state.npcImages||[]).length);
  const ctx=canvas.getContext('2d');ctx.imageSmoothingEnabled=false;ctx.fillStyle='#263139';ctx.fillRect(0,0,canvas.width,canvas.height);
  const sourceDrawn=cave?.draw(ctx);
  for(let i=0;!sourceDrawn&&i<state.value.blocks.length;i++){
    const b=state.value.blocks[i],id=b&1023,x=i%width*16,y=Math.floor(i/width)*16;
    ctx.drawImage(state.image,id%16*16,Math.floor(id/16)*16,16,16,x,y,16,16);
    if($('overlay').checked&&(b&3072)){ctx.fillStyle='#f4566266';ctx.fillRect(x,y,16,16);}
  }
  for(const npc of [...state.npcImages||[]].reverse().sort((a,b)=>a.y-b.y)){ctx.drawImage(npc.decoded,npc.x*16-Math.floor((npc.width-16)/2),npc.y*16+16-npc.height,npc.width,npc.height);}
  if(sourceDrawn)cave.drawForeground(ctx);
  else if(state.foregroundImage)for(let i=0;i<state.value.blocks.length;i++){
    const id=state.value.blocks[i]&1023,x=i%width*16,y=Math.floor(i/width)*16,extra=(state.value.extra||[])[id-state.map.extra_start];
    if(extra){const brush=state.map.terrain.find(b=>b.id===extra.terrain);if(state.map.layers?.[brush.center]===1)continue;for(const [q,p]of brush.variants[extra.mask].pieces.entries()){ctx.save();ctx.translate(x+q%2*8,y+Math.floor(q/2)*8+(p.flip_y?8:0));if(p.flip_y)ctx.scale(1,-1);ctx.drawImage(state.foregroundImage,p.id%16*16+p.q%2*8,Math.floor(p.id/16)*16+Math.floor(p.q/2)*8,8,8,0,0,8,8);ctx.restore();}}
    else if(state.map.layers?.[id]!==1)ctx.drawImage(state.foregroundImage,id%16*16,Math.floor(id/16)*16,16,16,x,y,16,16);
  }
  for(const [kind,color] of [['warps','#6bdfed'],['objects','#ffc77e'],['coord_events','#9bda9b'],['bg_events','#c9a7f4']])for(const e of state.map.events[kind]||[]){ctx.strokeStyle=color;ctx.lineWidth=1;ctx.strokeRect(e.x*16+.5,e.y*16+.5,15,15);}
  if($('grid-map').checked){ctx.strokeStyle='#192b3a88';ctx.lineWidth=.5;ctx.beginPath();for(let x=0;x<=width;x++){ctx.moveTo(x*16,0);ctx.lineTo(x*16,height*16);}for(let y=0;y<=height;y++){ctx.moveTo(0,y*16);ctx.lineTo(width*16,y*16);}ctx.stroke();}
  if(state.dragBox){const [a,b]=state.dragBox;ctx.strokeStyle='#fff';ctx.lineWidth=1;ctx.strokeRect(Math.min(a[0],b[0])*16+.5,Math.min(a[1],b[1])*16+.5,(Math.abs(a[0]-b[0])+1)*16-1,(Math.abs(a[1]-b[1])+1)*16-1);}
  else if(state.hover){const [x,y]=state.hover,p=brushPattern();if($('cursor-outline').checked){ctx.strokeStyle='white';ctx.lineWidth=1;const smart=smartEnabled({shiftKey:state.hoverShift});ctx.strokeRect(x*16+.5,y*16+.5,(smart?2:p.width)*16-1,(smart?2:p.height)*16-1);}if($('player-view').checked){ctx.strokeStyle='#ffd487';ctx.strokeRect(x*16+8-120,y*16+8-80,240,160);}}
}
function render(){if(state.map){paintMap();drawAtlas();renderSelection();}else renderForm();dirty();}
function populateList(){
 const moveSearch=entry=>{
  if(state.activity!=='moves')return entry.search_text||'';
  if(entry.id===state.selected&&state.value)return state.value.display||'';
  try{const draft=JSON.parse(localStorage.getItem('firered.studio.draft.v1.moves.'+(entry.content_id||entry.id))||'null');if(draft?.value)return draft.value.display||'';}catch{}
  return entry.search_text||'';
 };
 const q=$('search').value.toLowerCase();const filtered=state.entries.filter(e=>(e.label+' '+e.id+' '+moveSearch(e)).toLowerCase().includes(q)&& (state.activity!=='trainers'||$('show-reserved').checked||e.referenced||e.draft||Boolean(q)));
 $('records').replaceChildren();for(const entry of filtered.slice(0,250)){
 const button=document.createElement('button');button.textContent=(entry.label||entry.id)+(entry.placeholder?' · 占位队伍':'');button.classList.toggle('selected',entry.id===state.selected);button.onclick=()=>load(entry).catch(e=>message(e.message));$('records').append(button);}
 if(filtered.length>250){const p=document.createElement('p');p.textContent=`显示前 250 / ${filtered.length} 项，请搜索缩小范围`;$('records').append(p);}
}
async function load(entry,supplied=null){
 if(!supplied&&state.activity==='maps'){let name=entry.id;for(const o of authoring.context().value.operations)if(o.table==='maps'&&o.id===name){if(o.action==='rename')name=o.new_id;else if(o.action==='delete')throw Error('此地图已加入删除草稿，请先撤销删除或保存内容');}if(name!==entry.id)return openDraftMap(name);}
 if(!supplied&&state.activity==='maps'&&authoring.context().value.operations.some(o=>o.table==='maps'&&o.action!=='delete'&&(o.action==='rename'?o.new_id:o.id)===entry.id))return openDraftMap(entry.id);
 inspectorFocus=null;$('context-panel').hidden=true;const generation=++state.generation;state.loading=generation;notifyContextChanged();message('载入中…');
 const pendingMap=await readEditorDraft(`firered.studio.draft.v1.maps.${entry.id}`,{observe:false});
 const creating=Boolean(!supplied&&pendingMap?.revision==='new'&&pendingMap.value?.template_map&&pendingMap.value.events_json);
 const data=supplied||(creating&&state.activity==='maps'&&pendingMap.value.source_document?await api('map-draft',{id:entry.id,value:pendingMap.value}):await api(state.activity==='maps'?'map?id='+encodeURIComponent(creating?pendingMap.value.template_map:entry.id):'record?table='+state.activity+'&id='+encodeURIComponent(creating?pendingMap.value.template_map:entry.id)));
 if(creating){
  const emptyEvents=JSON.parse(pendingMap.value.events_json);
  if(state.activity==='events')Object.assign(data,{id:entry.id,source:'新地图草稿 · '+entry.id,value:emptyEvents,revision:'new',resources:{cards:[]}});
  else{const eventDraft=JSON.parse(localStorage.getItem(`firered.studio.draft.v1.events.${entry.id}`)||'null');const events=eventDraft?.value||emptyEvents;Object.assign(data,{id:entry.id,revision:'new',events,npcs:[],readonly:false});if(!pendingMap.value.source_document)delete data.authoring;}
 }

 if(generation!==state.generation)return;
 let pendingEventWarning='';
 if(state.activity==='maps'){
  const bundles=recordResourceContext().drafts.filter(d=>d.table==='assets'&&!d.value?._studio_delete).map(d=>d.value);let redrawNpcs=Boolean(creating||bundles.length);
  if(!creating){
   const eventDraft=JSON.parse(localStorage.getItem(`firered.studio.draft.v1.events.${entry.id}`)||'null');
   if(eventDraft){
    const saved=await api('record?table=events&id='+encodeURIComponent(entry.id));
    const paired=!eventDraft.value?._studio_map_shift||JSON.stringify(eventDraft.value._studio_map_shift)===JSON.stringify(pendingMap?.value?._studio_map_shift);
    if(eventDraft.revision===saved.revision&&paired){data.events=eventDraft.value;redrawNpcs=true;}
    else pendingEventWarning=paired?'NPC / 事件源版本已变化，地图仍显示已保存对象；请处理事件草稿冲突。':'整图位移的地图与事件草稿未配对，暂不预览事件草稿。';
   }
  }
  if(redrawNpcs)data.npcs=(await api('events-preview',{value:data.events,bundles})).npcs;
  data.events_draft_warning=pendingEventWarning;
  if(generation!==state.generation)return;
 }
 state.draftMap=Boolean(data.draft_map);state.mapGeometryInProject=state.draftMap&&authoring.context().value.operations.some(o=>o.table==='maps'&&(o.action==='rename'?o.new_id:o.id)===entry.id);
 state.scriptOperands=data.script_operands||{};state.scriptCommands=data.script_commands||{};state.movementTargets=data.movement_targets||[];state.scriptTargets=data.script_targets||{};state.growth=data.growth;state.related=data.related;state.usage=data.usage;state.resources=data.resources||{cards:[]};state.npcImages=[];state.selected=entry.id;state.choices=data.choices||{};state.map=state.activity==='maps'?data:null;document.body.classList.toggle('map-mode',Boolean(state.map));if(state.map){$('remove-record').hidden=!state.catalog.maps.some(m=>m.id===entry.id&&m.custom);$('remove-record').disabled=false;$('remove-record').textContent='删除地图';}state.value=clone(state.map?{tileset_map:data.tileset_map??null,tileset_revision:data.tileset_revision,width:data.width,height:data.height,blocks:data.blocks,extra:data.extra||[],border_fill:data.border_fill??null,border_pattern:data.border_pattern??null,custom_tilesets:data.custom_tilesets||[],...(data.material_trim?{material_trim:data.material_trim}:{}),...(data.palette_overrides&&!data.authoring?{palette_overrides:data.palette_overrides}:{}),...(data.authoring?{source_document:data.authoring.document}:{})}:data.value);state.baseline=clone(state.value);state.revision=data.revision;state.undo=[];state.redo=[];
 state.projectMapGeometry=JSON.stringify(state.value);state.contentWorkflow=null;
 let recovered=false,conflict=false;
 const key=state.draftMap?'firered.studio.map-history.v1.'+state.selected:draftKey();
 const draft=await readEditorDraft(key);if(generation!==state.generation)return;
 if(draft){
  if(state.draftMap){if(JSON.stringify(draft.value)===JSON.stringify(state.value)){const h=recordHistory(draft);state.undo=h.undo;state.redo=h.redo;}}
  else if(draft.revision===state.revision){state.contentWorkflow=draft._content_workflow||null;const h=recordHistory(draft);state.value=state.map&&Array.isArray(draft.value)?{width:data.width,height:data.height,blocks:draft.value,extra:[]}:draft.value;state.undo=h.undo;state.redo=h.redo;recovered=true;}
  else if(draft.dirty!==false){conflict=true;await writeEditorDraft(key+'.conflict',draft);}
 }

 if(state.activity==='credits'&&state.value.pages.some(p=>!p.id)){const result=await api('content-preview',{plan:{operations:[{tool:'credits.replace',target:'overview',args_json:JSON.stringify(state.value)}]}});if(generation!==state.generation)return;state.value=result.drafts[0].value;}
 if(state.activity==='species'&&state.revision==='new'&&state.value?.template_species){
  const template=await api('record?table=species&id='+encodeURIComponent(state.value.template_species));
  if(generation!==state.generation)return;
  state.growth={...clone(template.growth),id:entry.id,revision:'new'};
 }
 if(data.authoring&&!state.value.source_document){state.value=clone(state.baseline);message('旧图块草稿已保留；洞穴现在使用源图层笔刷');}
 if(data.authoring&&!recovered){try{const old=JSON.parse(localStorage.getItem('johto.map-editor.draft.v1.'+data.authoring.document.id)||'null');if(old&&old.revision===data.authoring.revision){state.value.source_document=old.document;recovered=true;}}catch{}}
 $('export-conflict').hidden=!localStorage.getItem(draftKey()+'.conflict');
 if(state.activity==='trainers'&&data.value){entry.label=data.value.name+' · '+data.value.id;populateList();}
 $('empty').hidden=true;$('content').hidden=false;$('title').textContent=entry.label||entry.id;$('source').textContent=state.map?`${data.width} × ${data.height} · ${data.generated?'城都地图':'火红地图'}`:data.source;
 if(state.value?._studio_delete){state.map=null;document.body.classList.remove('map-mode');$('map-tools').hidden=true;$('map-area').hidden=true;$('form').hidden=false;renderForm();dirty();populateList();return;}
 $('map-tools').hidden=!state.map;$('map-area').hidden=!state.map;$('form').hidden=Boolean(state.map);
 $('notice').textContent=state.map?(data.readonly?'这张城都地图由生成器管理；请在地图工坊编辑已接入的源项目。此处可查看图块、NPC 和出口。':'选择元瓦片绘制地形；碰撞与高度分别编辑。NPC 显示初始精灵，方框表示事件脚下位置；包含剧情隐藏对象，未解析的动态外观保留方框。事件格碰撞受保护。'):(['scripts','map-scripts','trigger-scripts'].includes(state.activity)?'脚本支持流程查看和参数编辑；可执行脚本可启用结构编辑，新增分支或增删、移动指令。保存后构建试玩验证剧情。':state.activity==='menus'?'选项编号从 0 开始；按 B 取消返回 127。已有菜单的标识和选项数量固定，改文字后构建试玩生效。':state.activity==='trainers'?'可配置 1–6 名队伍成员及每名成员的 0–4 个招式。空招式按等级生成；保存后构建试玩生效。':'修改先保存在本机草稿。保存内容后，构建试玩查看效果。');
 if(state.activity==='encounters')$('notice').textContent='按地形启用遭遇表，配置宝可梦、等级范围和遭遇率。槽位数量沿用游戏概率分配；地图上还需放置可触发相应遭遇的草丛、水面或碎岩。';
 if(state.activity==='encounters'&&pendingMap?.revision==='new')$('notice').textContent+=' 当前地图尚未保存，请使用保存全部草稿，让地图与遭遇表一起生效。';
 if(creating&&state.activity==='events')$('notice').textContent='新地图的 NPC 与出口草稿：可修改位置、外观和朝向；使用保存全部草稿，让地图及关联脚本、对话一起生效。';
 if(state.usage)$('notice').textContent+=(state.usage.note?' '+state.usage.note:'')+(state.usage.referenced?' 已被剧情脚本引用。':' 未找到直接脚本引用；可能为保留记录或由特殊战斗入口使用。');
 if(state.map){
  $('add-npc').disabled=Boolean(data.readonly);$('identify-npcs').hidden=!needsNpcIdentity(data.events);
  if(creating)$('notice').textContent='新地图草稿：可绘制地形、调整尺寸并新增 NPC；与关联对话等内容一起保存。';
  const image=new Image();image.src=data.atlas;await image.decode();if(generation!==state.generation)return;state.baseImage=image;state.image=image;state.baseValid=[...data.valid];state.atlasExtraKey=null;state.mountCache=new Map([[JSON.stringify([data.tileset_map||null,data.custom_tilesets||[],data.material_trim||null,data.authoring?.document.palette_overrides||data.palette_overrides||null]),{...data,image,foregroundImage:state.foregroundImage,valid:data.valid.filter(id=>id<data.extra_start||id>=data.custom_start),custom_start:data.custom_start,custom_packs:data.custom_packs}]]);state.mountPending=null;
  const foreground=new Image();foreground.src=data.foreground_atlas||data.atlas;await foreground.decode();if(generation!==state.generation)return;state.foregroundImage=foreground;state.mountCache.get(JSON.stringify([data.tileset_map||null,data.custom_tilesets||[],data.material_trim||null,data.authoring?.document.palette_overrides||data.palette_overrides||null])).foregroundImage=foreground;
  const npcs=await Promise.all((data.npcs||[]).filter(n=>!n.missing).map(async npc=>{const decoded=new Image();decoded.src=npc.image;await decoded.decode();return {...npc,decoded};}));
  if(generation!==state.generation)return;state.npcImages=npcs;
  state.pattern=null;state.tile=1;state.hover=null;state.dragBox=null;state.atlasBox=null;syncLayout();setupTerrain();await cave?.setup(data.authoring);setupMaterialGroups();drawAtlas();renderSelection();renderPrefabs();
  for(const el of [$('collision'),$('elevation')])el.disabled=data.readonly;
  renderMapEventList(data,creating);
  if(!data.readonly){const b=document.createElement('button');b.textContent='编辑本地图的属性与音乐';b.onclick=async()=>{try{const id=data.id;await activate('project');await authoring.editMapSettings(id);}catch(e){message(e.message);}};$('events').append(b);}
  if(!data.readonly){const b=document.createElement('button');b.textContent='编辑本地图的 NPC 与出口';b.onclick=async()=>{try{const id=data.id;if(state.draftMap){await activate('project');await authoring.editMapEvents(id);return;}await activate('events');await load(state.entries.find(e=>e.id===id));}catch(e){message(e.message);}};$('events').append(b);}
  if(!data.readonly&&(state.catalog.maps.some(m=>m.id===data.id&&m.custom)||(state.draftMap&&data.template_map!==data.id))){const b=document.createElement('button');b.textContent='重命名本地图';b.onclick=async()=>{try{const id=data.id;if(!state.draftMap&&state.dirty){const geometry=clone(state.value),revision=state.revision,key=draftKey();await authoring.stageMap(id,geometry,revision);await writeEditorDraft(key,null);}await activate('project');authoring.editMapIdentity(id);}catch(e){message(e.message);}};$('events').append(b);}
  if(!data.readonly&&(state.catalog.maps.some(m=>m.id===data.id&&m.custom)||(state.draftMap&&data.template_map!==data.id))){const b=document.createElement('button');b.textContent='删除本地图';b.onclick=async()=>{try{const id=data.id;if(!state.draftMap&&state.dirty){const geometry=clone(state.value),revision=state.revision,key=draftKey();await authoring.stageMap(id,geometry,revision);await writeEditorDraft(key,null);}await activate('project');authoring.editMapDeletion(id);}catch(e){message(e.message);}};$('events').append(b);}
  if(data.authoring&&!state.draftMap){const b=document.createElement('button');b.textContent='岩层与剧情一起编辑';b.onclick=async()=>{try{const id=data.id,geometry=clone(state.value),revision=state.revision,key=draftKey();await authoring.stageMap(id,geometry,revision);await writeEditorDraft(key,null);await activate('project');await authoring.editMapEvents(id);message('岩层已加入内容草稿，可与 NPC、对话和出口一起保存。');}catch(e){message(e.message);}};$('events').append(b);}
  if(data.building_project){const b=document.createElement('button');b.textContent='编辑建筑组件像素';b.onclick=()=>{$('component-frame').src='/editor/?embedded=1&components=1&project='+encodeURIComponent(data.building_project);$('component-dialog').showModal();};$('events').append(b);}

 }
 state.loadedGeneration=generation;state.loading=null;notifyContextChanged();render();populateList();message(conflict?'源文件已变化；旧草稿保留为冲突备份，导出草稿可取回。':recovered?'已恢复未保存草稿':'内容已载入');
}
function renderMapEventList(data,creating=false){
  $('events').replaceChildren();
  const scripts=document.createElement('button');scripts.textContent='编辑地图入场脚本';scripts.onclick=()=>openMapContext('map',0);$('events').append(scripts);
  const addWarp=document.createElement('button');addWarp.textContent='新增双向出口';addWarp.onclick=()=>newWarpPair().catch(e=>message(e.message));$('events').append(addWarp);
  const addEvent=document.createElement('button');addEvent.textContent='新增告示牌 / 踩格事件 / 隐藏道具';addEvent.onclick=()=>newMapInteraction().catch(e=>message(e.message));$('events').append(addEvent);
  const encounters=document.createElement('button');encounters.textContent='配置本地图野生遭遇';encounters.onclick=()=>openContent({table:'encounters',id:data.id}).catch(e=>message(e.message));$('events').append(encounters);
  if(!data.readonly){const b=document.createElement('button');b.textContent='编辑本地图的 NPC 与出口';b.onclick=()=>openContent({table:'events',id:data.id}).catch(e=>message(e.message));$('events').append(b);}
  if(data.building_project){const b=document.createElement('button');b.textContent='编辑建筑组件像素';b.onclick=()=>{$('component-frame').src='/editor/?embedded=1&components=1&project='+encodeURIComponent(data.building_project);$('component-dialog').showModal();};$('events').append(b);}
  for(const [kind,items] of Object.entries(data.events))if(Array.isArray(items)&&['objects','warps','bg_events','coord_events'].includes(kind))for(const e of items){const b=document.createElement('button');b.textContent=`${({warps:'出口',objects:'NPC',bg_events:e.type==='hidden_item'?'隐藏道具':'背景交互',coord_events:'踩格事件'})[kind]} (${e.x}, ${e.y}) · ${e.dest_map_name||e.local_id||e.graphics_id||''}`;
  b.onclick=()=>{if(kind==='warps'&&state.entries.some(r=>r.id===e.dest_map_name))load(state.entries.find(r=>r.id===e.dest_map_name)).catch(err=>message(err.message));else openMapContext(kind,items.indexOf(e));};$('events').append(b);if(kind==='warps'){const edit=document.createElement('button');edit.textContent=`编辑出口 (${e.x}, ${e.y})`;edit.onclick=()=>openMapContext('warps',items.indexOf(e));$('events').append(edit);}}
}
async function regionApi(path,body){
 if(path==='regions'||path==='world-maps'){
   const draft=await readProjectDraft({observe:false});
   if(draft?.value?.operations?.some(o=>['maps','events','regions','world_maps','map_settings'].includes(o.table)))return api('authoring-'+path,{operations:draft.value.operations});
 }
 return api(path,body);
}
async function openDraftMap(id){
 const context=authoring.context();
 const data=await api('authoring-map',{id,operations:context.value.operations});
 await activate('maps');
 if(!state.entries.some(e=>e.id===id))state.entries.push({id,label:id+' · 内容草稿'});
 await load({id,label:id+' · 内容草稿'},data);
 message('正在编辑内容草稿；画布修改自动保留，保存会提交整组内容。');
}
async function activate(id,project=null){
 if(state.activity==='project')authoring.protectForm('切换编辑页面')();
 if(['map_movements','ui_scenes'].includes(id)){await activate('project');authoring.selectKind(id);for(const b of $('activities').children)b.classList.toggle('active',b.dataset.id===id);return;}
 authoring.stop();stopAudio(document);
 if(state.map)pixelMapTarget=state.selected;pixels?.stop();$('pixel-editor').hidden=id!=='assets';
 $('content-authoring').hidden=id!=='project';$('region-editor').hidden=id!=='regions';document.body.classList.toggle('region-mode',id==='regions');
 document.body.classList.remove('map-mode');document.body.classList.toggle('pixel-mode',id==='assets');
 ++state.generation;state.entries=[];$('records').replaceChildren();$('new-menu').disabled=true;$('new-trade').disabled=true;$('new-trainer').disabled=true;$('new-ability').disabled=true;$('new-move').disabled=true;$('new-item').disabled=true;$('new-species').disabled=true;state.activity=id;$('show-reserved-label').hidden=id!=='trainers';$('context-panel').hidden=true;state.stroke=null;state.hover=null;state.selected=null;state.draftMap=false;state.map=null;state.value=null;state.baseline=null;state.undo=[];state.redo=[];state.dirty=false;state.loading=null;inspectorFocus=null;notifyContextChanged();
 for(const b of $('activities').children)b.classList.toggle('active',b.dataset.id===id);
 $('new-pokemon').hidden=id!=='species';$('new-chat-group').hidden=id!=='easy-chat';$('new-ferry-port').hidden=id!=='ferry-ports';$('new-ferry-route').hidden=id!=='ferry-routes';$('new-heal').hidden=id!=='heal-locations';$('new-mail').hidden=id!=='trade-mail';$('new-menu').hidden=id!=='menus';$('new-trade').hidden=id!=='trades';$('new-species').hidden=id!=='species';$('new-item').hidden=id!=='items';$('new-ability').hidden=id!=='abilities';$('new-move').hidden=id!=='moves';$('new-trainer').hidden=id!=='trainers';$('new-script').hidden=!['scripts','map-scripts','trigger-scripts'].includes(id);$('new-text').hidden=id!=='texts';$('new-movement').hidden=id!=='movements';$('new-map').hidden=id!=='maps';$('browser').hidden=false;$('content').hidden=true;$('empty').hidden=false;$('save').disabled=true;$('undo').disabled=true;$('redo').disabled=true;$('dirty').textContent='';
 if(id==='project'){$('browser').hidden=true;$('empty').hidden=true;await authoring.open();return;}
 if(id==='regions'){$('browser').hidden=true;$('empty').hidden=true;$('region-editor').inert=true;const generation=state.generation;try{await authoring.open();if(generation!==state.generation)return;await regions.open();}finally{$('region-editor').inert=false;}return;}
 if(id==='assets'){$('browser').hidden=true;$('empty').hidden=true;await pixels?.open();return;}
 $('browser-title').textContent=id==='maps'?'全地图':state.catalog.tables.find(t=>t.id===id).label;$('search').value='';
 const generation=state.generation;
 const entries=id==='maps'?state.catalog.maps.map(m=>({...m,label:m.id})):await api('records?table='+id);
 if(generation!==state.generation)return;state.entries=entries;$('new-menu').disabled=false;$('new-trade').disabled=false;$('new-trainer').disabled=false;$('new-ability').disabled=false;$('new-move').disabled=false;$('new-item').disabled=false;$('new-species').disabled=false;if(['maps','field-animation','new-game','easy-chat','events','encounters','texts','scripts','map-scripts','trigger-scripts','abilities','trainers','prizes','moves','move-animations','items','species','movements','trades','menus','trade-mail','heal-locations','ferry-ports','ferry-routes'].includes(id))restoreAuthoredEntries();populateList();message(`${entries.length} 项内容`);
}
function restoreAuthoredEntries(){
 const prefix='firered.studio.draft.v1.'+state.activity+'.';
 for(const key of Object.keys(localStorage))if(key.startsWith(prefix)){
  const id=key.slice(prefix.length);if(!(['trades','menus','trade-mail','ferry-ports'].includes(state.activity)?/^(0|[1-9][0-9]{0,4})$/:state.activity==='ferry-routes'?/^(0|[1-9][0-9]{0,2}):(0|[1-9][0-9]{0,2})$/:state.activity==='movements'?/^[A-Za-z_][A-Za-z0-9_]*\/[A-Za-z_][A-Za-z0-9_]{0,127}$/:/^[A-Za-z_][A-Za-z0-9_]{0,127}$/).test(id)||state.entries.some(e=>e.id===id||e.content_id===id))continue;
  try{const d=JSON.parse(localStorage.getItem(key));if(d.revision==='new'&&d.value!==null)state.entries.unshift({id,label:id,draft:true,...(state.activity==='moves'?{search_text:d.value?.display||''}:{})});}catch{}
 }
 if(['events','encounters'].includes(state.activity))for(const key of Object.keys(localStorage))if(key.startsWith('firered.studio.draft.v1.maps.')){
  const id=key.slice('firered.studio.draft.v1.maps.'.length);if(!/^[A-Za-z_][A-Za-z0-9_]{0,127}$/.test(id)||state.entries.some(e=>e.id===id))continue;
  try{const d=JSON.parse(localStorage.getItem(key));if(d.revision==='new'&&d.value?.template_map&&!d.value._studio_delete)state.entries.unshift({id,label:id,draft:true});}catch{}
 }
}
$('new-chat-group').onclick=()=>newChatDialog(async(id,value)=>{
 const key='firered.studio.draft.v1.easy-chat.'+id;
 if(localStorage.getItem(key))throw Error('此词组已有本机草稿');
 const existing=await api('record?table=easy-chat&id='+encodeURIComponent(id));if(existing.value!==null)throw Error('词组标识已存在');
 const proposal=await api('content-preview',{plan:{operations:[{tool:'chat.group',target:id,args_json:JSON.stringify(value)}]}}),d=proposal.drafts[0];
 localStorage.setItem(key,JSON.stringify({value:d.value,revision:d.revision}));restoreAuthoredEntries();$('search').value=id;await load(state.entries.find(e=>e.id===id));
});
$('new-trade').onclick=()=>{const ids=state.entries.map(e=>Number(e.id)).filter(Number.isInteger);$('new-trade-id').value=Math.max(8,...ids)+1;$('new-trade-name').value='INGAME_TRADE_CUSTOM';$('new-trade-error').textContent='';$('new-trade-template').replaceChildren(...state.entries.filter(e=>!e.draft).map(e=>new Option(e.label,e.id)));$('new-trade-template').value=state.selected||'0';$('new-trade-dialog').showModal();};
$('cancel-new-trade').onclick=()=>$('new-trade-dialog').close();
$('new-trade-form').onsubmit=async e=>{e.preventDefault();try{const id=$('new-trade-id').value,key='firered.studio.draft.v1.trades.'+id;if(localStorage.getItem(key))throw Error('此编号已有本机草稿');const proposal=await api('content-preview',{plan:{operations:[{tool:'trade.create',target:id,args_json:JSON.stringify({template:$('new-trade-template').value,name:$('new-trade-name').value.trim()})}]}});const d=proposal.drafts[0];localStorage.setItem(key,JSON.stringify({value:d.value,revision:d.revision}));restoreAuthoredEntries();$('search').value='';await load(state.entries.find(e=>e.id===id));$('new-trade-dialog').close();}catch(error){$('new-trade-error').textContent=error.message;}};
$('new-species').onclick=()=>{
 $('new-species-id').value='';$('new-species-error').textContent='';
 $('new-species-template').replaceChildren(...state.entries.filter(e=>/^\d+$/.test(e.id)).map(e=>new Option(e.label,e.id)));
 $('new-species-template').value=state.selected&&/^\d+$/.test(state.selected)?state.selected:state.entries.find(e=>e.label==='PIKACHU')?.id||'1';
 $('new-species-dialog').showModal();$('new-species-id').focus();
};
$('cancel-new-species').onclick=()=>$('new-species-dialog').close();
$('new-species-form').onsubmit=async e=>{e.preventDefault();try{
 const id=$('new-species-id').value.trim(),key='firered.studio.draft.v1.species.'+id;
 if(localStorage.getItem(key))throw Error('此标识已有本机草稿，请从列表打开');
 const proposal=await api('content-preview',{plan:{operations:[{tool:'species.create',target:id,args_json:JSON.stringify({template:$('new-species-template').value})}]}});
 const draft=proposal.drafts[0];localStorage.setItem(key,JSON.stringify({value:draft.value,revision:draft.revision}));
 restoreAuthoredEntries();$('search').value=id;await load(state.entries.find(e=>e.id===id));$('new-species-dialog').close();
}catch(error){$('new-species-error').textContent=error.message;}};
$('new-item').onclick=()=>{
 $('new-item-id').value='';$('new-item-error').textContent='';
 $('new-item-template').replaceChildren(...state.entries.filter(e=>/^\d+$/.test(e.id)).map(e=>new Option(e.label,e.id)));
 $('new-item-template').value=state.selected&&/^\d+$/.test(state.selected)?state.selected:state.entries.find(e=>e.label==='POTION')?.id||'1';
 $('new-item-dialog').showModal();$('new-item-id').focus();
};
$('cancel-new-item').onclick=()=>$('new-item-dialog').close();
$('new-item-form').onsubmit=async e=>{e.preventDefault();try{
 const id=$('new-item-id').value.trim(),key='firered.studio.draft.v1.items.'+id;
 if(localStorage.getItem(key))throw Error('此标识已有本机草稿，请从列表打开');
 const proposal=await api('content-preview',{plan:{operations:[{tool:'item.create',target:id,args_json:JSON.stringify({template:$('new-item-template').value})}]}});
 const draft=proposal.drafts[0];localStorage.setItem(key,JSON.stringify({value:draft.value,revision:draft.revision}));
 restoreAuthoredEntries();$('search').value=id;await load(state.entries.find(e=>e.id===id));$('new-item-dialog').close();
}catch(error){$('new-item-error').textContent=error.message;}};
async function newHealDialog(center=null){
 const template=await api('record?table=heal-locations&id=VIRIDIAN_CITY');let value=clone(template.value);if(center)value.center=center;
 const dialog=document.createElement('dialog');dialog.className='heal-dialog';dialog.setAttribute('aria-label','新建治疗点');const title=document.createElement('h2');title.textContent='新建治疗点';const label=document.createElement('label'),id=document.createElement('input');label.textContent='治疗点标识';id.setAttribute('aria-label','治疗点标识');id.value='STUDIO_';label.append(id);const status=document.createElement('p');status.setAttribute('role','status');
 const editor=healLocationEditor(value,template.choices,{api,change:next=>value=next});const create=document.createElement('button');create.textContent='创建治疗点草稿';create.onclick=async()=>{create.disabled=true;try{const key='firered.studio.draft.v1.heal-locations.'+id.value.trim();if(localStorage.getItem(key))throw Error('此标识已有本机草稿');const proposal=await api('content-preview',{plan:{operations:[{tool:'heal.location',target:id.value.trim(),args_json:JSON.stringify({value})}]}});const d=proposal.drafts[0];if(d.before!==null)throw Error('此治疗点标识已存在，请从列表编辑');localStorage.setItem(key,JSON.stringify({value:d.value,revision:d.revision}));dialog.close();await openContent({table:'heal-locations',id:d.id});}catch(e){status.textContent=e.message;}finally{create.disabled=false;}};
 const close=document.createElement('button');close.textContent='取消';close.onclick=()=>dialog.close();dialog.onclose=()=>dialog.remove();dialog.append(title,label,editor,status,create,close);document.body.append(dialog);dialog.showModal();id.focus();
}
$('new-heal').onclick=()=>newHealDialog().catch(e=>message(e.message));
$('new-ferry-port').onclick=()=>newFerryDialog({route:false,api,context:contentContext,review:p=>assistant.review(p),open:openContent}).catch(e=>message(e.message));
$('new-ferry-route').onclick=()=>newFerryDialog({route:true,api,context:contentContext,review:p=>assistant.review(p),open:openContent}).catch(e=>message(e.message));
$('map-ferry-ports').onclick=async()=>{
 const map=state.selected,dialog=document.createElement('dialog');dialog.setAttribute('aria-label','地图渡轮港口');const title=document.createElement('h2');title.textContent=map+' · 渡轮港口';dialog.append(title);
 try{const rows=await api('records?table=ferry-ports'),context=await contentContext();for(const d of context.drafts||[])if(d.table==='ferry-ports'){const row=rows.find(r=>r.id===d.id);if(row)row.map=d.value.map;else rows.push({id:d.id,label:d.value.name||d.id,map:d.value.map});}const matches=rows.filter(r=>r.map===map);for(const row of matches){const button=document.createElement('button');button.textContent='打开港口 '+row.id+' · '+row.label;button.onclick=()=>{dialog.close();openContent({table:'ferry-ports',id:row.id}).catch(e=>message(e.message));};dialog.append(button);}if(!matches.length)dialog.append(Object.assign(document.createElement('p'),{textContent:'没有渡轮目的地靠岸此地图。可从「渡轮港口」配置既有目的地。'}));}catch(e){message(e.message);}
 const close=document.createElement('button');close.textContent='关闭';close.onclick=()=>dialog.close();dialog.append(close);dialog.onclose=()=>dialog.remove();document.body.append(dialog);dialog.showModal();
};
$('map-heal-points').onclick=async()=>{const map=state.selected,dialog=document.createElement('dialog');dialog.setAttribute('aria-label','地图治疗点');const title=document.createElement('h2');title.textContent=map+' · 治疗与重生点';dialog.append(title);try{const entries=await api('records?table=heal-locations'),matches=entries.filter(r=>r.map===map||r.center===map);for(const row of matches){const b=document.createElement('button');b.textContent='打开治疗点 '+row.id;b.onclick=()=>{dialog.close();openContent({table:'heal-locations',id:row.id}).catch(e=>message(e.message));};dialog.append(b);}if(!matches.length){const note=document.createElement('p');note.textContent='此地图尚未被治疗点引用。';dialog.append(note);}const add=document.createElement('button');add.textContent='以此地图作为重生中心新建';add.onclick=()=>{dialog.close();newHealDialog(map).catch(e=>message(e.message));};dialog.append(add);}catch(e){message(e.message);}const close=document.createElement('button');close.textContent='关闭';close.onclick=()=>dialog.close();dialog.append(close);dialog.onclose=()=>dialog.remove();document.body.append(dialog);dialog.showModal();};
$('new-ability').onclick=()=>{$('new-ability-id').value='';$('new-ability-error').textContent='';$('new-ability-dialog').showModal();$('new-ability-id').focus();};
$('cancel-new-ability').onclick=()=>$('new-ability-dialog').close();
$('new-ability-form').onsubmit=async e=>{e.preventDefault();try{
 const id=$('new-ability-id').value.trim(),key='firered.studio.draft.v1.abilities.'+id;
 if(localStorage.getItem(key))throw Error('此标识已有本机草稿');
 const value={display:$('new-ability-display').value,description:$('new-ability-description').value,on_entry:[{stat:'sp_def',stages:1}],on_turn_end:[],turn_end_heal_percent:0};
 const proposal=await api('content-preview',{plan:{operations:[{tool:'ability.create',target:id,args_json:JSON.stringify({value})}]}});
 const draft=proposal.drafts[0];localStorage.setItem(key,JSON.stringify({value:draft.value,revision:draft.revision}));
 restoreAuthoredEntries();$('search').value=id;await load(state.entries.find(e=>e.id===id));$('new-ability-dialog').close();
}catch(error){$('new-ability-error').textContent=error.message;}};
$('new-move').onclick=()=>{
 $('new-move-id').value='';$('new-move-error').textContent='';
 $('new-move-template').replaceChildren(...state.entries.filter(e=>/^\d+$/.test(e.id)).map(e=>new Option(e.label,e.id)));
 $('new-move-template').value=state.selected&&/^\d+$/.test(state.selected)?state.selected:state.entries.find(e=>e.label==='TACKLE')?.id||'1';
 $('new-move-dialog').showModal();$('new-move-id').focus();
};
$('cancel-new-move').onclick=()=>$('new-move-dialog').close();
$('new-move-form').onsubmit=async e=>{e.preventDefault();try{
 const id=$('new-move-id').value.trim(),key='firered.studio.draft.v1.moves.'+id;
 if(localStorage.getItem(key))throw Error('此标识已有本机草稿，请从列表打开');
 const proposal=await api('content-preview',{plan:{operations:[{tool:'move.create',target:id,args_json:JSON.stringify({template:$('new-move-template').value})}]}});
 const draft=proposal.drafts[0];localStorage.setItem(key,JSON.stringify({value:draft.value,revision:draft.revision}));
 restoreAuthoredEntries();$('search').value=id;await load(state.entries.find(e=>e.id===id));$('new-move-dialog').close();
}catch(error){$('new-move-error').textContent=error.message;}};
$('new-trainer').onclick=()=>{
 $('new-trainer-id').value='';$('new-trainer-name').value='';$('new-trainer-error').textContent='';
 $('new-trainer-template').replaceChildren(...state.entries.filter(e=>/^\d+$/.test(e.id)).map(e=>{const o=document.createElement('option');o.value=e.id;o.textContent=e.label;return o;}));
 if(state.selected&&/^\d+$/.test(state.selected))$('new-trainer-template').value=state.selected;
 $('new-trainer-dialog').showModal();$('new-trainer-id').focus();
};
$('cancel-new-trainer').onclick=()=>$('new-trainer-dialog').close();
$('new-trainer-form').onsubmit=async e=>{e.preventDefault();try{
 const id=$('new-trainer-id').value.trim(),key='firered.studio.draft.v1.trainers.'+id;
 if(localStorage.getItem(key))throw Error('此标识已有本机草稿，请从列表打开');
 const proposal=await api('content-preview',{plan:{operations:[{tool:'trainer.create',target:id,args_json:JSON.stringify({template:$('new-trainer-template').value,name:$('new-trainer-name').value.trim()})}]}});
 const draft=proposal.drafts[0];localStorage.setItem(key,JSON.stringify({value:draft.value,revision:draft.revision}));
 restoreAuthoredEntries();$('search').value=id;await load(state.entries.find(e=>e.id===id));$('new-trainer-dialog').close();
}catch(error){$('new-trainer-error').textContent=error.message;}};
$('new-text').onclick=()=>{$('new-text-id').value='';$('new-text-error').textContent='';$('new-text-dialog').showModal();$('new-text-id').focus();};
$('cancel-new-text').onclick=()=>$('new-text-dialog').close();
$('new-text-form').onsubmit=async e=>{e.preventDefault();try{
 const id=$('new-text-id').value.trim();
 if(state.entries.some(e=>e.id===id))throw Error('对话标签已存在，请使用新标签');
 const d=await api('record?table=texts&id='+encodeURIComponent(id));if(d.revision!=='new')throw Error('对话标签已存在');
 if(localStorage.getItem('firered.studio.draft.v1.texts.'+id))throw Error('此标签已有本机草稿，请重新打开对话列表');
 localStorage.setItem('firered.studio.draft.v1.texts.'+id,JSON.stringify({value:'Hello!$',revision:'new'}));
 restoreAuthoredEntries();$('search').value=id;await load(state.entries.find(e=>e.id===id));$('new-text-dialog').close();
}catch(error){$('new-text-error').textContent=error.message;}};
$('search').oninput=populateList;
$('show-reserved').onchange=populateList;
$('close-components').onclick=()=>$('component-dialog').close();
let dialogueTarget=null,npcOptions=[];
const choiceActions={yes:[],no:[]};
function renderChoiceActions(branch){
 const host=$('npc-choice-'+branch+'-actions');host.replaceChildren();
 choiceActions[branch].forEach((action,index)=>{
  const row=document.createElement('div');row.className='fields';
  const kind=document.createElement('select');for(const [value,label] of [['setvar','设置变量'],['setflag','开启标记'],['clearflag','清除标记']])kind.add(new Option(label,value));kind.value=action.kind;kind.setAttribute('aria-label',branch+' 动作 '+(index+1));
  const name=document.createElement('input');name.value=action.name;name.placeholder=action.kind==='setvar'?'VAR_CUSTOM_QUEST':'FLAG_CUSTOM_QUEST';name.setAttribute('aria-label',branch+' 状态名 '+(index+1));name.oninput=()=>action.name=name.value.trim();
  const number=document.createElement('input');number.type='number';number.min=0;number.max=65535;number.value=action.value??0;number.hidden=action.kind!=='setvar';number.setAttribute('aria-label',branch+' 变量值 '+(index+1));number.oninput=()=>action.value=Number(number.value);
  kind.onchange=()=>{action.kind=kind.value;action.name='';if(kind.value==='setvar')action.value=0;else delete action.value;renderChoiceActions(branch);};
  const remove=document.createElement('button');remove.type='button';remove.textContent='移除动作';remove.onclick=()=>{choiceActions[branch].splice(index,1);renderChoiceActions(branch);};row.append(kind,name,number,remove);host.append(row);
 });
}
for(const branch of ['yes','no']){
 const host=document.createElement('div');host.id='npc-choice-'+branch+'-actions';
 const add=document.createElement('button');add.type='button';add.textContent='为“'+(branch==='yes'?'是':'否')+'”添加状态动作';add.onclick=()=>{if(choiceActions[branch].length>=32)return;choiceActions[branch].push({kind:'setvar',name:'',value:0});renderChoiceActions(branch);};
 $('npc-choice-'+branch).parentElement.after(host,add);
}
$('npc-condition-kind').onchange=()=>{$('npc-condition-value-field').hidden=$('npc-condition-kind').value==='flag';$('npc-condition-name').placeholder=$('npc-condition-kind').value==='flag'?'FLAG_CUSTOM_QUEST':'VAR_CUSTOM_QUEST';};
function resetNpcTemplate(){$('npc-condition-fields').hidden=true;for(const branch of ['yes','no']){choiceActions[branch]=[];renderChoiceActions(branch);}$('npc-dialogue-kind').value='dialogue';$('npc-gift-fields').hidden=true;$('npc-choice-fields').hidden=true;}
$('npc-dialogue-kind').onchange=async()=>{const gift=$('npc-dialogue-kind').value==='gift';$('npc-condition-fields').hidden=$('npc-dialogue-kind').value!=='condition';$('npc-gift-fields').hidden=!gift;$('npc-choice-fields').hidden=$('npc-dialogue-kind').value!=='choice';if(gift){try{const rows=await api('records?table=items');$('npc-gift-item').replaceChildren(...rows.map(r=>new Option(r.label,r.label)));$('npc-gift-item').value='POTION';}catch(e){$('npc-dialogue-error').textContent=e.message;}}};
function openNpcDialogue(map,event,index){
 resetNpcTemplate();
 $('npc-create-fields').hidden=true;dialogueTarget={map,local_id:event.local_id,index};$('npc-dialogue-target').textContent=map+' · '+(event.local_id||'对象 #'+index)+' · 当前脚本：'+event.script;
 $('npc-dialogue-id').value='';$('npc-dialogue-error').textContent='';$('npc-dialogue-dialog').showModal();$('npc-dialogue-id').focus();
}
function needsNpcIdentity(events){return (events?.objects||[]).some(n=>!n.local_id);}
async function identifyCurrentNpcs(){try{assistant.review(await api('content-preview',{plan:{summary:'补齐现有 NPC 的稳定标识',operations:[{tool:'npc.identify',target:state.selected,args_json:'{}'}]},context:await contentContext()}));}catch(e){message(e.message);}}
$('identify-npcs').onclick=identifyCurrentNpcs;
$('add-npc').onclick=async()=>{try{
 if(!state.map||state.map.readonly)return;const map=state.selected,generation=state.generation;resetNpcTemplate();
 const bundles=recordResourceContext().drafts.filter(d=>d.table==='assets'&&!d.value?._studio_delete).map(d=>d.value),data=await api('npc-options',{bundles});if(generation!==state.generation||map!==state.selected)return;npcOptions=data.graphics;
 $('npc-create-movement').replaceChildren(...data.movements.map(m=>new Option(data.movement_labels?.[m]||m,m)));$('npc-create-range-x').value=0;$('npc-create-range-y').value=0;$('npc-create-flag').value='0';
 $('npc-create-graphics').replaceChildren(...npcOptions.map(g=>new Option(g.label||g.id,g.id)));
 $('npc-create-graphics').value=npcOptions.some(g=>g.id==='OBJ_EVENT_GFX_WOMAN_1')?'OBJ_EVENT_GFX_WOMAN_1':npcOptions[0]?.id;
 $('npc-create-graphics').onchange();
 dialogueTarget={map,create:true};$('npc-create-fields').hidden=false;
 $('npc-create-x').value=state.hover?.[0]??1;$('npc-create-y').value=state.hover?.[1]??1;
 $('npc-dialogue-target').textContent=state.selected+' · 新增 NPC（保留已有角色）';
 $('npc-dialogue-id').value='';$('npc-dialogue-error').textContent='';$('npc-dialogue-dialog').showModal();
}catch(error){message(error.message);}};
let npcPreviewGeneration=0;
async function previewNewNpc(){
 const generation=++npcPreviewGeneration,graphics_id=$('npc-create-graphics').value,movement_type=$('npc-create-movement').value;
 const option=npcOptions.find(g=>g.id===graphics_id);if(option?.image)$('npc-create-preview').src=option.image;
 try{const bundles=recordResourceContext().drafts.filter(d=>d.table==='assets'&&!d.value?._studio_delete).map(d=>d.value),result=await api('events-preview',{value:{objects:[{graphics_id,movement_type,x:0,y:0,flag:'0'}]},bundles});if(generation===npcPreviewGeneration&&result.npcs[0]?.image)$('npc-create-preview').src=result.npcs[0].image;}catch(error){if(generation===npcPreviewGeneration)$('npc-dialogue-error').textContent=error.message;}
}
$('npc-create-graphics').onchange=previewNewNpc;$('npc-create-movement').onchange=previewNewNpc;
$('cancel-npc-dialogue').onclick=()=>$('npc-dialogue-dialog').close();
$('npc-dialogue-form').onsubmit=async e=>{e.preventDefault();const submit=e.submitter;submit.disabled=true;try{
 const id=$('npc-dialogue-id').value.trim(),text=id+'_Text',script=id+'_Script';
 const op=(tool,target,args)=>({tool,target,args_json:JSON.stringify(args)});
 const npc=dialogueTarget.create?op('npc.create',dialogueTarget.map,{local_id:'LOCALID_'+id,script,graphics_id:$('npc-create-graphics').value,x:Number($('npc-create-x').value),y:Number($('npc-create-y').value),movement_type:$('npc-create-movement').value,movement_range_x:Number($('npc-create-range-x').value),movement_range_y:Number($('npc-create-range-y').value),flag:$('npc-create-flag').value.trim()||'0'}):op('npc.bind-script',dialogueTarget.map,{local_id:dialogueTarget.local_id,index:dialogueTarget.index,script});
 const plan={summary:dialogueTarget.create?'新增 NPC 与对话：'+id:'为 '+(dialogueTarget.local_id||'对象 #'+dialogueTarget.index)+' 新建并绑定对话',operations:[op('text.create',text,{value:$('npc-dialogue-text').value}),op('script.dialogue',script,{text}),npc],notes:[]};
 if($('npc-dialogue-kind').value==='gift'){plan.summary='一次性赠送道具：'+id;plan.operations=[op('text.create',text,{value:$('npc-dialogue-text').value}),op('text.create',id+'_After',{value:$('npc-gift-after').value}),op('text.create',id+'_Full',{value:$('npc-gift-full').value}),op('script.gift',script,{item:$('npc-gift-item').value,quantity:Number($('npc-gift-quantity').value),received:text,after:id+'_After',full:id+'_Full'}),npc];}
 if($('npc-dialogue-kind').value==='choice'){plan.summary='是／否分支对话：'+id;plan.operations=[op('text.create',text,{value:$('npc-dialogue-text').value}),op('text.create',id+'_Yes',{value:$('npc-choice-yes').value}),op('text.create',id+'_No',{value:$('npc-choice-no').value}),op('script.choice',script,{question:text,yes:id+'_Yes',no:id+'_No',yes_actions:choiceActions.yes,no_actions:choiceActions.no}),npc];}
 if($('npc-dialogue-kind').value==='condition'){const condition={kind:$('npc-condition-kind').value,name:$('npc-condition-name').value.trim()};if(condition.kind==='variable')condition.value=Number($('npc-condition-value').value);plan.summary='剧情条件对话：'+id;plan.operations=[op('text.create',text,{value:$('npc-dialogue-text').value}),op('text.create',id+'_Else',{value:$('npc-condition-else').value}),op('script.condition',script,{condition,matched:text,otherwise:id+'_Else'}),npc];}
 const proposal=await api('content-preview',{plan,context:await contentContext()});assistant.review(proposal);$('npc-dialogue-dialog').close();
}catch(error){$('npc-dialogue-error').textContent=error.message;}finally{submit.disabled=false;}};
let battleTarget=null;
async function openNpcBattle(map,event,index){
 try{
  const rows=await api('records?table=trainers');
  $('npc-battle-trainer').replaceChildren(...rows.map(r=>new Option(r.label+(r.double_battle?' · 双打':' · 单打'),r.id)));
  $('npc-battle-trainer').onchange=()=>{const double=rows.find(r=>r.id===$('npc-battle-trainer').value)?.double_battle;$('npc-battle-not-enough').parentElement.hidden=!double;$('npc-battle-not-enough').disabled=!double;};
  $('npc-battle-trainer').onchange();
  battleTarget={map,local_id:event.local_id,index};$('npc-battle-target').textContent=map+' · '+(event.local_id||'对象 #'+index);
  $('npc-battle-id').value='';$('npc-battle-sight').value=event.trainer_type==='TRAINER_TYPE_NORMAL'?Number(event.trainer_sight_or_berry_tree_id)||0:0;$('npc-battle-error').textContent='';$('npc-battle-dialog').showModal();
 }catch(e){message(e.message);}
}
$('cancel-npc-battle').onclick=()=>$('npc-battle-dialog').close();
$('npc-battle-form').onsubmit=async e=>{e.preventDefault();e.submitter.disabled=true;try{
 const id=$('npc-battle-id').value.trim(),trainer=await api('record?table=trainers&id='+encodeURIComponent($('npc-battle-trainer').value));
 const op=(tool,target,args)=>({tool,target,args_json:JSON.stringify(args)}),operations=[];
 for(const key of ['intro','defeat','after'])operations.push(op('text.create',id+'_'+key,{value:$('npc-battle-'+key).value}));
 if(trainer.value.double_battle)operations.push(op('text.create',id+'_not_enough',{value:$('npc-battle-not-enough').value}));
 operations.push(op('script.trainer',id,{...(trainer.value.double_battle?{not_enough:id+'_not_enough'}:{}),trainer:trainer.value.id,intro:id+'_intro',defeat:id+'_defeat',after:id+'_after'}),op('npc.bind-script',battleTarget.map,{local_id:battleTarget.local_id,index:battleTarget.index,script:id,sight:Number($('npc-battle-sight').value)}));
 const proposal=await api('content-preview',{plan:{summary:'绑定训练师战斗：'+trainer.value.name,operations,notes:[]},context:await contentContext()});assistant.review(proposal);$('npc-battle-dialog').close();
}catch(error){$('npc-battle-error').textContent=error.message;}finally{e.submitter.disabled=false;}};
$('close-context').onclick=()=>{stopAudio($('context-panel'));$('context-panel').hidden=true;notifyContextChanged();};
async function newWarpPair(){
 const map=state.selected,context=await contentContext(),dialog=document.createElement('dialog'),form=document.createElement('form');dialog.id='new-warp-pair';form.className='fields';
 const title=document.createElement('h2');title.textContent='新增双向出口';form.append(title);
 const field=(label,input)=>{const wrapper=document.createElement('label');input.setAttribute('aria-label',label);wrapper.append(document.createTextNode(label),input);form.append(wrapper);return input;};
 const destination=field('目标地图',document.createElement('select'));
 const maps=[...new Set([...state.catalog.maps.map(m=>m.id),...context.drafts.filter(d=>d.table==='maps').map(d=>d.id)])].filter(id=>id!==map);
 for(const id of maps)destination.add(new Option(id,id));
 const number=(label,value)=>{const i=document.createElement('input');i.type='number';i.min=0;i.value=value;return field(label,i);};
 const x=number('本地图出口 X',state.hover?.[0]||0),y=number('本地图出口 Y',state.hover?.[1]||0),dx=number('目标出口 X',0),dy=number('目标出口 Y',0);
 const elevation=number('本地图出口高度',0),destElevation=number('目标出口高度',0);elevation.max=destElevation.max=15;
 const note=document.createElement('p');note.textContent='自动新增两端出口并互相绑定。请先在两端画好门、梯子或传送地形；普通草地只有出口事件不会触发传送。';form.append(note);
 const cancel=document.createElement('button');cancel.type='button';cancel.textContent='取消';cancel.onclick=()=>dialog.close();const submit=document.createElement('button');submit.textContent='预览双向出口';submit.type='submit';submit.disabled=!maps.length;form.append(cancel,submit);
 form.onsubmit=async e=>{e.preventDefault();submit.disabled=true;try{
  const args={destination:destination.value,x:Number(x.value),y:Number(y.value),dest_x:Number(dx.value),dest_y:Number(dy.value),elevation:Number(elevation.value),dest_elevation:Number(destElevation.value)};
  const proposal=await api('content-preview',{plan:{summary:'连接双向出口：'+map+' → '+destination.value,operations:[{tool:'warp.connect',target:map,args_json:JSON.stringify(args)}],notes:[]},context});assistant.review(proposal);dialog.close();
 }catch(error){note.textContent=error.message;}finally{submit.disabled=false;}};
 dialog.append(form);document.body.append(dialog);dialog.onclose=()=>dialog.remove();dialog.showModal();
}

async function openMapShift(){
 const map=state.selected;if(!state.map)return;
 const dialog=document.createElement('dialog'),form=document.createElement('form');dialog.id='shift-map-dialog';form.className='fields';
 const title=document.createElement('h2');title.textContent='整图循环位移';form.append(title);
 const field=(label)=>{const box=document.createElement('label');box.textContent=label;const input=document.createElement('input');input.type='number';input.min=-10000;input.max=10000;input.value=0;input.setAttribute('aria-label',label);box.append(input);form.append(box);return input;};
 const dx=field('横向位移（格）'),dy=field('纵向位移（格）');
 const note=document.createElement('p');note.textContent='正数向右 / 向下，越过边界的内容会回到另一侧。地形和地图事件一起移动；脚本固定坐标、相邻地图连接及游戏存档位置需另行检查。';form.append(note);
 const cancel=document.createElement('button');cancel.type='button';cancel.textContent='取消';cancel.onclick=()=>dialog.close();const submit=document.createElement('button');submit.type='submit';submit.textContent='预览整图位移';form.append(cancel,submit);
 form.onsubmit=async e=>{e.preventDefault();submit.disabled=true;try{const args={dx:Number(dx.value),dy:Number(dy.value)};const proposal=await api('content-preview',{plan:{summary:'整图循环位移：'+map,operations:[{tool:'map.shift',target:map,args_json:JSON.stringify(args)}]},context:await contentContext()});assistant.review(proposal);dialog.close();}catch(error){note.textContent=error.message;}finally{submit.disabled=false;}};
 dialog.append(form);document.body.append(dialog);dialog.onclose=()=>dialog.remove();dialog.showModal();
}
$('shift-map').onclick=()=>openMapShift().catch(e=>message(e.message));

async function openWarpRemoval(map,index){
 const data=await api('record?table=events&id='+encodeURIComponent(map));
 const dialog=document.createElement('dialog'),form=document.createElement('form');dialog.id='remove-warp-dialog';form.className='fields';
 const title=document.createElement('h2');title.textContent='删除出口 '+index;form.append(title);
 const label=document.createElement('label');label.textContent='替代出口';const replacement=document.createElement('select');replacement.setAttribute('aria-label','替代出口');replacement.append(new Option('不替代（存在指向此处的入口时阻止删除）',''));
 for(const [i,w] of data.value.warps.entries())if(i!==index)replacement.append(new Option(`出口 ${i} · (${w.x}, ${w.y})`,String(i)));
 label.append(replacement);form.append(label);
 const note=document.createElement('p');note.className='hint';note.textContent='预览会列出所有关联地图。删除及入口编号调整需要整组保存；地图上的门或楼梯图块可另行修改。';form.append(note);
 const cancel=document.createElement('button');cancel.type='button';cancel.textContent='取消';cancel.onclick=()=>dialog.close();const submit=document.createElement('button');submit.type='submit';submit.textContent='预览出口删除';form.append(cancel,submit);
 form.onsubmit=async e=>{e.preventDefault();submit.disabled=true;try{
  const args={index};if(replacement.value!=='')args.replacement=Number(replacement.value);
  const proposal=await api('content-preview',{plan:{summary:'删除出口并更新关联入口：'+map,operations:[{tool:'warp.remove',target:map,args_json:JSON.stringify(args)}]},context:await contentContext()});assistant.review(proposal);dialog.close();
 }catch(error){note.textContent=error.message;}finally{submit.disabled=false;}};
 dialog.append(form);document.body.append(dialog);dialog.onclose=()=>dialog.remove();dialog.showModal();
}

async function newMapInteraction(){
 const map=state.selected,context=await contentContext();
 const [scripts,hiddenOptions]=await Promise.all([api('event-script-options'),api('hidden-item-options')]);
 for(const draft of context.drafts||[])if(['scripts','map-scripts','trigger-scripts'].includes(draft.table)&&draft.value?.runnable&&!Object.values(draft.value.stmts||{}).some(rows=>rows.some(([op])=>op==='map_script_2'))&&!scripts.some(r=>r.id===draft.id))scripts.push({id:draft.id,label:draft.id+' · 草稿'});
 const dialog=document.createElement('dialog'),form=document.createElement('form');
 dialog.id='new-map-interaction';form.className='fields';
 const title=document.createElement('h2');title.textContent='新增地图交互';form.append(title);
 const add=(name,label,value,type='text')=>{const wrapper=document.createElement('label'),caption=document.createElement('span');caption.textContent=label;const input=document.createElement(type==='select'?'select':'input');input.name=name;input.setAttribute('aria-label',label);if(type!=='select')input.type=type;input.value=value;wrapper.append(caption,input);form.append(wrapper);return input;};
 const kind=add('kind','事件类型','','select');kind.add(new Option('告示牌 / 背景交互','sign'));kind.add(new Option('踩格触发器','trigger'));kind.add(new Option('隐藏道具','hidden_item'));
 const x=add('x','事件 X',state.hover?.[0]||0,'number'),y=add('y','事件 Y',state.hover?.[1]||0,'number');x.min=y.min=0;x.max=state.map.width-1;y.max=state.map.height-1;
 const script=add('script','执行脚本','','select');for(const r of scripts)script.add(new Option(r.label,r.id));
 const variable=add('var','触发变量（留空为始终启用）',''),value=add('var_value','触发变量值','0','number');value.min=0;value.max=65535;
 const identity=add('id','拾取标识','HiddenItem'),item=add('item','隐藏道具','','select');for(const r of hiddenOptions.items)item.add(new Option(r.label+' · '+r.id,r.id));
 const quantity=add('quantity','道具数量',1,'number');quantity.min=1;quantity.max=99;const underfoot=add('underfoot','必须站在该格拾取','','checkbox');
 const itemPreview=document.createElement('img');itemPreview.alt='隐藏道具预览';itemPreview.width=itemPreview.height=48;itemPreview.style.imageRendering='pixelated';form.append(itemPreview);
 const refreshItem=()=>{const art=hiddenOptions.items.find(r=>r.id===item.value)?.image;if(art)itemPreview.src=art;else itemPreview.removeAttribute('src');};item.onchange=refreshItem;refreshItem();
 const refresh=()=>{const hidden=kind.value==='hidden_item';variable.parentElement.hidden=value.parentElement.hidden=kind.value!=='trigger';script.parentElement.hidden=hidden;for(const input of [identity,item,quantity,underfoot])input.parentElement.hidden=!hidden;itemPreview.hidden=!hidden;};kind.onchange=refresh;refresh();
 const hint=document.createElement('p');hint.textContent='告示牌在面向该格按交互键时运行；踩格事件在变量条件满足时运行。选择已有脚本，新增文本和脚本也可交给 AI 同批创建。';form.append(hint);
 const cancel=document.createElement('button');cancel.type='button';cancel.textContent='取消';cancel.onclick=()=>dialog.close();
 const submit=document.createElement('button');submit.type='submit';submit.textContent='预览新增事件';form.append(cancel,submit);
 form.onsubmit=async e=>{e.preventDefault();submit.disabled=true;try{
  const args=kind.value==='hidden_item'?{id:identity.value.trim(),item:item.value,quantity:Number(quantity.value),underfoot:underfoot.checked,x:Number(x.value),y:Number(y.value)}:{kind:kind.value,x:Number(x.value),y:Number(y.value),script:script.value};if(kind.value==='trigger')Object.assign(args,{var:variable.value.trim(),var_value:value.value});
  const proposal=await api('content-preview',{plan:{summary:'新增地图交互：'+map,operations:[{tool:kind.value==='hidden_item'?'hidden-item.create':'event.create',target:map,args_json:JSON.stringify(args)}],notes:[]},context});
  assistant.review(proposal);dialog.close();
 }catch(error){hint.textContent=error.message;}finally{submit.disabled=false;}};
 dialog.append(form);document.body.append(dialog);dialog.onclose=()=>dialog.remove();dialog.showModal();
}

async function openPrizeBinding(map,event){
 const dialog=document.createElement('dialog'),form=document.createElement('form'),title=document.createElement('h2');title.textContent='NPC 奖品柜台 · '+event.local_id;form.append(title);
 const label=document.createElement('label'),select=document.createElement('select');label.textContent='柜台类型';select.setAttribute('aria-label','柜台类型');for(const [id,text] of [['','恢复原脚本交互'],['mons','宝可梦'],['tms','技能机'],['items','道具']])select.add(new Option(text,id));select.value=event.prize_counter||'';label.append(select);form.append(label);
 const note=document.createElement('p');note.textContent='绑定后此 NPC 使用同地图奖品配置，保留原脚本；需要代币盒。首次绑定会创建空奖品草稿，可在助手中打开并添加奖品。';const submit=document.createElement('button');submit.type='submit';submit.textContent='预览柜台绑定';const cancel=document.createElement('button');cancel.type='button';cancel.textContent='取消';cancel.onclick=()=>dialog.close();form.append(note,submit,cancel);
 form.onsubmit=async e=>{e.preventDefault();submit.disabled=true;try{const context=await contentContext(),operations=[];if(select.value){const pending=context.drafts.find(d=>d.table==='prizes'&&d.id===map),saved=pending||await api('content?table=prizes&id='+encodeURIComponent(map));if(!saved.value)operations.push({tool:'prizes.replace',target:map,args_json:JSON.stringify({mons:{},tms:{},items:{},order:{mons:[],tms:[],items:[]}})});}operations.push({tool:'npc.bind-prize',target:map,args_json:JSON.stringify({local_id:event.local_id,kind:select.value||null})});assistant.review(await api('content-preview',{plan:{summary:'绑定 NPC 奖品柜台',operations},context}));dialog.close();}catch(err){note.textContent=err.message;}finally{submit.disabled=false;}};
 dialog.append(form);dialog.onclose=()=>dialog.remove();document.body.append(dialog);dialog.showModal();
}

async function openNpcScriptBinding(map,event,index,choices){
 const dialog=document.createElement('dialog'),form=document.createElement('form'),title=document.createElement('h2'),label=document.createElement('label'),select=document.createElement('select'),sightLabel=document.createElement('label'),sight=document.createElement('input'),note=document.createElement('p');dialog.id='npc-script-binding-dialog';title.textContent='绑定已有脚本';label.textContent='执行脚本';select.setAttribute('aria-label','执行脚本');select.append(new Option('请选择可执行脚本',''));for(const id of choices)select.append(new Option(id+(localStorage.getItem('firered.studio.draft.v1.scripts.'+id)?' · 草稿':''),id));select.value=choices.includes(event.script)?event.script:'';select.required=true;label.append(select);sightLabel.textContent='主动挑战距离（仅训练师模板，0为按键交互）';sight.type='number';sight.min=0;sight.max=15;sight.step=1;sight.value=0;sight.setAttribute('aria-label','主动挑战距离');sightLabel.append(sight);note.textContent='未保存的新脚本也可选择。整组预览会带入必要的新脚本和对话；原脚本保留。';
 const cancel=document.createElement('button');cancel.type='button';cancel.textContent='取消';cancel.onclick=()=>dialog.close();const submit=document.createElement('button');submit.type='submit';submit.textContent='预览脚本绑定';form.append(title,label,sightLabel,note,cancel,submit);dialog.append(form);dialog.onclose=()=>dialog.remove();document.body.append(dialog);form.onsubmit=async e=>{e.preventDefault();submit.disabled=true;try{const args={...(event.local_id?{local_id:event.local_id}:{index}),script:select.value,sight:Number(sight.value)},plan={summary:'绑定NPC脚本：'+select.value,operations:[{tool:'npc.bind-script',target:map,args_json:JSON.stringify(args)}]};assistant.review(await api('content-preview',{plan,context:await contentContext()}));dialog.close();}catch(error){note.textContent=error.message;}finally{submit.disabled=false;}};dialog.showModal();select.focus();
}

let mapObjectEpoch=0;
async function refreshMapObjectDraft(record){
 if(record.table!=='events'||state.activity!=='maps'||state.selected!==record.id||!state.map)return;
 const id=state.selected,generation=state.generation,epoch=++mapObjectEpoch;
 state.map.events=clone(record.value);state.npcImages=[];renderMapEventList(state.map,state.revision==='new');if(inspectorFocus?.map===id){inspectorFocus.removed=Boolean(record.removedEvent);const ask=$('context-records').querySelector('button');if(ask){ask.disabled=inspectorFocus.removed;ask.title=inspectorFocus.removed?'此事件已从草稿删除，撤销后可继续编辑':'';}}notifyContextChanged();paintMap();
 try{const bundles=recordResourceContext().drafts.filter(d=>d.table==='assets'&&!d.value?._studio_delete).map(d=>d.value),data=await api('events-preview',{value:record.value,bundles});
  const npcs=await Promise.all(data.npcs.filter(n=>!n.missing).map(async npc=>{const decoded=new Image();decoded.src=npc.image;await decoded.decode();return {...npc,decoded};}));
  if(epoch!==mapObjectEpoch||generation!==state.generation||state.activity!=='maps'||id!==state.selected)return;
  state.npcImages=npcs;state.map.events_draft_warning='';paintMap();
 }catch(error){if(epoch===mapObjectEpoch&&generation===state.generation){state.map.events_draft_warning='事件草稿预览失败：'+error.message;message(state.map.events_draft_warning);}}
}
async function openMapContext(group,index){
 if(state.draftMap){const id=state.selected;await activate('project');await authoring.editMapEvents(id);return;}
 const generation=state.generation,id=state.selected;message('载入事件关联…');
 try{const data=await api('context',{id,group,index,context:await contentContext()});if(generation!==state.generation)return;
 stopAudio($('context-records'));$('context-panel').hidden=false;$('context-records').replaceChildren();
 inspectorFocus={map:id,group,index};const selectedEvent=data.records.find(r=>r.table==='events')?.value?.[group]?.[index];if(group==='objects'&&selectedEvent?.local_id)inspectorFocus.local_id=selectedEvent.local_id;notifyContextChanged();
 const ask=document.createElement('button');ask.textContent='让 Codex 编辑此事件';ask.onclick=()=>assistant.toggle(true);$('context-records').append(ask);
 if(group==='warps'){const button=document.createElement('button');button.textContent='删除此出口';button.onclick=()=>openWarpRemoval(id,Number(index));$('context-records').append(button);}
 if(group==='objects'){
  const event=data.records.find(r=>r.table==='events')?.value.objects[index];
  if(event){const bind=document.createElement('button');bind.textContent='绑定已有脚本';bind.onclick=()=>openNpcScriptBinding(id,event,index,data.script_choices||[]);$('context-records').append(bind);const button=document.createElement('button');button.textContent='为此 NPC 创建对话';button.onclick=()=>openNpcDialogue(id,event,index);$('context-records').append(button);const battle=document.createElement('button');battle.textContent='绑定训练师战斗';battle.onclick=()=>openNpcBattle(id,event,index);$('context-records').append(battle);const prize=document.createElement('button');prize.textContent='绑定奖品柜台';prize.onclick=()=>openPrizeBinding(id,event);$('context-records').append(prize);}
 }

 for(const record of data.records)$('context-records').append(relatedEditor(record,api,async (saved,previousRevision)=>{
  for(const sibling of data.records)if(sibling.source===saved.source&&sibling.revision===previousRevision){sibling.revision=saved.revision;const key=contentKey(sibling);try{const draft=JSON.parse(localStorage.getItem(key));if(draft?.revision===previousRevision){draft.revision=saved.revision;localStorage.setItem(key,JSON.stringify(draft));}}catch{}}
  if(saved.table==='map-bindings'&&state.selected===id)await openMapContext(group,index);
  if(saved.table==='events'&&state.selected===id){const fresh=await api('map?id='+encodeURIComponent(id));state.revision=fresh.revision;dirty();await refreshMapObjectDraft({table:'events',id,value:fresh.events});if(saved.removedEvent){$('context-panel').hidden=true;message('事件已删除，关联脚本和对话保留');}else await openMapContext(group,Number(saved.path?.[1]??index));}
 },async()=>{const result=await $('save-workspace').onclick();if(result&&state.activity==='maps'&&state.selected===id)await openMapContext(group,index);return result;},async asset=>{if(asset.open_target)return openContent(asset.open_target);if(asset.edit_target)return openContent(asset.edit_target);await activate('assets');await pixels.importDraft({name:asset.label,image:asset.image,source:asset.source,frame_width:asset.width,frame_height:asset.height,columns:1,rows:1});},{onDraft:refreshMapObjectDraft}));message('在右侧编辑事件及其关联脚本、对话；地图草稿保留');
 }catch(e){message(e.message);}
}

$('undo').onclick=()=>{if(state.activity==='project')return authoring.undo();if(state.activity==='regions')return regions.undo();if(!state.undo.length)return;state.redo.push(clone(state.value));state.value=state.undo.pop();render();};
$('redo').onclick=()=>{if(state.activity==='project')return authoring.redo();if(state.activity==='regions')return regions.redo();if(!state.redo.length)return;state.undo.push(clone(state.value));state.value=state.redo.pop();render();};
async function saveNewSpecies(growthValue){
 const selected=state.selected,generation=state.generation;
 const species={table:'species',id:selected,value:clone(state.value),revision:state.revision};
 const stored=JSON.parse(localStorage.getItem('firered.studio.draft.v1.growth.'+selected)||'null');
 const growth={table:'growth',id:selected,value:clone(growthValue??(stored?.revision==='new'?stored.value:state.growth.value)),revision:'new'};
 await api('content-save',{drafts:[species,growth]});
 for(const d of [species,growth]){const key=contentKey(d),current=JSON.parse(localStorage.getItem(key)||'null');if(current&&JSON.stringify(current.value)===JSON.stringify(d.value))localStorage.removeItem(key);}
 if(generation===state.generation){await load(state.entries.find(e=>e.id===selected));}
 message('宝可梦及成长数据已保存');
}
const pendingRecordSaves=new Set();
$('save').onclick=async()=>{
 if(state.draftMap){await activate('project');return authoring.save();}
 if(state.activity==='project')return authoring.save();if(state.activity==='regions')return regions.save();
 const activity=state.activity,selected=state.selected,generation=state.generation,value=clone(state.value),expected=state.revision,key=draftKey(),isMap=!!state.map;
 if(activity==='species'&&expected==='new'){try{await saveNewSpecies();}catch(e){message(e.message);}return;}
 if(activity==='maps'&&expected==='new'&&localStorage.getItem(`firered.studio.draft.v1.events.${selected}`)){message('请在助手面板保存整组草稿，让新地图、脚本和 NPC 一起生效');return;}
 if(activity==='events'&&expected==='new'){message('请在助手面板保存整组草稿，让新地图、脚本和 NPC 一起生效');return;}
 if(activity==='encounters'&&JSON.parse(localStorage.getItem(`firered.studio.draft.v1.maps.${selected}`)||'null')?.revision==='new'){message('请使用保存全部草稿，让新地图与野生遭遇一起生效');return;}
 if(value?._studio_delete){try{await saveContent([{table:activity,id:selected}]);message('记录已删除；构建试玩后生效');}catch(e){message(e.message);}return;}
 if(pendingRecordSaves.has(key))return;pendingRecordSaves.add(key);
 try{
  const before=await readEditorDraft(key,{checkVersion:true});
  const result=await api(isMap?'save-map':'save-record',isMap?{id:selected,...value,revision:expected}:{table:activity,id:selected,value,revision:expected});
  try{
   const after=await readEditorDraft(key,{checkVersion:true});
   if(generation!==state.generation||JSON.stringify(value)!==JSON.stringify(state.value)||JSON.stringify(before)!==JSON.stringify(after)){
    message('提交的版本已保存；当前编辑和本机草稿已保留，请先导出并重新载入核对');return;
   }
   await writeEditorDraft(key,null);
  }catch(e){message('提交的版本已保存；本机草稿已保留，请先导出并重新载入核对：'+e.message);return;}
  state.revision=result.revision;state.baseline=value;state.undo=[];state.redo=[];
  if(value.source_document)try{localStorage.removeItem('johto.map-editor.draft.v1.'+value.source_document.id);}catch{}
  dirty();message('已保存；构建试玩后游戏使用新内容');
 }catch(e){message(e.message);}finally{pendingRecordSaves.delete(key);}
};
$('reload').onclick=async()=>{if(state.draftMap){openDraftMap(state.selected).catch(e=>message(e.message));return;}if(state.dirty&&!confirm('丢弃当前未保存草稿，重新载入源文件？'))return;await writeEditorDraft(draftKey(),null);load(state.entries.find(e=>e.id===state.selected)).catch(e=>message(e.message));};
function downloadDraft(value,suffix=''){
 const blob=new Blob([JSON.stringify({activity:state.activity,id:state.selected,...value},null,2)],{type:'application/json'});
 const a=document.createElement('a');a.href=URL.createObjectURL(blob);a.download=`${state.activity}-${state.selected}${suffix}.json`;a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);
}
$('export').onclick=()=>downloadDraft({value:state.value,revision:state.revision});
$('export-conflict').onclick=async()=>{try{downloadDraft(await readEditorDraft(draftKey()+'.conflict'),'-conflict');}catch(e){message(e.message);}};
function sameShape(a,b){
 if(a===null||b===null)return a===b;
 if(typeof a!==typeof b||Array.isArray(a)!==Array.isArray(b))return false;
 if(typeof a!=='object')return typeof b!=='number'||Number.isInteger(b);
 const keys=Object.keys(a);return keys.length===Object.keys(b).length&&keys.every(k=>Object.hasOwn(b,k)&&sameShape(a[k],b[k]));
}
$('import').onclick=()=>$('import-file').click();
$('import-file').onchange=async e=>{try{
 const file=e.target.files[0];if(!file)return;if(file.size>262144)throw Error('草稿超过 256KB');
 const data=JSON.parse(await file.text());
 if(data.activity!==state.activity||data.id!==state.selected)throw Error('请先选择草稿对应的模块与记录');
 if(state.map?.readonly)throw Error('城都生成地图请在地图工坊导入源项目');
 if(state.map){if(!data.value||!Number.isInteger(data.value.width)||!Number.isInteger(data.value.height)||!Array.isArray(data.value.blocks)||data.value.blocks.length!==data.value.width*data.value.height)throw Error('地图草稿尺寸错误');}else if(['credits','credits-scenes','credits-timeline','move-animations'].includes(state.activity)){const result=await api('content-preview',{plan:{operations:[{tool:state.activity==='move-animations'?'animation.program':state.activity==='credits'?'credits.replace':state.activity==='credits-timeline'?'credits.timeline':'credits.scenes',target:state.activity==='move-animations'?state.selected:'overview',args_json:JSON.stringify(data.value)}]},context:await contentContext()});data.value=result.drafts[0].value;}else if(!sameShape(state.baseline,data.value))throw Error('草稿格式错误');
 beginChange();state.value=data.value;render();message('草稿已导入，保存时会校验字段、引用及文件版本');
 }catch(error){message(error.message);}finally{e.target.value='';}};

function syncLayout(){
 if(!state.map)return false;if(!syncMounts())return false;$('source').textContent=`${state.value.width} × ${state.value.height} · ${state.map.generated?'城都地图':'火红地图'}`;state.map.width=state.value.width;state.map.height=state.value.height;
 state.protected=new Set(['objects','warps','coord_events','bg_events'].flatMap(k=>(state.map.events[k]||[]).map(e=>e.y*state.value.width+e.x)));
 $('map-width').value=state.value.width;$('map-height').value=state.value.height;
 // Expand the atlas with exact 8px quadrants; source hardware tile indices and
 // animation remain unchanged in the saved metatile definitions.
 const key=JSON.stringify(state.value.extra);if(state.atlasExtraKey===key)return true;
 state.atlasExtraKey=key;const canvas=document.createElement('canvas');canvas.width=256;canvas.height=1024;
 const ctx=canvas.getContext('2d');ctx.imageSmoothingEnabled=false;ctx.drawImage(state.baseImage||state.image,0,0);
 (state.value.extra||[]).forEach((item,j)=>{const brush=state.map.terrain.find(p=>p.id===item.terrain),pieces=brush.variants[item.mask].pieces,id=state.map.extra_start+j;
 for(let q=0;q<4;q++){const source=pieces[q],x=id%16*16+q%2*8,y=Math.floor(id/16)*16+Math.floor(q/2)*8;if(source.base_id!==undefined)ctx.drawImage(state.baseImage,source.base_id%16*16+source.base_q%2*8,Math.floor(source.base_id/16)*16+Math.floor(source.base_q/2)*8,8,8,x,y,8,8);ctx.save();ctx.translate(x,y+(source.flip_y?8:0));if(source.flip_y)ctx.scale(1,-1);ctx.drawImage(source.base_id!==undefined?state.foregroundImage:state.baseImage,source.id%16*16+source.q%2*8,Math.floor(source.id/16)*16+Math.floor(source.q/2)*8,8,8,0,0,8,8);ctx.restore();}});
 state.image=canvas;state.map.valid=[...state.baseValid,...(state.value.extra||[]).map((_,i)=>state.map.extra_start+i)];return true;
}
function setupTerrain(){
 const select=$('terrain-brush'),previous=select.value;select.replaceChildren();const plain=document.createElement('option');plain.value='';plain.textContent='手动图块 / 3×3 Smart Paths';select.append(plain);
 for(const p of state.map.terrain||[]){const option=document.createElement('option');option.value=p.id;option.textContent=p.label;select.append(option);}
 if(state.map.authoring){select.replaceChildren();for(const m of [{value:'~',label:'水域 · 自动岸线'},{value:'erase-upper',label:'擦除上层岩台'},{value:'prop:-',label:'擦除岩石道具'},{value:'clear-custom',label:'擦除自制素材'},...state.map.authoring.materials]){const o=document.createElement('option');o.value='cave:'+m.value;o.textContent=m.label;select.append(o);}select.value=[...select.options].some(o=>o.value===previous)?previous:'cave:.';$('terrain-hint').textContent='洞穴源图层：基层 / 水域 16px，上层 8px；共享撤销、草稿与保存。尺寸跟随源图；保留出口及 NPC，自制素材可从像素素材装入。';return;}
 select.value='';$('terrain-hint').textContent=(state.map.terrain||[]).length?'选笔刷后拖动，或使用矩形 / 桶填；草坪笔刷可擦除池塘和森林并重接边。':'此素材集使用手动图块或 3×3 Smart Paths：选取九宫格边框后开启智能路径。';
}
function activeTerrain(){return state.map&&$('layer').value==='tiles'?(state.map.terrain||[]).find(p=>p.id===$('terrain-brush').value):null;}
function applyTerrain(points){try{state.value=StudioTerrain.paint(state.value,state.map,activeTerrain(),points,state.protected,$('terrain-collision').checked);syncLayout();}catch(e){message(e.message);}}
$('map-capacity').onclick=async()=>{if(!state.map)return;const id=state.selected,generation=state.generation,before=JSON.stringify(state.value);try{await mapCapacity({api,id,value:clone(state.value),context:await contentContext(),apply:value=>{if(id!==state.selected||generation!==state.generation||before!==JSON.stringify(state.value))throw Error('地图草稿已变化，请重新打开素材容量');beginChange();state.value=value;render();message('素材范围已更新到草稿；可撤销，保存并构建后进入游戏');}});}catch(e){message(e.message);}};
$('map-palette').onclick=async()=>{if(!state.map)return;const id=state.selected,generation=state.generation,before=JSON.stringify(state.value);try{await mapPaletteEditor({api,id:state.revision==='new'?state.value.template_map:id,value:clone(state.value),revision:state.revision,context:await contentContext(),apply:value=>{if(id!==state.selected||generation!==state.generation||before!==JSON.stringify(state.value))throw Error('地图草稿已变化，请重新打开调色板');beginChange();state.value=value;render();message('配色已应用到地图草稿；保存并构建后生效');}});}catch(e){message(e.message);}};
$('terrain-brush').onchange=()=>{$('layer').value='tiles';$('tool').value='paint';$('smart-path').checked=false;paintMap();};
$('resize-map').onclick=async()=>{try{if(state.value.source_document){const snapshot=JSON.stringify(state.value),id=state.selected;const value=await api('resize-cave',{id,value:state.value,width:Number($('map-width').value),height:Number($('map-height').value),fill:'#'});if(id!==state.selected||snapshot!==JSON.stringify(state.value))throw Error('草稿已改变，请重试尺寸调整');beginChange();state.value=value;state.hover=null;render();message('洞穴尺寸已修改；左上角、出口与 NPC 保持原位，新增区域自动生成岩层。保存后构建试玩。');return;}const next=StudioTerrain.resize(state.value,Number($('map-width').value),Number($('map-height').value),(Number($('elevation').value)<<12)|(Number($('collision').value)<<10)|(state.tile&1023),state.map.events);beginChange();state.value=next;state.hover=null;render();message('尺寸已修改，左上角及事件坐标保持原位；新增区域使用当前图块、碰撞与高度；已有边界图案保留；相邻地图衔接需在试玩中检查。');}catch(e){message(e.message);}};
function currentPattern(){return state.pattern||{width:1,height:1,cells:[state.tile],sourceCells:[state.tile]};}
function brushPattern(){if(activeTerrain())return {width:1,height:1,cells:[state.tile]};const layer=$('layer').value;return layer==='tiles'?currentPattern():{width:1,height:1,cells:[Number($(layer).value)]};}
function paintOptions(){return {layer:$('layer').value,copyAttributes:$('copy-attributes').checked&&Boolean(currentPattern().fromMap),protected:state.protected};}
function setPattern(pattern){$('terrain-brush').value='';state.pattern=clone(pattern);state.pattern.sourceCells ||= [...pattern.cells];state.tile=pattern.cells.find(v=>v!==null)&1023;state.atlasBox=null;renderSelection();drawAtlas();paintMap();}
function renderSelection(){
 if(!state.image)return;const p=currentPattern(),c=$('selection');c.width=p.width*16;c.height=p.height*16;c.style.width=`${Math.min(p.width*32,256,144*p.width/p.height)}px`;
 const ctx=c.getContext('2d');ctx.clearRect(0,0,c.width,c.height);
 for(let i=0;i<p.cells.length;i++){const value=p.sourceCells?.[i]??p.cells[i];if(value===null)continue;const id=value&1023,x=i%p.width*16,y=Math.floor(i/p.width)*16;ctx.drawImage(state.image,id%16*16,Math.floor(id/16)*16,16,16,x,y,16,16);if(p.cells[i]===null){ctx.fillStyle='#172029cc';ctx.fillRect(x,y,16,16);}}
 $('tile-info').textContent=`选区 ${p.width} × ${p.height} · ${p.cells.filter(v=>v!==null).length} 格`;
 $('smart-path').title='仅画笔或桶填，且选区必须是完整 3×3；Shift 临时切换';
 $('smart-path').disabled=p.width!==3||p.height!==3||p.cells.some(v=>v===null)||$('layer').value!=='tiles';
 $('smart-help').textContent=$('smart-path').disabled?'Smart Paths：先左拖选择完整 3×3 边框图块，或右拖从地图取样。':'Smart Paths 已就绪：勾选智能路径后用画笔 / 桶填，Shift 临时切换。';
}
function setupMaterialGroups(){
 const select=$('atlas-category'),previous=select.value;select.replaceChildren();
 for(const g of [{id:'all',label:'全部素材'},...(state.map.material_groups||[]),{id:'automatic',label:'自动接边生成素材'},{id:'custom',label:'自制素材'}]){const o=document.createElement('option');o.value=g.id;o.textContent=g.label;select.append(o);}select.value=[...select.options].some(o=>o.value===previous)?previous:'all';
 $('atlas-tabs').replaceChildren();for(const o of select.options){const b=document.createElement('button');b.textContent=o.textContent;b.dataset.category=o.value;b.setAttribute('role','tab');b.onclick=()=>{select.value=o.value;state.atlasBox=null;drawAtlas();$('atlas-tabs').parentElement.scrollTop=0;};$('atlas-tabs').append(b);}
}
function drawAtlas(){
 if(!state.image)return;const c=$('atlas'),ctx=c.getContext('2d'),category=$('atlas-category').value||'all';
 let ids=state.map.valid;if(category==='automatic')ids=(state.value.extra||[]).map((_,i)=>state.map.extra_start+i);else if(category==='custom')ids=(state.map.custom_packs||[]).flatMap(p=>Object.values(p.metatiles));else if(category!=='all')ids=state.map.material_groups?.find(g=>g.id===category)?.tiles||[];
 for(const b of $('atlas-tabs').children){const active=b.dataset.category===category;b.setAttribute('aria-selected',String(active));b.tabIndex=active?0:-1;}
 const included=new Set(ids),rows=category==='all'?Array.from({length:state.image.height/16},(_,i)=>i):[...new Set(ids.map(i=>Math.floor(i/16)))].sort((a,b)=>a-b);
 state.atlasCells=(rows.length?rows:[-1]).flatMap(r=>Array.from({length:16},(_,x)=>included.has(r*16+x)?r*16+x:null));
 c.width=256;c.height=state.atlasCells.length;c.style.width=`${c.width*Number($('atlas-zoom').value)}px`;ctx.fillStyle='#263139';ctx.fillRect(0,0,c.width,c.height);
 state.atlasCells.forEach((id,i)=>{if(id!==null)ctx.drawImage(state.image,id%16*16,Math.floor(id/16)*16,16,16,i%16*16,Math.floor(i/16)*16,16,16);});
 $('atlas-category-info').textContent=`${ids.length} 个图块`;
 if(state.atlasBox){const [a,b]=state.atlasBox;ctx.strokeStyle='white';ctx.lineWidth=1;ctx.strokeRect(Math.min(a[0],b[0])*16+.5,Math.min(a[1],b[1])*16+.5,(Math.abs(a[0]-b[0])+1)*16-1,(Math.abs(a[1]-b[1])+1)*16-1);}
}
$('atlas-category').onchange=()=>{state.atlasBox=null;drawAtlas();};
function renderPrefabs(){const select=$('prefabs');select.replaceChildren();const empty=document.createElement('option');empty.value='';empty.textContent='选择兼容预制件…';select.append(empty);for(const [i,p]of(state.map.prefabs?.items||[]).entries()){const o=document.createElement('option');o.value=i;o.textContent=p.name;select.append(o);}}
$('prefabs').onchange=()=>{const item=state.map?.prefabs?.items[$('prefabs').value];if(item)setPattern(item.pattern);};
$('save-prefab').onclick=async()=>{const map=state.map;if(!map)return;try{const result=await api('save-prefab',{id:map.id,name:$('prefab-name').value,pattern:currentPattern(),revision:map.prefabs.revision});if(state.map===map){map.prefabs=result;renderPrefabs();}message('预制件已保存到项目素材库');}catch(e){message(e.message);}};
$('selection').onclick=e=>{const p=currentPattern(),r=e.currentTarget.getBoundingClientRect(),x=Math.floor((e.clientX-r.left)/r.width*p.width),y=Math.floor((e.clientY-r.top)/r.height*p.height),i=y*p.width+x;if(i>=0&&i<p.cells.length){p.cells[i]=p.cells[i]===null?p.sourceCells[i]:null;renderSelection();paintMap();}};
function atlasPoint(e){const c=$('atlas'),r=c.getBoundingClientRect();return [Math.max(0,Math.min(15,Math.floor((e.clientX-r.left)/r.width*16))),Math.max(0,Math.min(c.height/16-1,Math.floor((e.clientY-r.top)/r.height*c.height/16)))];}
let atlasStart=null;
$('atlas').onpointerdown=e=>{if(e.button!==0)return;e.preventDefault();atlasStart=atlasPoint(e);e.currentTarget.setPointerCapture(e.pointerId);state.atlasBox=[atlasStart,atlasStart];drawAtlas();};
$('atlas').onpointermove=e=>{if(atlasStart){state.atlasBox=[atlasStart,atlasPoint(e)];drawAtlas();}};
$('atlas').onpointerup=e=>{if(!atlasStart)return;const end=atlasPoint(e),start=atlasStart;atlasStart=null;const values=state.atlasCells;const pattern=MT.selection(values,16,values.length/16,start,end);if(pattern.cells.every(v=>v===null))return;setPattern(pattern);state.atlasBox=[start,end];drawAtlas();};
$('atlas').onpointercancel=()=>{atlasStart=null;};$('atlas-zoom').onchange=drawAtlas;
for(const id of ['zoom','overlay','grid-map','cursor-outline','player-view'])$(id).onchange=paintMap;
$('layer').onchange=()=>{renderSelection();paintMap();};
function point(e){const r=$('map').getBoundingClientRect();return [Math.floor((e.clientX-r.left)/r.width*state.map.width),Math.floor((e.clientY-r.top)/r.height*state.map.height)];}
function line(a,b,fn){const steps=Math.max(Math.abs(b[0]-a[0]),Math.abs(b[1]-a[1]));if(!steps){fn(...b);return;}for(let n=0;n<=steps;n++)fn(Math.round(a[0]+(b[0]-a[0])*n/steps),Math.round(a[1]+(b[1]-a[1])*n/steps));}
function smartEnabled(event){if(activeTerrain())return false;const p=currentPattern();return $('layer').value==='tiles'&&p.width===3&&p.height===3&&!p.cells.some(v=>v===null)&&Boolean($('smart-path').checked)!==Boolean(event.shiftKey);}
function applyCell(x,y,event={}){
 if(!state.map||state.map.readonly)return;
 if(activeTerrain()){applyTerrain([[x,y]]);return;}
 const p=brushPattern(),options=paintOptions();
 if(options.layer!=='tiles'&&(!Number.isInteger(p.cells[0])||p.cells[0]<0||p.cells[0]>(options.layer==='collision'?3:15)))return;
 if(smartEnabled(event))MT.smart(state.value.blocks,state.map,p,[[x,y]],options);else MT.stamp(state.value.blocks,state.map,p,x,y,options);
}
function snappedPoint(position,stroke,event){
 let p=[...position];
 if(event.ctrlKey||event.metaKey){if(!stroke.axis&& (p[0]!==stroke.last[0]||p[1]!==stroke.last[1])){stroke.anchor=[...stroke.last];stroke.axis=Math.abs(p[0]-stroke.last[0])>=Math.abs(p[1]-stroke.last[1])?'x':'y';}if(stroke.axis==='x')p[1]=stroke.anchor[1];if(stroke.axis==='y')p[0]=stroke.anchor[0];}
 else stroke.axis=null;
 const pattern=brushPattern();if(!smartEnabled(event))p=[stroke.start[0]+Math.round((p[0]-stroke.start[0])/pattern.width)*pattern.width,stroke.start[1]+Math.round((p[1]-stroke.start[1])/pattern.height)*pattern.height];
 return p;
}
function completeGesture(){const stroke=state.stroke;if(!stroke)return;
 if(stroke.before&&JSON.stringify(stroke.before)!==JSON.stringify(state.value)){state.undo.push(stroke.before);if(state.undo.length>60)state.undo.shift();state.redo=[];}
 state.stroke=null;state.dragBox=null;paintMap();dirty();}
$('map').oncontextmenu=e=>e.preventDefault();
$('map').onpointerdown=e=>{if(!syncMounts())return;
 if(!state.map||![0,1,2].includes(e.button))return;e.preventDefault();$('map').focus();$('map').setPointerCapture(e.pointerId);
 const p=point(e),tool=$('tool').value,scroll=$('map').parentElement;
 if(e.button===1||tool==='pan'){state.stroke={pan:true,origin:[e.clientX,e.clientY],scroll:[scroll.scrollLeft,scroll.scrollTop]};return;}
 if(e.button===2||tool==='picker'){state.stroke={pick:true,start:p,last:p};state.dragBox=[p,p];paintMap();return;}
 if(tool==='inspect'){const hits=[];for(const group of ['objects','warps','coord_events','bg_events'])for(const [i,event]of (state.map.events[group]||[]).entries())if(event.x===p[0]&&(event.y===p[1]||(group==='objects'&&event.y===p[1]+1)))hits.push([group,i]);if(hits.length)openMapContext(...hits[0]);return;}if(state.map.readonly)return;
 state.stroke={start:p,last:p,before:clone(state.value),axis:null,anchor:p};
 if(tool==='fill'){
  if(activeTerrain())applyTerrain(StudioTerrain.region(state.value,p,Boolean(e.ctrlKey||e.metaKey)));
  else if(smartEnabled(e))MT.smartFlood(state.value.blocks,state.map,currentPattern(),p,paintOptions(),Boolean(e.ctrlKey||e.metaKey));
  else MT.flood(state.value.blocks,state.map,brushPattern(),p,paintOptions(),Boolean(e.ctrlKey||e.metaKey));
  completeGesture();return;
 }
 if(['rect','maze','building'].includes(tool)){state.dragBox=[p,p];paintMap();return;}
 applyCell(...p,e);paintMap();
};
$('map').onpointermove=e=>{
 if(!state.map)return;const target=point(e);state.hover=target;state.hoverShift=e.shiftKey;
 const [x,y]=target;if(x>=0&&y>=0&&x<state.map.width&&y<state.map.height){const b=state.value.blocks[y*state.map.width+x];$('cell-info').textContent=`(${x}, ${y}) · #${b&1023} · 碰撞 ${(b>>10)&3} · 高度 ${b>>12}`;}
 const stroke=state.stroke;if(!stroke){paintMap();return;}
 if(stroke.pan){const scroll=$('map').parentElement;scroll.scrollLeft=stroke.scroll[0]-(e.clientX-stroke.origin[0]);scroll.scrollTop=stroke.scroll[1]-(e.clientY-stroke.origin[1]);return;}
 if(stroke.pick||['rect','maze','building'].includes($('tool').value)){stroke.last=target;state.dragBox=[stroke.start,target];paintMap();return;}
 const end=snappedPoint(target,stroke,e),pattern=brushPattern();
 if(smartEnabled(e))line(stroke.last,end,(px,py)=>applyCell(px,py,e));
 else {const grid=p=>[(p[0]-stroke.start[0])/pattern.width,(p[1]-stroke.start[1])/pattern.height];line(grid(stroke.last),grid(end),(px,py)=>applyCell(stroke.start[0]+px*pattern.width,stroke.start[1]+py*pattern.height,e));}
 stroke.last=end;paintMap();
};
$('map').onpointerup=e=>{const stroke=state.stroke;if(!stroke)return;
 if(stroke.pick){const pattern=MT.selection(state.value.blocks,state.map.width,state.map.height,stroke.start,point(e));pattern.fromMap=true;setPattern(pattern);}
 else if(!stroke.pan&&$('tool').value==='building'){try{MT.building(state.value.blocks,{...state.map,custom_tilesets:state.value.custom_tilesets},currentPattern(),stroke.start,point(e),paintOptions());}catch(error){message(error.message);}}
 else if(!stroke.pan&&$('tool').value==='maze'){
  try{const end=point(e),left=Math.max(0,Math.min(stroke.start[0],end[0])),top=Math.max(0,Math.min(stroke.start[1],end[1])),w=Math.floor((Math.abs(end[0]-stroke.start[0])+1)/2),h=Math.floor((Math.abs(end[1]-stroke.start[1])+1)/2);
   const wall=activeTerrain(),pattern=currentPattern();
   const next=StudioTerrain.buildMaze(state.value,state.map,{rect:[left,top,left+w*2-1,top+h*2-1],seed:Number($('maze-seed').value),...(wall?{brush:wall.id}:{pattern,floor:Number($('maze-floor').value)})},state.protected,MT.smart);
   state.value=next;syncLayout();message('迷宫已生成 · '+(w*2)+'×'+(h*2)+' 格'+(wall?'，含额外一行树根':''));
  }catch(error){message(error.message);}
 }
 else if(!stroke.pan&&$('tool').value==='rect'){if(activeTerrain()){const end=point(e),points=[];for(let y=Math.min(stroke.start[1],end[1]);y<=Math.max(stroke.start[1],end[1]);y++)for(let x=Math.min(stroke.start[0],end[0]);x<=Math.max(stroke.start[0],end[0]);x++)points.push([x,y]);applyTerrain(points);}else MT.rectangle(state.value.blocks,state.map,brushPattern(),stroke.start,point(e),paintOptions());}
 completeGesture();};
$('map').onpointercancel=completeGesture;$('map').onpointerleave=()=>{if(!state.stroke){state.hover=null;paintMap();}};
function zoomBy(delta){const select=$('zoom');select.value=Math.max(1,Math.min(4,Number(select.value)+delta));paintMap();}
$('map').addEventListener('wheel',e=>{if(e.ctrlKey||e.metaKey){e.preventDefault();zoomBy(e.deltaY<0?1:-1);}},{passive:false});

let refreshAfterBuild=false;
$('build').onclick=async()=>{try{const r=await fetch('/api/editor/build',{method:'POST',headers:{'Content-Type':'application/json'},body:'{}'});const data=await r.json();if(!r.ok)throw Error(data.error);refreshAfterBuild=true;message('开始构建已保存内容；未保存草稿不会参与构建');pollBuild();}catch(e){message(e.message);}};
async function pollBuild(){try{const job=await(await fetch('/api/editor/job')).json();message(job.error||job.phase);$('build').disabled=job.running;if(job.running)setTimeout(pollBuild,1200);else if(refreshAfterBuild){refreshAfterBuild=false;if(!job.error&&$('game').getAttribute('src'))refreshPlay();}}catch(e){message(e.message);}}
const scriptDebugger=createScriptDebugger({frame:$('game'),host:$('script-debugger')});
function refreshPlay(){$('game').src='/?mode='+$('play-mode').value+'&embedded=1&studioDebug='+scriptDebugger.reset();}
$('play').onclick=()=>{if(!$('game').src||$('game').src==='about:blank')refreshPlay();scriptDebugger.reopen();$('play-dialog').showModal();};$('close-play').onclick=async()=>{await scriptDebugger.close();$('play-dialog').close();};$('play-dialog').addEventListener('cancel',e=>{e.preventDefault();$('close-play').click();});$('refresh-play').onclick=refreshPlay;$('play-mode').onchange=refreshPlay;
$('play-dialog').addEventListener('close',()=>$('game').contentWindow?.postMessage({type:'firered-audio-visibility',hidden:true},location.origin));
window.addEventListener('keydown',e=>{
 if(['INPUT','TEXTAREA','SELECT'].includes(e.target.tagName)||e.target.isContentEditable)return;
 if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='z'){e.preventDefault();$(e.shiftKey?'redo':'undo').click();return;}
 if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='y'){e.preventDefault();$('redo').click();return;}
 if(!state.map)return;
 if((e.ctrlKey||e.metaKey)&&['+','=','-'].includes(e.key)){e.preventDefault();zoomBy(e.key==='-'?-1:1);return;}
 if(e.ctrlKey||e.metaKey||e.altKey)return;
 const tool={n:'paint',b:'fill',r:'rect',e:'picker',p:'inspect',m:'pan'}[e.key.toLowerCase()];if(tool){e.preventDefault();$('tool').value=tool;}
 for(const [key,id]of [['c','cursor-outline'],['v','player-view']])if(e.key.toLowerCase()===key){e.preventDefault();$(id).checked=!$(id).checked;paintMap();}
});
window.addEventListener('beforeunload',e=>{if(state.dirty||regions.dirty()||authoring.dirty()){e.preventDefault();e.returnValue='';}});
const studioReady=(async()=>{try{state.catalog=await api('catalog');for(const [id,label] of [['maps','地图制作'],['regions','区域编辑'],['project','内容创作'],['assets','像素素材'],...state.catalog.tables.filter(t=>t.id!=='dex').map(t=>[t.id,t.label])]){const button=document.createElement('button');button.textContent=label;button.dataset.id=id;button.onclick=()=>activate(id).catch(e=>message(e.message));$('activities').append(button);}await activate('maps');}catch(e){message(e.message);}})();

async function mountPixelAsset(bundle,kind,item){
 if(!pixelMapTarget)throw Error('请先在地图制作中选择一张地图，再将素材用于该地图');
 if(authoring.context().value.operations.some(o=>o.table==='maps'&&o.action!=='delete'&&(o.action==='rename'?o.new_id:o.id)===pixelMapTarget)){await openDraftMap(pixelMapTarget);}else{await activate('maps');const target=state.entries.find(e=>e.id===pixelMapTarget);if(!target)throw Error('目标地图不存在');await load(target);}
 const generation=state.generation,data=await api('mount-asset',{id:state.draftMap?state.map.template_map:state.selected,value:state.value,asset:bundle.id});
 const image=new Image();image.src=data.atlas;await image.decode();const foregroundImage=new Image();foregroundImage.src=data.foreground_atlas||data.atlas;await foregroundImage.decode();if(generation!==state.generation)return;state.foregroundImage=foregroundImage;
 beginChange();state.value=data.value;state.mountCache.set(JSON.stringify([data.value.tileset_map||null,data.value.custom_tilesets||[],data.value.material_trim||null,data.value.source_document?.palette_overrides||data.value.palette_overrides||null]),{image,valid:data.valid.filter(id=>id<state.map.extra_start||id>=data.custom_start),custom_start:data.custom_start,custom_packs:data.custom_packs});state.map.custom_packs=data.custom_packs;state.map.custom_start=data.custom_start;state.baseImage=image;state.image=image;state.baseValid=data.valid;state.atlasExtraKey=null;syncLayout();
 const pack=data.custom_packs.find(p=>p.id===bundle.id),metas=new Map(bundle.metatiles.map(m=>[m.id,m]));
 const block=id=>id===null?null:pack.metatiles[id]|((metas.get(id).collision||0)<<10)|((metas.get(id).elevation||0)<<12);
 const pattern=kind==='metatiles'?{width:1,height:1,cells:[block(item.id)],fromMap:true}:{width:item.width,height:item.height,cells:item.cells.map(block),fromMap:true};
 setPattern(pattern);$('copy-attributes').checked=true;$('tool').value='paint';$('atlas-category').value='custom';drawAtlas();dirty();
 message('素材已装入地图草稿，点击画布放置；保存地图后构建试玩。'+(pack.remapped?'当前地图无空闲调色板，已将新素材匹配到现有颜色，请检查预览。':''));
}

for(const [id,className,key]of [['toggle-nav','nav-collapsed','firered.studio.nav-collapsed'],['toggle-browser','browser-collapsed','firered.studio.browser-collapsed']]){
 try{document.body.classList.toggle(className,localStorage.getItem(key)==='1');}catch{}
 $(id).setAttribute('aria-expanded',String(!document.body.classList.contains(className)));
 $(id).onclick=()=>{const collapsed=document.body.classList.toggle(className);$(id).setAttribute('aria-expanded',String(!collapsed));try{localStorage.setItem(key,collapsed?'1':'0');}catch{}};
}

$('atlas-tabs').onkeydown=e=>{const tabs=Array.from($('atlas-tabs').children),index=tabs.indexOf(document.activeElement);if(index<0)return;let next;if(e.key==='ArrowRight')next=(index+1)%tabs.length;else if(e.key==='ArrowLeft')next=(index+tabs.length-1)%tabs.length;else if(e.key==='Home')next=0;else if(e.key==='End')next=tabs.length-1;else return;e.preventDefault();tabs[next].click();tabs[next].focus();};

function syncMounts(){
 const key=JSON.stringify([state.value.tileset_map||null,state.value.custom_tilesets||[],state.value.material_trim||null,state.value.source_document?.palette_overrides||state.value.palette_overrides||null]),cached=state.mountCache?.get(key);
 if(cached){if(state.baseImage!==cached.image){state.baseImage=cached.image;state.baseValid=cached.valid;state.map.custom_start=cached.custom_start;state.map.custom_packs=cached.custom_packs;state.atlasExtraKey=null;for(const k of ['terrain','extra_start','material_groups','prefabs','door_tiles','layers'])if(cached[k]!==undefined)state.map[k]=cached[k];if(cached.foregroundImage)state.foregroundImage=cached.foregroundImage;setupTerrain();setupMaterialGroups();renderPrefabs();}return true;}
 if(state.mountPending!==key){const generation=state.generation;state.mountPending=key;api('preview-mounts',{id:state.draftMap?state.map.template_map:state.revision==='new'?state.value.template_map:state.selected,value:state.value}).then(async d=>{const image=new Image();image.src=d.atlas;await image.decode();const foregroundImage=new Image();foregroundImage.src=d.foreground_atlas||d.atlas;await foregroundImage.decode();if(generation!==state.generation)return;state.mountCache.set(key,{...d,image,foregroundImage,valid:d.valid.filter(id=>id<d.extra_start||id>=d.custom_start)});state.mountPending=null;render();drawAtlas();renderSelection();}).catch(e=>{if(generation===state.generation){state.mountPending=null;message(e.message);}});}return false;
}
function contentKey(d){if(d.storage_key)return d.storage_key;if(d.table==='region_view')return `firered.studio.region-draft.v1.${d.id}`;return d.table==='assets'?`firered.studio.pixel.v1.${d.id}`:`firered.studio.draft.v1.${d.table}.${d.id}`;}
async function storedContent(d){const options={checkVersion:true};if(d.table==='assets')return readPixelDraft(d.id,options);return d.table==='project'&&d.id==='content'?await readProjectDraft(options):readEditorDraft(contentKey(d),options);}
async function storeContent(d,value){if(value&&d._content_workflow)value={...value,_content_workflow:d._content_workflow};if(d.table==='assets'){await writePixelDraft(d.id,value);return;}if(d.table==='project'&&d.id==='content'){await writeProjectDraft(value);return;}await writeEditorDraft(contentKey(d),value);}
function assertContextReady(){
 if(state.activity==='project'&&($('content-authoring').inert||$('authoring-kind').disabled)||state.activity==='assets'&&$('pixel-editor').inert||state.activity==='regions'&&$('region-editor').inert)throw Error('当前内容仍在载入或提交，请等待完成后再生成方案');
}
function mapObservation(){
 if(!state.map||state.activity!=='maps')return null;
 const base={scope:'map_editor_observation_only',map_id:state.selected,width:state.value.width,height:state.value.height,tile_size:16};
 if(state.loadedGeneration!==state.generation||state.stroke||!syncLayout()||cave?.active()&&!cave.ready())return {...base,omitted_reason:'地图正在载入、绘制或重算接边；未附旧画面'};
 paintMap();const canvas=$('map');
 if(canvas.width>4096||canvas.height>4096)return {...base,omitted_reason:'地图超过当前附图尺寸上限'};
 const data=canvas.toDataURL('image/png');
 if(data.length>12000000)return {...base,omitted_reason:'地图图片超过当前附件大小上限'};
 return {...base,overlays:{grid:$('grid-map').checked,collision:$('overlay').checked,upper:cave?.active()&&$('cave-upper-overlay').checked,events:true,cursor:Boolean(state.hover),selection:Boolean(state.dragBox)},npc_display:'initial sprites; includes story-hidden NPCs; unresolved appearances may be event boxes',rendered_image:{width:canvas.width,height:canvas.height,data_url:data}};
}
async function readyForContent(){await studioReady;if(!state.catalog)throw Error('内容目录加载失败，请重新载入编辑器');}
function editorFocus(){
 if(state.loading)return {loading:true};
 if(state.activity==='regions')return regions.focus();
 if(state.activity==='assets')return pixels?.focus();
 return {...(state.activity==='species'?{section:$('form').querySelector('.species-tabs [aria-selected=true]')?.dataset.section}:{}),...(state.activity==='maps'&&!$('context-panel').hidden&&inspectorFocus?.map===state.selected&&!inspectorFocus.removed?{focus:{...inspectorFocus}}:{}),...(state.selected?{table:state.activity,id:recordIdentity(state.activity,state.value,recordIdentity(state.activity,state.baseline,state.selected))}:{})};
}
async function contentContext(){
 assertContextReady();const generation=state.generation;
 const drafts=[];for(let i=0;i<localStorage.length;i++){const key=localStorage.key(i);if(key==='firered.studio.draft.v1.project.content')continue;try{if(key.startsWith('firered.studio.draft.v1.')&&!key.endsWith('.conflict')){const rest=key.slice('firered.studio.draft.v1.'.length),dot=rest.indexOf('.');if(dot>0){const d=await readEditorDraft(key,{observe:false});if(d&&d.dirty!==false)drafts.push({table:rest.slice(0,dot),id:rest.slice(dot+1),value:d.value,revision:d.revision,...(d._content_workflow?{_content_workflow:d._content_workflow}:{})});}}else if(key.startsWith('firered.studio.pixel.v1.')&&!key.endsWith('.conflict')){const id=key.slice('firered.studio.pixel.v1.'.length),d=await readPixelDraft(id,{observe:false});if(d&&d.dirty!==false)drafts.push({table:'assets',id,value:d.value,revision:d.revision,...(d._content_workflow?{_content_workflow:d._content_workflow}:{})});}}catch{}}
 const projectDraft=await readProjectDraft({observe:false});if(projectDraft?.value.operations.length)drafts.push({table:'project',id:'content',value:projectDraft.value,revision:projectDraft.revision});
 assertContextReady();if(generation!==state.generation)throw Error('收集上下文时切换了内容，请在当前页面重新生成方案');
 const p=state.draftMap?authoring.context():state.activity==='assets'?pixels?.context():state.activity==='project'?authoring.context():null;
 if(state.activity==='regions'){const region=regions.context();return {region_editor:region,editing:region?.editing,drafts};}
 const editing=state.activity==='project'?authoring.selectionContext():state.map?{scope:'selection_only',table:'maps',id:state.selected,action:'put',editor:'map_canvas',width:state.value.width,height:state.value.height,layer:$('layer').value,tool:$('tool').value,brush:clone(currentPattern()),brush_scope:'palette_pattern_not_map_region',form_values_included:false}:null;
 const scene=state.activity==='project'?authoring.sceneObservation():null;const map=mapObservation();
 return {...(map?{map_preview:map}:{}),...(scene?{scene_preview:scene}:{}),...(editing?{editing}:{}),...(p?{...p,table:state.draftMap||state.activity==='project'?'project':'assets'}:state.selected?{table:state.activity,id:state.selected,value:clone(state.value),revision:state.revision,selection:state.map?currentPattern():null}:{}),drafts};
}
async function currentContent(d){if(d.table==='region_view'){const local=await storedContent(d);if(!local)throw Error('区域草稿已移除，请重新生成方案');return local;}if(d.table==='project'&&d.id==='content'&&(state.activity==='project'||state.draftMap))return authoring.context();if(state.activity===d.table&&(state.selected===d.id||recordIdentity(d.table,state.value,recordIdentity(d.table,state.baseline,state.selected))===d.id))return {value:clone(state.value),revision:state.revision,...(state.contentWorkflow?{_content_workflow:state.contentWorkflow}:{})};const p=pixels?.context();if(state.activity==='assets'&&d.table==='assets'&&p?.id===d.id)return {value:p.value,revision:p.revision};const local=await storedContent(d);if(local)return {value:local.value,revision:local.revision,...(local._content_workflow?{_content_workflow:local._content_workflow}:{})};return api('content?table='+encodeURIComponent(d.table)+'&id='+encodeURIComponent(d.id));}
async function refreshContent(){if(state.activity==='regions'){await regions.open();return;}if(state.draftMap){const id=state.selected;await authoring.open();if(authoring.context().value.operations.some(o=>o.table==='maps'&&o.action!=='delete'&&(o.action==='rename'?o.new_id:o.id)===id)){await openDraftMap(id);}else{state.catalog=await api('catalog');if(state.catalog.maps.some(m=>m.id===id)){await activate('maps');await load(state.entries.find(m=>m.id===id));}else await activate('project');}return;}if(state.activity==='project'){await authoring.open();return;}if(state.activity==='assets'){await pixels?.reload();return;}if(state.selected){const e=state.entries.find(e=>e.id===state.selected);if(e)await load(e);}}
async function applyContent(drafts){
 const releaseForm=state.activity==='project'?authoring.protectForm():null;try{
 const receipt=[];for(const d of drafts){const current=await currentContent(d);if(current.revision!==d.revision||JSON.stringify(current.value)!==JSON.stringify(d.before))throw Error(d.id+' 的草稿已变化，请重新生成方案');receipt.push({d:clone(d),previous:await storedContent(d)});}
 const regionWrites=[];
 for(const entry of [...receipt]){
   const source=entry.d.region_context;if(!source||source.mode!=='world-maps')continue;
   const target={table:'region_view',id:source.mode},previous=await storedContent(target);
   const current=previous||(state.activity==='regions'&&regions.context()?.mode===source.mode?regions.context():await regionApi(source.mode));
   if(current.revision!==source.revision||JSON.stringify(current.value)!==JSON.stringify(source.value))throw Error('生成方案后地区草稿已变化，请重新生成，避免覆盖手工修改');
   const projected=await api('authoring-world-maps',{operations:entry.d.value.operations});
   if(JSON.stringify(await storedContent(target))!==JSON.stringify(previous))throw Error('准备应用时地区草稿已变化，请重新生成方案');
   const value={value:clone(projected.value),baseline:clone(projected.value),revision:projected.revision,history:{undo:[clone(source.value)],redo:[]},view:clone(previous?.view||{active:source.editing?.region_id})};
   const d={...target,before:clone(current.value),value:clone(value.value),revision:value.revision};
   regionWrites.push({target:d,previous,value});receipt.push({d,previous});
 }
 const writes=receipt.filter(({d})=>d.table!=='region_view').map(({d,previous})=>({target:d,previous,value:d.table==='project'&&d.id==='content'?projectDraftChange(previous,d.value,d.revision):d.table==='assets'?pixelDraftChange(previous,d.before,d.value,d.revision):recordDraftChange(previous,d.before,d.value,d.revision)}));
 writes.push(...regionWrites);
 await persistDraftBatch(writes,storeContent);
 if(state.activity!=='assets')for(const {d}of receipt)if(d.table==='assets')pixels.invalidate(d.id);await refreshContent();return receipt;
 }finally{releaseForm?.();}
}
async function undoContent(receipt){
 const releaseForm=state.activity==='project'?authoring.protectForm():null;try{
 const writes=[];
 for(const {d,previous}of receipt){
  const current=await currentContent(d);
  if(current.revision!==d.revision||JSON.stringify(current.value)!==JSON.stringify(d.value))throw Error(d.id+' 在应用后已有编辑或保存，请使用内容自身的撤销，避免覆盖手工修改');
  writes.push({target:d,value:previous,previous:await storedContent(d)});
 }
 await persistDraftBatch(writes,storeContent,'撤销');
 if(state.activity!=='assets')for(const {d}of receipt)if(d.table==='assets')pixels.invalidate(d.id);
 await refreshContent();
 }finally{releaseForm?.();}
}
async function saveContent(drafts){
 const releaseForm=state.activity==='project'?authoring.protectForm():null;try{
 const values=[],snapshots=new Map(),key=d=>d.table+':'+d.id;
 for(const d of drafts){snapshots.set(key(d),await storedContent(d));values.push({table:d.table,id:d.id,...(snapshots.get(key(d))?._content_workflow?{_content_workflow:snapshots.get(key(d))._content_workflow}:{}),...await currentContent(d)});}
 const result=await api('content-save',{drafts:values}),retained=[];
 for(const d of result.saved){
  try{
   const local=await storedContent(d),sent=values.find(v=>key(v)===key(d)),current=await currentContent(d);
   if(!sent||JSON.stringify(local)!==JSON.stringify(snapshots.get(key(d)))||JSON.stringify(current.value)!==JSON.stringify(sent.value)){
    retained.push(d.id+'：保存期间已有新修改');continue;
   }
   if(local)await storeContent(d,null);
   if(state.activity!=='assets'&&d.table==='assets')pixels.invalidate(d.id);
  }catch(e){retained.push(d.id+'：'+e.message);}
 }
 assistant?.workspaceSaved?.(result.saved.map(d=>({...d,value:values.find(v=>key(v)===key(d))?.value})));
 if(retained.length)return {message:'提交的版本已保存；以下本机草稿已保留，请先导出并重新载入核对：'+retained.join('；')};
 try{await refreshContent();}catch(e){return {message:'提交的版本已保存，但页面刷新失败，请重新载入：'+e.message};}
 return {message:'整组已保存；构建试玩后生效'};
 }finally{releaseForm?.();}
}
async function acknowledgeSaved(records,values){
 // Acknowledge committed content before any async catalog/form refresh. Refreshing
 // the tab at the next await must not resurrect the saved proposal or old drafts.
 for(const d of records){
  const sent=values.find(v=>v.table===d.table&&v.id===d.id);if(!sent)continue;
  const target={...d,...(sent.storage_key?{storage_key:sent.storage_key}:{})};
  try{const local=await storedContent(target);if(!local)continue;
   if(JSON.stringify(local.value)===JSON.stringify(sent.value))await storeContent(target,null);
   else if(local.revision===sent.revision)await storeContent(target,{...local,revision:d.revision});
  }catch(e){message('提交版本已保存；本机草稿已保留，请重新载入核对：'+e.message);}
 }
 const activeId=recordIdentity(state.activity,state.value,recordIdentity(state.activity,state.baseline,state.selected));
 const active=values.find(d=>d.table===state.activity&&(d.id===state.selected||d.id===activeId));
 const committed=active&&records.find(d=>d.table===active.table&&d.id===active.id);
 if(committed&&state.revision===active.revision){state.revision=committed.revision;state.baseline=clone(active.value);if(state.map)state.map.revision=committed.revision;dirty();}
 for(const editor of document.querySelectorAll('.related-editor'))editor.rebaseSaved?.(records);
 if(state.activity==='assets')pixels?.rebaseSaved?.(records,values);else for(const d of records)if(d.table==='assets')pixels?.invalidate(d.id);
 regions.rebaseSaved?.(records,values,state.activity==='regions');
 assistant.workspaceSaved(records.map(d=>({...d,value:values.find(v=>v.table===d.table&&v.id===d.id)?.value})));speciesTabStatus();
}
$('save-workspace').onclick=async()=>{
 const button=$('save-workspace');button.disabled=true;
 try{const ctx=await contentContext(),drafts=new Map(ctx.drafts.map(d=>[d.table+':'+d.id,d]));
  const activeDirty=state.activity==='regions'?regions.currentDirty():state.activity==='assets'?Boolean(drafts.has('assets:'+ctx.id)):state.dirty;
  if(activeDirty&&ctx.table&&ctx.id)drafts.set(ctx.table+':'+ctx.id,{table:ctx.table,id:ctx.id,value:ctx.value,revision:ctx.revision,...(ctx.warp_bases?{warp_bases:ctx.warp_bases}:{}),...(ctx.connection_bases?{connection_bases:ctx.connection_bases}:{})});
  if(!drafts.size){message('没有需要保存的工作区草稿');return;}
  const result=await saveContent([...drafts.values()]);message('工作区草稿已整组保存；构建试玩后生效。');return result;
 }catch(e){message(e.message);}finally{button.disabled=false;}
};
async function openContent(d){if(d.project_map){await activate('project');if(d.table==='events')await authoring.editMapEvents(d.id);else if(authoring.context().value.operations.some(o=>['maps','events'].includes(o.table)&&(o.action==='rename'?o.new_id:o.id)===d.id))await openDraftMap(d.id);else{await activate('maps');const entry=state.entries.find(e=>e.id===d.id);if(!entry)throw Error('此地图已不存在');await load(entry);}return;}await readyForContent();if(['growth','dex'].includes(d.table)){rememberSpeciesSection(d.table);await openContent({table:'species',id:d.id});chooseSpeciesSection(d.table,{scroll:true});return;}if(d.table==='audio-bindings'){const target=Object.keys(d.value?.bindings||{})[0]||'MUS_PALLET';chooseAudio(target.startsWith('SE_')?'sfx':'bgm',target,()=>{});return;}if(d.table==='audio'){chooseAudio(d.value?.kind||((d.id||'').startsWith('MUS_')?'bgm':'sfx'),d.id,()=>{},{importedOnly:true,editSource:d.id});return;}if(d.table==='credits-timeline'){state.timelinePage=d.page||null;state.timelineFocusIndex=Number.isInteger(d.index)?d.index:null;}await activate(d.table==='world-maps'?'regions':d.table);if(d.table==='project')return;if(['regions','world-maps'].includes(d.table)){await regions.reload(d.table);return;}if(d.table==='assets'){if(d.sprite)await pixels.openSprite(d.id,d.sprite,d.frame??0);else await pixels.load(d.id);return;}if(['maps','events','encounters','texts','scripts','map-scripts','trigger-scripts','abilities','trainers','prizes','moves','move-animations','items','species','movements','trades','menus','trade-mail','heal-locations','ferry-ports','ferry-routes'].includes(d.table))restoreAuthoredEntries();let entry=state.entries.find(e=>e.id===d.id||e.content_id===d.id);if(!entry&&['abilities','trainers','prizes','moves','move-animations','items','species','encounters'].includes(d.table)){const record=await api('record?table='+d.table+'&id='+encodeURIComponent(d.id));if(record.value&&(record.revision!=='new'||d.table==='encounters')){entry={id:d.id,label:(record.value.name||d.id)+(record.value.id?' · '+record.value.id:'')};state.entries.unshift(entry);}}if(!entry)throw Error('未找到内容');await load(entry);}
async function currentEditorVisual(){
 if(state.activity==='regions'){const before=JSON.stringify(await contentContext()),picture=await regions.assistantVisual();if(before!==JSON.stringify(await contentContext()))throw Error('区域或关联草稿已变化，请重新附图。');return picture;}
 if(state.activity==='assets')return pixels.assistantVisual();
 if(state.activity==='credits-timeline'){const preview=$('form').querySelector('.credits-timeline-editor');if(!preview?.assistantVisual)throw Error('请先生成当前片尾预览。');return preview.assistantVisual();}
 if(['move-animations','field-animation'].includes(state.activity)){const preview=$('form').querySelector('.animation-preview');if(!preview?.assistantVisual)throw Error('请先打开并生成当前动画预览。');return preview.assistantVisual();}
 if(state.activity!=='maps'||!state.map)throw Error('当前内容没有可附加画面；支持地图、区域总览、地区大地图、像素素材和招式动画。');
 if(state.map.events_draft_warning)throw Error(state.map.events_draft_warning);
 const snapshot=await contentContext(),signature=JSON.stringify(snapshot),canvas=$('map'),scroll=canvas.closest('.map-scroll'),zoom=canvas.getBoundingClientRect().width/canvas.width;
 if(!zoom||canvas.width!==snapshot.value.width*16||canvas.height!==snapshot.value.height*16)throw Error('地图画布尚未就绪，请稍后重新附图。');
 const bounds=canvas.getBoundingClientRect(),view=scroll.getBoundingClientRect(),left=view.left+scroll.clientLeft,top=view.top+scroll.clientTop,x=Math.min(snapshot.value.width-1,Math.max(0,Math.floor((left-bounds.left)/zoom/16))),y=Math.min(snapshot.value.height-1,Math.max(0,Math.floor((top-bounds.top)/zoom/16))),right=Math.ceil((Math.min(bounds.right,left+scroll.clientWidth)-bounds.left)/zoom/16),bottom=Math.ceil((Math.min(bounds.bottom,top+scroll.clientHeight)-bounds.top)/zoom/16),width=Math.min(snapshot.value.width-x,64,Math.max(1,right-x)),height=Math.min(snapshot.value.height-y,64,Math.max(1,bottom-y));
 const events=snapshot.drafts.find(d=>d.table==='events'&&d.id===snapshot.id)?.value||state.map.events,bundles=snapshot.drafts.filter(d=>d.table==='assets'&&!d.value?._studio_delete).map(d=>d.value);
 const data=await api('map-draft-thumbnail',{id:snapshot.id,value:snapshot.value,events,bundles}),image=new Image();image.src=data.image;await image.decode();
 if(signature!==JSON.stringify(await contentContext()))throw Error('地图或关联草稿已变化，请重新附图。');
 const capture=document.createElement('canvas');capture.width=width*16;capture.height=height*16;capture.getContext('2d').drawImage(image,x*16,y*16,width*16,height*16,0,0,width*16,height*16);
 return {kind:'map',id:snapshot.id,value:snapshot.value,rect:{x,y,width,height},image:capture.toDataURL('image/png')};
}
assistant=createAssistant({api,context:contentContext,focus:editorFocus,visual:currentEditorVisual,apply:applyContent,undo:undoContent,save:saveContent,openTarget:openContent,importImage:async d=>{await activate('assets');await pixels.importDraft(d);},message});
$('assistant-open').onclick=assistant.toggle;

function newMapDialog(){
 const templates=state.catalog.maps.filter(m=>!m.custom);$('map-templates').replaceChildren(...templates.map(m=>{const o=document.createElement('option');o.value=m.id;return o;}));
 $('new-map-kind').value='tiles';$('new-map-template').value=templates.some(m=>m.id===state.selected)?state.selected:'PalletTown';$('new-map-id').value='';$('new-map-error').textContent='';$('new-map-dialog').showModal();$('new-map-id').focus();
}
$('new-map-kind').onchange=()=>{if($('new-map-kind').value==='cave')$('new-map-template').value='MtMoon_1F';};
$('new-map').onclick=newMapDialog;$('close-new-map').onclick=()=>$('new-map-dialog').close();
$('new-map-form').onsubmit=async e=>{e.preventDefault();$('confirm-new-map').disabled=true;try{
 const id=$('new-map-id').value.trim();
 await authoring.createMap(id,{template_map:$('new-map-template').value.trim(),width:Number($('new-map-width').value),height:Number($('new-map-height').value),fill:Number($('new-map-fill').value)|(Number($('new-map-elevation').value)<<12)|($('new-map-blocked').checked?3072:0),...($('new-map-kind').value==='cave'?{source_document:StudioCave.newDocument(id,Number($('new-map-width').value),Number($('new-map-height').value))}:{})});
 $('new-map-dialog').close();await openDraftMap(id);
 message('新地图已加入内容草稿；绘制、添加事件后可整组保存。');
 }catch(e){$('new-map-error').textContent=e.message;}finally{$('confirm-new-map').disabled=false;}};

$('new-pokemon').onclick=async()=>{try{const base=state.selected?clone(state.value):null;const source=base?.name||'BULBASAUR';await activate('project');await authoring.newPokemon(source,base);}catch(e){message(e.message);}};

let reconnectReceipt=null,reconnectBusy=false;
$('reconnect-terrain').onclick=async()=>{
 if(reconnectBusy||!state.map||state.map.readonly)return;
 const id=state.selected,brush=activeTerrain()?.id||'path';
 if(!['path','pond'].includes(brush)){message('请选择步道或池塘笔刷后重算连接边');return;}
 if(state.map.authoring){message('洞穴源地图请使用岩层工具');return;}
 reconnectBusy=true;$('reconnect-terrain').disabled=true;
 try{
  if(!state.draftMap){const geometry=clone(state.value),revision=state.revision,key=draftKey();await authoring.stageMap(id,geometry,revision);await writeEditorDraft(key,null);await openDraftMap(id);}
  const context=await contentContext();
  const proposal=await api('content-preview',{plan:{operations:[{tool:'map.reconnect',target:id,args_json:JSON.stringify({brush})}]},context});
  reconnectReceipt=await applyContent(proposal.drafts);$('undo-reconnect').hidden=false;
  message('已重算本地图及相邻地图的连接边，加入同一内容草稿。');
 }catch(e){message(e.message);}finally{reconnectBusy=false;$('reconnect-terrain').disabled=false;}
};
$('undo-reconnect').onclick=async()=>{
 if(reconnectBusy||!reconnectReceipt)return;reconnectBusy=true;
 try{await undoContent(reconnectReceipt);reconnectReceipt=null;$('undo-reconnect').hidden=true;message('已撤销整组跨地图接边');}
 catch(e){message(e.message);}finally{reconnectBusy=false;}
};


$('edit-border').onclick=()=>{
 if(!state.map)return;
 if(state.value.source_document){caveBorderEditor({source:clone(state.value.source_document),apply:pattern=>{beginChange();state.value.source_document.border=pattern;render();message('洞穴边界已加入草稿；保存并构建后生效。');}});return;}
 borderEditor({value:state.value.border_pattern||(state.value.border_fill!==null?{width:1,height:1,blocks:[state.value.border_fill]}:state.map.border_default),image:state.image,brush:(Number($('elevation').value)<<12)|(Number($('collision').value)<<10)|(state.tile&1023),selection:state.pattern,native:state.map.border_default,apply:pattern=>{beginChange();state.value.border_pattern=pattern;render();message('边界图案已加入草稿，保存后在试玩中生效。');}});
};

$('new-script').onclick=()=>{
 const table=state.activity;
 const dialog=document.createElement('dialog'),form=document.createElement('form'),title=document.createElement('h2'),input=document.createElement('input'),note=document.createElement('p');dialog.id='new-script-dialog';title.textContent='新建结构脚本';input.required=true;input.pattern='[A-Za-z_][A-Za-z0-9_]{0,127}';input.setAttribute('aria-label','新脚本标签');input.placeholder='新脚本标签，如 Studio_GiftEevee';
 const cancel=document.createElement('button');cancel.type='button';cancel.textContent='取消';cancel.onclick=()=>dialog.close();const submit=document.createElement('button');submit.type='submit';submit.textContent='创建脚本草稿';const gift=monGiftFields({table,api,context:contentContext,change:active=>{submit.textContent=active?'生成赠送方案':'创建脚本草稿';}});form.append(title,input,gift.root,note,cancel,submit);
 form.onsubmit=async e=>{e.preventDefault();submit.disabled=true;try{const id=input.value.trim(),key='firered.studio.draft.v1.'+table+'.'+id;const d=await api('record?table='+table+'&id='+encodeURIComponent(id));if(d.revision!=='new'||d.script_targets?.[id]||localStorage.getItem(key))throw Error('此标签已存在或已有草稿');if(gift.isGift()){const proposal=await api('content-preview',{plan:{summary:'一次性赠送宝可梦',operations:gift.operations(id)},context:await contentContext()});assistant.review(proposal);dialog.close();return;}localStorage.setItem(key,JSON.stringify({revision:'new',value:{gap:null,runnable:true,studio_flow:true,stmts:{[id]:[['end',[]]]}}}));restoreAuthoredEntries();$('search').value=id;await load(state.entries.find(e=>e.id===id));dialog.close();}catch(error){note.textContent=error.message;}finally{submit.disabled=false;}};dialog.append(form);dialog.onclose=()=>dialog.remove();document.body.append(dialog);dialog.showModal();input.focus();
};

$('map-mounts').onclick=()=>{
 const dialog=document.createElement('dialog');dialog.setAttribute('aria-label','已挂载素材');const title=document.createElement('h2');title.textContent='已挂载素材';dialog.append(title);const list=document.createElement('div');dialog.append(list);const id=state.selected;
 const bundles=state.value.source_document?.custom_tilesets||state.value.custom_tilesets||[];
 if(!bundles.length){const p=document.createElement('p');p.textContent='当前地图没有自制素材挂载';list.append(p);}
 for(const bundle of bundles){const row=document.createElement('p'),label=document.createElement('span'),button=document.createElement('button');label.textContent=bundle.name+' · '+bundle.id+' ';button.textContent='卸载';button.setAttribute('aria-label','卸载 '+bundle.id);button.onclick=async()=>{button.disabled=true;try{const snapshot=JSON.stringify(state.value),context=await contentContext(),result=await api('content-preview',{plan:{operations:[{tool:'map.unmount',target:id,args_json:JSON.stringify({asset:bundle.id})}]},context});if(id!==state.selected||snapshot!==JSON.stringify(state.value))throw Error('地图草稿已改变，请重新打开挂载列表');const next=result.drafts.find(d=>d.table==='maps'&&d.id===id)?.value;if(!next)throw Error('卸载未返回地图草稿');beginChange();state.value=next;state.pattern=null;if(next.source_document)$('terrain-brush').value='cave:.';render();dialog.close();message('素材挂载已从地图草稿移除，可撤销；素材库中的原件仍保留。保存并构建后生效。');}catch(e){message(e.message);button.disabled=false;}};row.append(label,button);list.append(row);}
 const hint=document.createElement('p');hint.textContent='使用中的格子和图外边界会阻止卸载。先在地图中替换；洞穴可用“擦除自制素材”清理放置。';const close=document.createElement('button');close.textContent='关闭挂载列表';close.onclick=()=>dialog.close();dialog.append(hint,close);dialog.onclose=()=>dialog.remove();document.body.append(dialog);dialog.showModal();
};
$('switch-tileset').onclick=()=>{if(state.value?.source_document){message('洞穴源项目请使用地形素材笔刷');return;}const snapshot=JSON.stringify(state.value),id=state.selected;tilesetEditor({api,templates:state.catalog.maps.filter(m=>!m.custom),id,revision:state.revision,value:clone(state.value),image:state.image,border:state.map.border_default,apply:value=>{if(id!==state.selected||snapshot!==JSON.stringify(state.value))throw Error('地图草稿已改变，请重新打开素材切换');beginChange();state.value=value;state.pattern=null;state.tile=value.blocks[0]&1023;render();message('素材切换已加入草稿，可撤销；保存并构建后用于游戏。');}});};

$('edit-map-settings').onclick=()=>openMapContext('map',0).catch(e=>message(e.message));

$('remove-record').onclick=async()=>{try{const proposal=await api('content-preview',{plan:{summary:'删除 '+state.selected,operations:[{tool:'record.remove',target:state.activity+':'+state.selected,args_json:'{}'}],notes:[]},context:await contentContext()});assistant.review(proposal);}catch(e){message(e.message);}};

$('rename-text').onclick=()=>{
 const isText=state.activity==='texts',kind=isText?'文本':'脚本',target=isText?state.selected:state.activity+':'+state.selected;
 const old=state.selected,dialog=document.createElement('dialog'),form=document.createElement('form'),label=document.createElement('label'),input=document.createElement('input'),note=document.createElement('p'),submit=document.createElement('button'),cancel=document.createElement('button');
 input.required=true;input.pattern='[A-Za-z_][A-Za-z0-9_]{0,127}';input.value=old;input.setAttribute('aria-label','新'+kind+'标签');label.append('新'+kind+'标签',input);note.textContent=isText?'将同步更新关联脚本；预览后整组保存。':'将同步更新分支、调用脚本、NPC 和地图绑定；预览后整组保存。';note.setAttribute('role','status');submit.type='submit';submit.textContent='预览重命名';cancel.type='button';cancel.textContent='取消';cancel.onclick=()=>dialog.close();form.append(label,note,submit,cancel);dialog.append(form);document.body.append(dialog);dialog.onclose=()=>dialog.remove();
 form.onsubmit=async e=>{e.preventDefault();submit.disabled=true;try{const proposal=await api('content-preview',{plan:{summary:'重命名'+kind+'：'+old+' → '+input.value.trim(),operations:[{tool:isText?'text.rename':'script.rename',target,args_json:JSON.stringify({name:input.value.trim()})}],notes:[]},context:await contentContext()});assistant.review(proposal);dialog.close();}catch(error){note.textContent=error.message;}finally{submit.disabled=false;}};
 dialog.showModal();input.focus();input.select();
};

function movementFields(){
 const root=document.createElement('div'),note=document.createElement('p');note.textContent='按顺序执行；用剧情指令 applymovement 调用斜杠后的标签，再用 waitmovement 等待结束。地图专属序列优先于同名全局序列。';root.append(note);
 const edit=fn=>{beginChange();fn(state.value);renderForm();dirty();};
 const button=(text,fn,disabled=false)=>{const b=document.createElement('button');b.type='button';b.textContent=text;b.disabled=disabled;b.onclick=fn;return b;};
 (state.value||[]).forEach((action,i)=>{const row=document.createElement('div');row.className='fields';const select=document.createElement('select');select.setAttribute('aria-label',`动作 ${i+1}`);for(const v of new Set([action,...(state.choices.actions||[]).filter(v=>v!=='step_end')]))select.append(new Option(v,v));select.value=action;select.disabled=action==='step_end';select.onchange=()=>edit(v=>v[i]=select.value);row.append(select,button('上移',()=>edit(v=>[v[i-1],v[i]]=[v[i],v[i-1]]),i===0||action==='step_end'),button('下移',()=>edit(v=>[v[i],v[i+1]]=[v[i+1],v[i]]),i>=state.value.length-2),button('删除动作',()=>edit(v=>v.splice(i,1)),action==='step_end'));root.append(row);});
 root.append(button('添加动作',()=>edit(v=>v.splice(Math.max(0,v.length-1),0,'walk_down')),state.value?.length>=256));return root;
}
$('new-movement').onclick=()=>{
 const dialog=document.createElement('dialog'),form=document.createElement('form'),scope=document.createElement('select'),name=document.createElement('input'),note=document.createElement('p'),submit=document.createElement('button'),cancel=document.createElement('button');
 scope.setAttribute('aria-label','动作范围');scope.append(new Option('全局共享','common'));for(const m of state.catalog.maps)scope.append(new Option(m.id,m.id));name.setAttribute('aria-label','动作标签');name.placeholder='Studio_Movement_Welcome';name.required=true;name.pattern='[A-Za-z_][A-Za-z0-9_]{0,127}';submit.textContent='创建动作草稿';submit.type='submit';cancel.textContent='取消';cancel.type='button';cancel.onclick=()=>dialog.close();form.append(scope,name,note,submit,cancel);dialog.append(form);document.body.append(dialog);dialog.onclose=()=>dialog.remove();
 form.onsubmit=async e=>{e.preventDefault();submit.disabled=true;try{const id=scope.value+'/'+name.value.trim();if(state.entries.some(e=>e.id===id))throw Error('动作标签已存在');const data=await api('content?table=movements&id='+encodeURIComponent(id));if(data.revision!=='new')throw Error('动作标签已存在');localStorage.setItem('firered.studio.draft.v1.movements.'+id,JSON.stringify({value:['face_player','step_end'],revision:'new'}));restoreAuthoredEntries();$('search').value=id;await load(state.entries.find(e=>e.id===id));dialog.close();}catch(e){note.textContent=e.message;}finally{submit.disabled=false;}};dialog.showModal();name.focus();
};

$('copy-native-door').onclick=async()=>{try{
 if(!state.map)throw Error('请先打开地图');const p=currentPattern();
 if(p.width!==1||![1,2].includes(p.height)||p.cells.some(c=>c===null))throw Error('请选择1×1的门格，或1×2完整门框（下格为门）');
 const attributes=(Number($('collision').value)<<10)|(Number($('elevation').value)<<12),blocks=p.cells.map(v=>p.fromMap?v:(v&1023)|attributes),id='door_'+Date.now().toString(36);
 const args={map:state.selected,block:blocks.at(-1),...(p.height===2?{above:blocks[0]}:{})};
 assistant.review(await api('content-preview',{plan:{summary:'复制独立门及三帧开门素材',operations:[{tool:'assets.copy-door',target:id,args_json:JSON.stringify(args)}],notes:['关闭门与开门帧保留颜色，原地图不变。精修后挂载closed预制件，并配置入口事件。']},context:await contentContext()}));
}catch(e){message(e.message);}};

$('copy-native-metatile').onclick=async()=>{try{
 if(!state.map)throw Error('请先打开地图');
 const map=state.value.tileset_map||state.map.template_map||state.selected;
 const selection=currentPattern(),attributes=(Number($('collision').value)<<10)|(Number($('elevation').value)<<12);
 const blocks=selection.cells.map(v=>v===null?null:selection.fromMap?v:(v&1023)|attributes);
 const id='metatile_'+Date.now().toString(36);
 const plan={summary:'复制当前选区为独立像素预制件',operations:[{tool:'assets.copy-pattern',target:id,args_json:JSON.stringify({map,width:selection.width,height:selection.height,blocks})}],notes:['保留两层、翻转、行为及每格碰撞和高度；原地图不变。']};
 assistant.review(await api('content-preview',{plan,context:await contentContext()}));
}catch(e){message(e.message);}};

$('new-menu').onclick=()=>{
 const dialog=document.createElement('dialog'),form=document.createElement('form'),heading=document.createElement('h2');heading.textContent='新建多选菜单';form.append(heading);
 const add=(label,value,multiline=false)=>{const wrap=document.createElement('label'),input=document.createElement(multiline?'textarea':'input');wrap.textContent=label;input.setAttribute('aria-label',label);input.value=value;input.required=true;wrap.append(input);form.append(wrap);return input;};
 const id=add('菜单编号',String(Math.max(64,...state.entries.map(e=>Number(e.id)))+1)),name=add('菜单标识','MULTICHOICE_CUSTOM'),items=add('选项（每行一项）','Talk\nShop\nLeave',true),note=document.createElement('p'),submit=document.createElement('button'),cancel=document.createElement('button');note.textContent='结果从 0 开始编号，按 B 取消返回 127。保存后选项数量固定；请在剧情中处理各分支。';submit.type='submit';submit.textContent='创建菜单草稿';cancel.type='button';cancel.textContent='取消';cancel.onclick=()=>dialog.close();form.append(note,submit,cancel);
 form.onsubmit=async e=>{e.preventDefault();submit.disabled=true;try{const target=id.value.trim(),key='firered.studio.draft.v1.menus.'+target;if(localStorage.getItem(key))throw Error('此编号已有草稿');const result=await api('content-preview',{plan:{operations:[{tool:'menu.create',target,args_json:JSON.stringify({name:name.value.trim(),items:items.value.split('\n')})}]}});const d=result.drafts[0];localStorage.setItem(key,JSON.stringify({revision:d.revision,value:d.value}));restoreAuthoredEntries();$('search').value='';await load(state.entries.find(e=>e.id===target));dialog.close();}catch(error){note.textContent=error.message;}finally{submit.disabled=false;}};dialog.append(form);dialog.onclose=()=>dialog.remove();document.body.append(dialog);dialog.showModal();
};

$('new-mail').onclick=()=>{
 const dialog=document.createElement('dialog'),form=document.createElement('form'),title=document.createElement('h2');title.textContent='新建邮件模板';form.append(title);
 const field=(label,input)=>{const wrap=document.createElement('label');wrap.textContent=label;input.setAttribute('aria-label',label);wrap.append(input);form.append(wrap);return input;};
 const id=field('邮件模板编号',document.createElement('input'));id.type='number';id.min=1;id.max=254;id.value=String(Math.max(0,...state.entries.map(e=>Number(e.id)))+1);
 const words=field('邮件正文（每行一段，共九段）',document.createElement('textarea'));words.value=Array(9).fill('').join('\n');
 const note=document.createElement('p'),submit=document.createElement('button'),cancel=document.createElement('button');note.textContent='九段正文按每行两段排列，最后一行一段。';submit.textContent='创建邮件草稿';cancel.type='button';cancel.textContent='取消';cancel.onclick=()=>dialog.close();form.append(note,submit,cancel);
 form.onsubmit=async e=>{e.preventDefault();try{const target=id.value,key='firered.studio.draft.v1.trade-mail.'+target;if(localStorage.getItem(key))throw Error('此编号已有草稿');const proposal=await api('content-preview',{plan:{operations:[{tool:'mail.create',target,args_json:JSON.stringify({words:words.value.split('\n')})}]}});const d=proposal.drafts[0];localStorage.setItem(key,JSON.stringify({value:d.value,revision:d.revision}));restoreAuthoredEntries();$('search').value='';await load(state.entries.find(e=>e.id===target));dialog.close();}catch(error){note.textContent=error.message;}};
 dialog.append(form);dialog.onclose=()=>dialog.remove();document.body.append(dialog);dialog.showModal();
};
