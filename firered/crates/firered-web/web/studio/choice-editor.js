// Structured editing of existing authored choices; emit the same validated template.
export function choiceEditor(name,value,change){
 const conditional=conditionEditor(name,value,change);if(conditional)return conditional;
 const root=value?.stmts?.[name],yes=value?.stmts?.[name+'_Yes'],no=value?.stmts?.[name+'_No'];
 if(root?.[2]?.[1]?.[1]!=='MSGBOX_YESNO'||!yes||!no)return null;
 let current=structuredClone(value);const host=document.createElement('div');
 const field=(label,control)=>{const l=document.createElement('label');l.textContent=label;control.setAttribute('aria-label',label);l.append(control);return l;};
 const emit=()=>change(structuredClone(current));
 const text=(label,value,set,type='text')=>{const i=document.createElement('input');i.type=type;i.value=value;i.onchange=()=>{set(type==='number'?Number(i.value):i.value);emit();};if(type==='number'){i.min=0;i.max=65535;}return field(label,i);};
 const button=(label,fn)=>{const b=document.createElement('button');b.type='button';b.textContent=label;b.onclick=fn;return b;};
 function render(){
  host.replaceChildren();const title=document.createElement('h3');title.textContent='分支对话与状态动作';host.append(title,text('问题文本标签',current.stmts[name][2][1][0],v=>current.stmts[name][2][1][0]=v));
  for(const [suffix,label] of [['_Yes','是'],['_No','否 / 取消']]){
   const rows=current.stmts[name+suffix],section=document.createElement('fieldset'),legend=document.createElement('legend');legend.textContent=label;section.append(legend,text(label+'回应标签',rows[0][1][0],v=>rows[0][1][0]=v));
   rows.slice(1,-2).forEach(([kind,args],index)=>{
    const row=document.createElement('div');row.className='fields';const select=document.createElement('select');for(const [k,l] of [['setvar','设置变量'],['setflag','开启标记'],['clearflag','清除标记']])select.add(new Option(l,k));select.value=kind;
    select.onchange=()=>{rows[index+1]=[select.value,select.value==='setvar'?['VAR_CUSTOM','0']:['FLAG_CUSTOM']];emit();render();};
    row.append(field(label+'动作类型 '+(index+1),select),text(label+'状态标识 '+(index+1),args[0],v=>args[0]=v));
    if(kind==='setvar')row.append(text(label+'变量值 '+(index+1),args[1],v=>args[1]=String(v),'number'));
    row.append(button('移除'+label+'动作 '+(index+1),()=>{rows.splice(index+1,1);emit();render();}));section.append(row);
   });
   section.append(button('添加'+label+'状态动作',()=>{if(rows.length>=35)return;rows.splice(-2,0,['setvar',['VAR_CUSTOM','0']]);emit();render();}));host.append(section);
  }
 }
 render();return host;
}

function conditionEditor(name,value,change){
 const root=value?.stmts?.[name];
 if(!['goto_if_set','goto_if_eq'].includes(root?.[2]?.[0])||!value.stmts[name+'_Match']||!value.stmts[name+'_Else'])return null;
 let current=structuredClone(value);const host=document.createElement('div');
 const emit=()=>change(structuredClone(current));
 const field=(label,control)=>{const l=document.createElement('label');l.textContent=label;control.setAttribute('aria-label',label);l.append(control);return l;};
 const text=(label,value,set,type='text')=>{const i=document.createElement('input');i.type=type;i.value=value;if(type==='number'){i.min=0;i.max=65535;}i.onchange=()=>{set(i.value);emit();};return field(label,i);};
 function render(){
  host.replaceChildren();const title=document.createElement('h3');title.textContent='剧情条件对话';host.append(title);
  const [op,args]=current.stmts[name][2],kind=document.createElement('select');kind.add(new Option('变量等于','goto_if_eq'));kind.add(new Option('标记已开启','goto_if_set'));kind.value=op;
  kind.onchange=()=>{current.stmts[name][2]=[kind.value,kind.value==='goto_if_eq'?['VAR_CUSTOM','0',name+'_Match']:['FLAG_CUSTOM',name+'_Match']];emit();render();};
  host.append(field('判断方式',kind),text('条件状态标识',args[0],v=>args[0]=v));
  if(op==='goto_if_eq')host.append(text('需要的变量值',args[1],v=>args[1]=v,'number'));
  for(const [suffix,label] of [['_Match','条件成立回应标签'],['_Else','条件不成立回应标签']])host.append(text(label,current.stmts[name+suffix][0][1][0],v=>current.stmts[name+suffix][0][1][0]=v));
 }
 render();return host;
}
