// Progression lives beside species stats, with independent recoverable drafts.
export function growthEditor(record,api,onSaved,{saveDraft}={}){
 const copy=v=>structuredClone(v), box=document.createElement('details');box.className='related-editor growth-editor';box.open=true;
 const title=document.createElement('summary');title.textContent='成长、招式与进化';box.append(title);
 const status=document.createElement('p'),fields=document.createElement('div'),controls=document.createElement('div');
 const key='firered.studio.draft.v1.growth.'+record.id;
 box.rebasePending=records=>{const d=records.find(d=>d.table==='growth'&&d.id===record.id&&d.previous_revision===record.revision);if(d)record.revision=d.revision;};
 box.rebaseSaved=records=>{const d=records.find(d=>d.table==='growth'&&d.id===record.id);if(d)record.revision=d.revision;};
 let value=copy(record.value),history=[],busy=false;
 try{const draft=JSON.parse(localStorage.getItem(key)||'null');if(draft?.revision===record.revision)value=draft.value;else if(draft)status.textContent='成长草稿版本冲突，旧草稿仍保留；当前显示源数据。';}catch{}
 if(!Object.hasOwn(value,'tutors'))value.tutors=copy(record.value.tutors||[]);
 if(!Object.hasOwn(value,'egg_moves'))value.egg_moves=copy(record.value.egg_moves||[]);
 const button=(name,fn)=>{const b=document.createElement('button');b.type='button';b.textContent=name;b.onclick=fn;return b;};
 const persist=()=>{localStorage.setItem(key,JSON.stringify({value,revision:record.revision}));status.textContent='成长草稿未保存';};
 const edit=fn=>{history.push(copy(value));fn();persist();};
 const label=(name,input)=>{const l=document.createElement('label');l.className='field';const t=document.createElement('span');t.textContent=name;input.setAttribute('aria-label',name);l.append(t,input);return l;};
 const select=(name,current,options,set)=>{const s=document.createElement('select');s.replaceChildren(...[...new Set([current,...options])].map(v=>new Option(v,v)));s.value=current;s.onchange=()=>edit(()=>set(s.value));return label(name,s);};
 const input=(name,current,type,set)=>{const i=document.createElement('input');i.type=type;i.value=current;if(type==='number'){i.min=1;i.max=100;i.step=1;}i.onchange=()=>{if(type==='number'&&(!i.value||!Number.isInteger(Number(i.value))))return;edit(()=>set(type==='number'?Number(i.value):i.value));};return label(name,i);};
 const section=name=>{const d=document.createElement('fieldset'),l=document.createElement('legend');l.textContent=name;d.append(l);fields.append(d);return d;};
 function render(){
  fields.replaceChildren();fields.append(select('经验曲线',value.rate,record.choices.rate,v=>value.rate=v));
  const moves=section('等级招式');
  value.learnset.forEach((r,i)=>{const row=document.createElement('div');row.className='fields';
   row.append(input('学习等级 '+(i+1),r.level,'number',v=>r.level=v),select('学习招式 '+(i+1),r.move,record.choices.move,v=>r.move=v),button('删除等级招式 '+(i+1),()=>{edit(()=>value.learnset.splice(i,1));render();}));moves.append(row);
  });
  moves.append(button('添加等级招式',()=>{edit(()=>value.learnset.push({level:value.learnset.at(-1)?.level||1,move:'TACKLE'}));render();}),
   button('按等级排序',()=>{edit(()=>value.learnset.sort((a,b)=>a.level-b.level));render();}));
  const eggs=section('遗传招式'),eggHint=document.createElement('p');eggHint.textContent='子代可从父亲继承的招式池；清空列表表示不通过此规则遗传。';eggs.append(eggHint);
  value.egg_moves.forEach((move,i)=>{const row=document.createElement('div');row.className='fields';row.append(select('遗传招式 '+(i+1),move,record.choices.move.filter(m=>m!=='NONE'&&!value.egg_moves.includes(m)),v=>value.egg_moves[i]=v),button('删除遗传招式 '+(i+1),()=>{edit(()=>value.egg_moves.splice(i,1));render();}));eggs.append(row);});
  const addEgg=button('添加遗传招式',()=>{const move=record.choices.move.find(m=>m!=='NONE'&&!value.egg_moves.includes(m));if(move){edit(()=>value.egg_moves.push(move));render();}});addEgg.disabled=value.egg_moves.length>=512||!record.choices.move.some(m=>m!=='NONE'&&!value.egg_moves.includes(m));eggs.append(addEgg);
  const evolutions=section('进化分支');
  value.evolutions.forEach((r,i)=>{const row=document.createElement('div');row.className='fields';
   const category=k=>['EVO_ITEM','EVO_TRADE_ITEM'].includes(k)?'item':k.startsWith('EVO_LEVEL')?'level':k==='EVO_BEAUTY'?'beauty':'none';
   row.append(select('进化条件 '+(i+1),r.kind,record.choices.kind,v=>{if(category(v)!==category(r.kind))r.param=category(v)==='item'?'':category(v)==='level'?'20':'0';r.kind=v;render();}));
   if(category(r.kind)==='item'&&record.choices.item){
    const choice=document.createElement('select');choice.append(new Option('请选择道具',''));
    for(const [id,name] of Object.entries(record.choices.item))choice.append(new Option(name+' · '+id,id));
    if(r.param&&!Object.hasOwn(record.choices.item,r.param))choice.append(new Option(r.param+' · 未列入当前道具表',r.param));
    choice.value=r.param;choice.onchange=()=>{edit(()=>r.param=choice.value);render();};row.append(label('进化道具 '+(i+1),choice));
    const preview=document.createElement('div');preview.className='evolution-item-preview';
    const show=button('查看进化道具 '+(i+1),async()=>{show.disabled=true;const id=r.param;
     try{const d=await api('record?table=items&id='+encodeURIComponent(id.replace(/^ITEM_/,'')));if(!preview.isConnected||r.param!==id)return;preview.replaceChildren();
      for(const card of d.resources?.cards||[]){if(!card.image)continue;const img=document.createElement('img');img.src=card.image;img.alt='进化道具图标 '+(d.value?.display||id);img.style.width='72px';img.style.imageRendering='pixelated';preview.append(img);}
      const description=document.createElement('p');description.textContent=d.value?.description||'无道具说明';preview.append(description);
     }catch(e){preview.textContent=e.message;}finally{show.disabled=false;}});show.disabled=!r.param;show.style.alignSelf='start';row.append(show,preview);
   }else{const kind=category(r.kind),field=input('进化参数 '+(i+1),r.param,kind==='level'||kind==='beauty'?'number':'text',v=>r.param=String(v));const control=field.querySelector('input');if(kind==='beauty'){control.min=0;control.max=255;}if(kind==='none')control.readOnly=true;row.append(field);}
   row.append(select('进化目标 '+(i+1),r.to,record.choices.to.filter(n=>n!==record.id),v=>r.to=v),button('删除进化分支 '+(i+1),()=>{edit(()=>value.evolutions.splice(i,1));render();}));evolutions.append(row);
  });
  evolutions.append(button('添加进化分支',()=>{edit(()=>value.evolutions.push({kind:'EVO_LEVEL',param:'20',to:record.choices.to.find(n=>n!==record.id&&n!=='NONE')}));render();}));
  const machines=section('技能机兼容性');machines.className='fields';
  for(let n=1;n<=58;n++){const i=document.createElement('input');i.type='checkbox';i.checked=value.machines.includes(n);
   i.onchange=()=>edit(()=>{value.machines=i.checked?[...value.machines,n].sort((a,b)=>a-b):value.machines.filter(v=>v!==n);});
   machines.append(label(n<=50?'TM'+String(n).padStart(2,'0'):'HM'+String(n-50).padStart(2,'0'),i));
  }
  const tutors=section('定点教学兼容性');tutors.className='fields';
  for(const [id,move] of Object.entries(record.choices.tutor||{})){const n=Number(id),i=document.createElement('input');i.type='checkbox';i.checked=value.tutors.includes(n);i.onchange=()=>edit(()=>{value.tutors=i.checked?[...value.tutors,n].sort((a,b)=>a-b):value.tutors.filter(v=>v!==n);});tutors.append(label('教学 '+id+' · '+move,i));}
  fields.inert=busy;
 }
 const undo=button('撤销成长修改',()=>{if(history.length){value=history.pop();persist();render();}});
 const save=button(saveDraft?'保存宝可梦及成长数据':'保存成长数据',async()=>{
  if(busy)return;busy=true;fields.inert=true;save.disabled=true;undo.disabled=true;
  const sent=copy(value);
  try{if(saveDraft){await saveDraft(sent);return;}const result=await api('save-record',{table:'growth',id:record.id,value:sent,revision:record.revision});
   record.revision=result.revision;record.value=sent;history=[];localStorage.removeItem(key);status.textContent='成长数据已保存';await onSaved?.();
  }catch(e){status.textContent=e.message;}finally{busy=false;fields.inert=false;save.disabled=false;undo.disabled=false;}
 });
 controls.append(save,undo);box.append(status,fields,controls);render();return box;
}
