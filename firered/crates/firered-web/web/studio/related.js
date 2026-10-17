import {recordIdentity} from './record-identity.js';
import {battlePreview} from './battle-preview.js';
import {musicPreview,stopAudio,audioPlayer} from './audio-tools.js';
import {scriptFlow,mapBindingsEditor} from './script-flow.js';
import {choiceEditor} from './choice-editor.js';
// Context editors share the same record API and draft keys as the module pages.
export function relatedEditor(record,api,onSaved,onWorkspaceSave,onResource,{showResources=true,onDraft}={}){
 const box=document.createElement('details');box.className='related-editor'+(record.table==='dex'?' dex-editor':'');box.open=!['scripts','map-scripts','trigger-scripts'].includes(record.table);
 const title=document.createElement('summary');title.textContent=record.label;box.append(title);
 const draftKey=`firered.studio.draft.v1.${record.table}.${recordIdentity(record.table,record.value,record.id)}`;
 box.rebasePending=records=>{const identity=recordIdentity(record.table,record.value,record.id);const d=records.find(d=>d.table===record.table&&(d.id===record.id||d.id===identity)&&d.previous_revision===record.revision);if(d)record.revision=d.revision;};
 box.rebaseSaved=records=>{const identity=recordIdentity(record.table,record.value,record.id);const saved=records.find(d=>d.table===record.table&&(d.id===record.id||d.id===identity));if(saved)record.revision=saved.revision;};
 const legacyKey=`firered.studio.draft.v1.${record.table}.${record.id}`;if(legacyKey!==draftKey&&!localStorage.getItem(draftKey)&&localStorage.getItem(legacyKey)){localStorage.setItem(draftKey,localStorage.getItem(legacyKey));localStorage.removeItem(legacyKey);}
 let value=structuredClone(record.value),history=[],removedEvent=false;
 const selectedPath=[...(record.path||[])],selected=selectedPath.reduce((v,k)=>v?.[k],record.value);
 const status=document.createElement('p');status.className='hint';
 try{const draft=JSON.parse(localStorage.getItem(draftKey)||'null');if(draft?.revision===record.revision){value=draft.value;}else if(draft)status.textContent='旧草稿版本冲突，保留在本机；当前显示源文件。';}catch{}
 if(record.table==='events'&&selectedPath.length===2&&value[selectedPath[0]]?.length<record.value[selectedPath[0]]?.length){
  const index=value[selectedPath[0]].findIndex(event=>selectedPath[0]==='objects'?event.local_id===selected?.local_id:JSON.stringify(event)===JSON.stringify(selected));
  if(index<0)removedEvent=true;else{selectedPath[1]=index;record.path=selectedPath;}
 }
 const controls=document.createElement('div'),save=document.createElement('button'),undo=document.createElement('button');save.textContent=record.requires_workspace?'保存全部草稿':'保存'+record.label.split(' · ')[0];undo.textContent='撤销关联修改';controls.append(save,undo);
 const fields=document.createElement('div');
 const preview=document.createElement('section');preview.className='related-resources';let resources=structuredClone(record.resources||{cards:[]}),previewEpoch=0;
 function drawResources(){
  if(!showResources)return;
  stopAudio(preview);preview.replaceChildren();const cards=resources.cards||[];if(!cards.length&&!resources.note&&!resources.sounds?.length)return;
  const title=document.createElement('h3');title.textContent='资源预览';preview.append(title);
  if(resources.note){const note=document.createElement('p');note.className='hint';note.textContent=resources.note;preview.append(note);}
  const gallery=document.createElement('div');gallery.className='resource-cards';
  for(const asset of cards){const figure=document.createElement('figure'),img=document.createElement('img'),caption=document.createElement('figcaption');img.src=asset.image;img.alt=asset.label;img.width=asset.width*2;img.height=asset.height*2;caption.textContent=asset.label;figure.append(img,caption);
   if(onResource){const edit=document.createElement('button');edit.type='button';edit.textContent=asset.edit_target?'编辑像素素材':'复制到像素编辑器';edit.setAttribute('aria-label',edit.textContent+' · '+asset.label);edit.onclick=()=>onResource(asset).catch(e=>{status.textContent=e.message;});figure.append(edit);if(asset.record_target){const open=document.createElement('button');open.type='button';open.textContent='打开内容记录';open.onclick=()=>onResource({open_target:asset.record_target}).catch(e=>{status.textContent=e.message;});figure.append(open);}}
   gallery.append(figure);
  }preview.append(gallery);for(const sound of resources.sounds||[])preview.append(audioPlayer(sound));
 }
 function snapshot(){const drafts=[];for(const key of Object.keys(localStorage)){if(key.endsWith('.conflict'))continue;try{if(key.startsWith('firered.studio.draft.v1.')){const rest=key.slice('firered.studio.draft.v1.'.length),dot=rest.indexOf('.');drafts.push({table:rest.slice(0,dot),id:rest.slice(dot+1),...JSON.parse(localStorage.getItem(key))});}else if(key.startsWith('firered.studio.pixel.v1.'))drafts.push({table:'assets',id:key.slice('firered.studio.pixel.v1.'.length),...JSON.parse(localStorage.getItem(key))});}catch{}}return {drafts};}
 async function refreshResources(){if(!showResources||!['events','trainers','species','items','trades','encounters','moves'].includes(record.table))return;const epoch=++previewEpoch;try{const next=await api('linked-resources',{table:record.table,id:record.id,value:structuredClone(value),revision:record.revision,context:snapshot()});if(epoch!==previewEpoch||!box.isConnected)return;resources=next;drawResources();}catch(error){if(epoch===previewEpoch&&box.isConnected)status.textContent='资源预览：'+error.message;}}

 const at=path=>path.reduce((v,k)=>v[k],value);
 function persist(){localStorage.setItem(draftKey,JSON.stringify({value,revision:record.revision}));status.textContent='关联内容未保存 · 草稿留在本机';refreshResources();if(onDraft)Promise.resolve(onDraft({...record,value:structuredClone(value),removedEvent})).catch(e=>{if(box.isConnected)status.textContent='草稿预览：'+e.message;});}
 const eventScript=path=>record.table==='events'&&path.at(-1)==='script'&&['bg_events','coord_events'].includes(path[0])&&['sign','studio_sign','trigger','studio_trigger'].includes(at(path.slice(0,-1))?.type);
 const locked=new Set(['name','id','local_id','object_id','graphics_id','movement_type','script','flag','trainer_type','gap','runnable']);
 function field(node,path){
  const group=document.createElement('div');group.className='fields';
  if(node!==null&&typeof node==='object'){
   const metadata=document.createElement('details'),metadataTitle=document.createElement('summary');metadataTitle.textContent='标识与脚本绑定';metadata.style.gridColumn='1 / -1';metadata.append(metadataTitle);let metadataCount=0;
   for(const [key,child] of Object.entries(node)){
    if(key.startsWith('_studio_'))continue;
    if(record.table==='events'&&locked.has(key)&&!['graphics_id','movement_type'].includes(key)&&!(path[0]==='objects'&&key==='flag')&&!eventScript([...path,key])){metadata.append(field(child,[...path,key]));metadataCount++;continue;}
    if(child!==null&&typeof child==='object'){const section=document.createElement('details');section.style.gridColumn='1 / -1';section.open=path.length<2;const header=document.createElement('summary');header.textContent=key;section.append(header,field(child,[...path,key]));group.append(section);}
    else group.append(field(child,[...path,key]));
   }if(metadataCount)group.append(metadata);return group;
  }
  const label=document.createElement('label');label.className='field';if(typeof node!=='number'&&typeof node!=='boolean')label.style.gridColumn='1 / -1';const text=document.createElement('span');text.textContent=({map_type:'地图类型',battle_scene:'战斗背景',music:'背景音乐',allow_running:'允许跑步',allow_cycling:'允许骑车',item:'道具',quantity:'道具数量',underfoot:'必须站在该格拾取',flag:'隐藏标记（0 表示始终出现）',script:'执行脚本',var:'触发变量',var_value:'触发变量值',graphics_id:'角色外观',movement_type:'移动 / 朝向',movement_range_x:'横向活动范围（格）',movement_range_y:'纵向活动范围（格）',text:'备用文本（脚本对话见下方关联内容）',x:'X 坐标',y:'Y 坐标',height:'身高',weight:'体重',desc:'图鉴说明',category:'分类'}[path.at(-1)])||path.at(-1)||(record.table==='ability-text'?'特性说明':'对话内容');
  const options=record.choices?.[record.table==='events'&&path.at(-1)==='script'&&['bg_events','coord_events'].includes(path[0])?'event_script':path.at(-1)];
  const input=document.createElement(options?'select':typeof node==='string'&&(node.length>60||!path.length)?'textarea':'input');
  if(options)input.replaceChildren(...[...new Set([node,...options])].map(v=>new Option(path.at(-1)==='graphics_id'?(record.choices.graphics_labels?.[v]||v):path.at(-1)==='movement_type'?(record.choices.movement_labels?.[v]||v):v,v)));
  if(typeof node==='boolean'){input.type='checkbox';input.checked=node;}else{if(typeof node==='number')input.type='number';input.value=node??'null';}
  input.disabled=path.includes('retired_hidden_flags')||node===null||(record.table==='events'&&path.at(-1)==='type')||(locked.has(path.at(-1))&&!(record.table==='events'&&(['graphics_id','movement_type'].includes(path.at(-1))||(path[0]==='objects'&&path.at(-1)==='flag')||eventScript(path))))||(['scripts','map-scripts','trigger-scripts'].includes(record.table)&&path.includes('stmts')&&path.at(-1)==='0'&&path.length===4);
  input.onchange=()=>{const next=typeof node==='boolean'?input.checked:typeof node==='number'?Number(input.value):input.value;if(typeof node==='number'&&(!Number.isInteger(next)||input.value==='')){input.value=at(path);return;}history.push(structuredClone(value));if(path.length)at(path.slice(0,-1))[path.at(-1)]=next;else value=next;if(eventScript(path))at(path.slice(0,-1)).type=path[0]==='bg_events'?'studio_sign':'studio_trigger';persist();if(record.table==='map-settings'&&['music','battle_scene','map_type'].includes(path.at(-1)))render();};
  input.dataset.fieldPath=JSON.stringify(path);input.setAttribute('aria-label',text.textContent);label.append(text,input);return label;
 }
 const remove=document.createElement('button');remove.textContent=selectedPath[0]==='objects'?'删除此 NPC':'删除此事件';
 if(record.table==='events'&&selectedPath.length===2&&((selectedPath[0]==='objects'&&selected?.local_id)||({'bg_events':['sign','studio_sign','hidden_item'],'coord_events':['trigger','studio_trigger']}[selectedPath[0]]||[]).includes(selected?.type))){
  controls.append(remove);
  remove.onclick=async()=>{remove.disabled=true;try{
   const proposal=await api('content-preview',{plan:{operations:[{tool:selectedPath[0]==='objects'?'npc.remove':'event.remove',target:record.id,args_json:JSON.stringify(selectedPath[0]==='objects'?{local_id:selected.local_id}:{group:selectedPath[0],index:Number(selectedPath[1])})}]},context:{...snapshot(),table:record.table,id:record.id,value,revision:record.revision}});
   history.push(structuredClone(value));value=proposal.drafts.find(d=>d.table==='events'&&d.id===record.id).value;removedEvent=true;persist();render();
  }catch(e){status.textContent=e.message;remove.disabled=false;}};
 }
 const render=()=>{
  stopAudio(fields);
  remove.disabled=removedEvent;
  if(removedEvent){fields.textContent='此事件已从草稿移除。保存后生效；可以撤销。关联脚本和对话保留。';return;}
  const editor=record.table==='scripts'&&!(record.path||[]).length?choiceEditor(record.id,value,next=>{history.push(structuredClone(value));value=next;persist();render();}):null;
  const flow=['scripts','map-scripts','trigger-scripts'].includes(record.table)&&!selectedPath.length?scriptFlow({id:record.id,value,targets:record.script_targets,commands:record.script_commands,operands:record.script_operands,movements:record.movement_targets,change:next=>{history.push(structuredClone(value));value=next;persist();render();},open:async(table,id)=>{try{const data=await api('record?table='+encodeURIComponent(table)+'&id='+encodeURIComponent(id));box.append(relatedEditor({...data,table,id,label:'关联脚本 · '+id,path:[]},api));}catch(e){status.textContent=e.message;}}}):null;
  const bindings=record.table==='map-bindings'?mapBindingsEditor(value,record.choices,next=>{history.push(structuredClone(value));value=next;persist();}):null;
  fields.replaceChildren(...(bindings?[bindings]:flow?(editor?[editor,flow]:[flow]):[editor||field(at(selectedPath),selectedPath)]));
  if(record.table==='map-settings')fields.prepend(musicPreview(value.music),battlePreview(value,record.resources));
 };
 undo.onclick=()=>{if(history.length){value=history.pop();removedEvent=false;persist();render();}};
 save.onclick=async()=>{save.disabled=true;fields.inert=true;controls.inert=true;const sent=structuredClone(value);try{
  if(record.requires_workspace&&onWorkspaceSave){const result=await onWorkspaceSave();if(result?.saved?.some(d=>d.table===record.table&&d.id===record.id))status.textContent='工作区关联草稿已整组保存';return;}
  const previousRevision=record.revision;
  const result=await api('save-record',{table:record.table,id:record.id,value:sent,revision:record.revision});
  record.revision=result.revision;record.value=sent;history=[];localStorage.removeItem(draftKey);status.textContent='关联内容已保存';record.removedEvent=removedEvent;await onSaved?.(record,previousRevision);
 }catch(e){status.textContent=e.message;}finally{save.disabled=false;fields.inert=false;controls.inert=false;}};
 box.append(status,preview,fields,controls);drawResources();render();return box;
}
