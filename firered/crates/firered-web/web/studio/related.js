// Context editors share the same record API and draft keys as the module pages.
export function relatedEditor(record,api,onSaved){
 const box=document.createElement('details');box.className='related-editor';box.open=record.table!=='scripts';
 const title=document.createElement('summary');title.textContent=record.label;box.append(title);
 const draftKey=`firered.studio.draft.v1.${record.table}.${record.id}`;
 let value=structuredClone(record.value),history=[];
 const status=document.createElement('p');status.className='hint';
 try{const draft=JSON.parse(localStorage.getItem(draftKey)||'null');if(draft?.revision===record.revision)value=draft.value;else if(draft)status.textContent='旧草稿版本冲突，保留在本机；当前显示源文件。';}catch{}
 const controls=document.createElement('div'),save=document.createElement('button'),undo=document.createElement('button');save.textContent='保存'+record.label.split(' · ')[0];undo.textContent='撤销关联修改';controls.append(save,undo);
 const fields=document.createElement('div');
 const at=path=>path.reduce((v,k)=>v[k],value);
 function persist(){localStorage.setItem(draftKey,JSON.stringify({value,revision:record.revision}));status.textContent='关联内容未保存 · 草稿留在本机';}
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
  input.onchange=()=>{const next=typeof node==='boolean'?input.checked:typeof node==='number'?Number(input.value):input.value;if(typeof node==='number'&&(!Number.isInteger(next)||input.value==='')){input.value=at(path);return;}history.push(structuredClone(value));if(path.length)at(path.slice(0,-1))[path.at(-1)]=next;else value=next;persist();};
  label.append(text,input);return label;
 }
 const render=()=>fields.replaceChildren(field(at(record.path||[]),record.path||[]));
 undo.onclick=()=>{if(history.length){value=history.pop();persist();render();}};
 save.onclick=async()=>{save.disabled=true;try{
  const previousRevision=record.revision;
  const result=await api('save-record',{table:record.table,id:record.id,value,revision:record.revision});
  record.revision=result.revision;record.value=structuredClone(value);history=[];localStorage.removeItem(draftKey);status.textContent='关联内容已保存';await onSaved?.(record,previousRevision);
 }catch(e){status.textContent=e.message;}finally{save.disabled=false;}};
 box.append(status,fields,controls);render();return box;
}
