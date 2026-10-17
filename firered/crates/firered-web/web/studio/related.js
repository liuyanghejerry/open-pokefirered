import {readEditorDraft,writeEditorDraft,recordHistory} from './project-draft.js';
// Context editors share the same record API and draft keys as the module pages.
export function relatedEditor(record,api,onSaved){
 const box=document.createElement('details');box.className='related-editor';box.open=record.table!=='scripts';
 const title=document.createElement('summary');title.textContent=record.label;box.append(title);
 const draftKey=`firered.studio.draft.v1.${record.table}.${record.id}`;
 let value=structuredClone(record.value),history=[],redo=[],blocked=false,pending=0,saving=false;
 const status=document.createElement('p');status.className='hint';
 const controls=document.createElement('div'),save=document.createElement('button'),undo=document.createElement('button');save.textContent='保存'+record.label.split(' · ')[0];undo.textContent='撤销关联修改';controls.append(save,undo);
 const fields=document.createElement('div');
 const at=path=>path.reduce((v,k)=>v[k],value);
 function persist(){
  pending++;save.disabled=true;
  return writeEditorDraft(draftKey,{value,revision:record.revision,history:{undo:history,redo}}).then(()=>{status.textContent='关联内容未保存 · 草稿留在本机';}).catch(e=>{blocked=true;status.textContent='草稿未持久化，请导出备份：'+e.message;}).finally(()=>{pending--;save.disabled=blocked||saving||pending>0;});
 }
 const locked=new Set(['name','id','local_id','graphics_id','movement_type','script','flag','trainer_type','gap','runnable']);
 function field(node,path){
  const group=document.createElement('div');group.className='fields';
  if(node!==null&&typeof node==='object'){
   const metadata=document.createElement('details'),metadataTitle=document.createElement('summary');metadataTitle.textContent='标识与脚本绑定';metadata.style.gridColumn='1 / -1';metadata.append(metadataTitle);let metadataCount=0;
   for(const [key,child] of Object.entries(node)){
    if(record.table==='events'&&locked.has(key)){metadata.append(field(child,[...path,key]));metadataCount++;continue;}
    if(child!==null&&typeof child==='object'){const section=document.createElement('details');section.style.gridColumn='1 / -1';section.open=path.length<2;const header=document.createElement('summary');header.textContent=key;section.append(header,field(child,[...path,key]));group.append(section);}
    else group.append(field(child,[...path,key]));
   }if(metadataCount)group.append(metadata);return group;
  }
  const label=document.createElement('label');label.className='field';if(typeof node!=='number'&&typeof node!=='boolean')label.style.gridColumn='1 / -1';const text=document.createElement('span');text.textContent=({text:'备用文本（脚本对话见下方关联内容）',x:'X 坐标',y:'Y 坐标',height:'身高',weight:'体重',desc:'图鉴说明',category:'分类'}[path.at(-1)])||path.at(-1)||'对话内容';
  const input=document.createElement(typeof node==='string'&&(node.length>60||!path.length)?'textarea':'input');
  if(typeof node==='boolean'){input.type='checkbox';input.checked=node;}else{if(typeof node==='number')input.type='number';input.value=node??'null';}
  input.disabled=node===null||locked.has(path.at(-1))||(record.table==='scripts'&&path.includes('stmts')&&path.at(-1)==='0'&&path.length===4);
  input.onchange=()=>{const next=typeof node==='boolean'?input.checked:typeof node==='number'?Number(input.value):input.value;if(typeof node==='number'&&(!Number.isInteger(next)||input.value==='')){input.value=at(path);return;}history.push(structuredClone(value));history=history.slice(-60);redo=[];if(path.length)at(path.slice(0,-1))[path.at(-1)]=next;else value=next;persist();};
  label.append(text,input);return label;
 }
 const render=()=>fields.replaceChildren(field(at(record.path||[]),record.path||[]));
 undo.onclick=()=>{if(history.length){value=history.pop();persist();render();}};
 save.onclick=async()=>{
  if(saving||blocked||pending)return;saving=true;save.disabled=true;
  const submitted=structuredClone(value),previousRevision=record.revision;let committed=false;
  try{
   const before=await readEditorDraft(draftKey,{checkVersion:true});
   const result=await api('save-record',{table:record.table,id:record.id,value:submitted,revision:previousRevision});committed=true;
   const after=await readEditorDraft(draftKey,{checkVersion:true});
   if(JSON.stringify(value)!==JSON.stringify(submitted)||JSON.stringify(before)!==JSON.stringify(after)){
    status.textContent='提交的关联内容已保存；新草稿已保留，请导出并重新载入核对';return;
   }
   await writeEditorDraft(draftKey,null);
   record.revision=result.revision;record.value=submitted;history=[];redo=[];
   status.textContent='关联内容已保存';await onSaved?.(record,previousRevision);
  }catch(e){status.textContent=(committed?'提交的关联内容已保存；本机恢复未完成，请导出并重新载入核对：':'')+e.message;}
  finally{saving=false;save.disabled=blocked||pending>0;}
 };
 const backup=document.createElement('button');backup.textContent='导出关联草稿';backup.onclick=()=>{
  const a=document.createElement('a');a.href=URL.createObjectURL(new Blob([JSON.stringify({activity:record.table,id:record.id,value,revision:record.revision,history:{undo:history,redo}},null,2)],{type:'application/json'}));a.download=record.table+'-'+record.id+'-draft.json';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);
 };controls.append(backup);
 box.append(status,fields,controls);box.inert=true;
 readEditorDraft(draftKey).then(draft=>{
  if(draft?.revision===record.revision){value=draft.value;const h=recordHistory(draft);history=h.undo;redo=h.redo;}
  else if(draft){blocked=true;status.textContent='旧草稿版本冲突，原稿保留在本机；当前显示源文件，重新载入处理前不可修改。';}
  render();fields.inert=undo.disabled=blocked;save.disabled=blocked;
 }).catch(e=>{blocked=true;status.textContent='无法读取草稿，原数据已保留：'+e.message;save.disabled=undo.disabled=true;}).finally(()=>{box.inert=false;});return box;
}
