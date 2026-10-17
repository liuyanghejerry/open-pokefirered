import {scriptFlow as nativeScriptFlow} from './script-flow-native.js';
export {targetIndex,flowView,movementGroup,choreographySequence,readChoreography,choreographyTimeline,choreographyPose,choreographySoundTiming,linkSceneScripts} from './script-flow-native.js';
import {chooseAudio,stopAudio} from './audio-tools.js';
// Retain shared operands; warp forms insert/remove the warp index before x/y.
export function scriptArgumentsForForm(op,args,count,catalog){
 const sample=catalog[op]?.forms?.[String(count)]||[];
 if(['warp','setdynamicwarp','setescapewarp'].includes(op)&&[3,4].includes(args.length)&&[3,4].includes(count)){
  if(count===args.length)return [...args];
  return count===4?[args[0],'255',...args.slice(1)]:[args[0],...args.slice(2)];
 }
 return Array.from({length:count},(_,i)=>args[i]??sample[i]??'');
}
export function flowTargetIndex([op,args]){
 if(args?.length&&(op==='goto'||op==='call'||op.startsWith('goto_if_')||op.startsWith('call_if_')))return args.length-1;
 const index={trainerbattle_single:3,trainerbattle_double:4}[op];
 return index!==undefined&&args?.length>index&&!['FALSE','TRUE',''].includes(args[index])?index:null;
}
export function flowTarget(command){const index=flowTargetIndex(command);return index===null?null:command[1][index];}
export function renameScriptLabel(id,value,old,name){
 if(!value?.studio_flow)throw Error('请先启用结构编辑');
 if(!Object.hasOwn(value.stmts,old))throw Error('分支不存在');
 if(old===id)throw Error('入口标签不能通过分支改名');
 if(!/^[A-Za-z_][A-Za-z0-9_]{0,127}$/.test(name))throw Error('新标签名称无效');
 if(Object.hasOwn(value.stmts,name))throw Error('标签名称已存在');
 const next=structuredClone(value);next.stmts=Object.fromEntries(Object.entries(next.stmts).map(([label,rows])=>[label===old?name:label,rows]));
 for(const rows of Object.values(next.stmts))for(const command of rows){const index=flowTargetIndex(command);if(index!==null&&command[1][index]===old)command[1][index]=name;}
 return next;
}
// Merge browser drafts using server-provided stable aliases, never display names.
export function scriptOperandChoices(operands,drafts){
 const choices=structuredClone(operands.choices||{}),prefixes={items:'ITEM_',species:'SPECIES_',moves:'MOVE_',trainers:'TRAINER_',menus:'MULTICHOICE_'};
 for(const {table:kind,id,value:v}of drafts){
  if(!prefixes[kind]||!v)continue;
  const pool=choices[kind]??={},previous=operands.identities?.[kind]?.[String(id)];
  if(previous)delete pool[previous];
  const name=String((kind==='trainers'?v.id:v.name)||id),token=name.startsWith(prefixes[kind])?name:prefixes[kind]+name;
  if(v._studio_delete||v.studio_retired){delete pool[token];continue;}
  pool[token]=v.display||v.name||name;
 }
 return choices;
}

function scriptFlowEditor({id,value,targets={},commands:catalog={},operands={},movements=[],change,open}){
 if(!value?.stmts)return null;
 let current=structuredClone(value);const root=document.createElement('section');root.className='script-flow';root.setAttribute('aria-label','脚本流程');
 const el=(tag,text)=>{const n=document.createElement(tag);if(text!==undefined)n.textContent=text;return n;};
 const mutate=fn=>{fn();change(structuredClone(current));draw();};
 const button=(text,fn)=>{const b=el('button',text);b.type='button';b.onclick=fn;return b;};
 function draw(){
  stopAudio(root);
  root.replaceChildren();root.append(el('h3','脚本流程'),el('p',`${current.runnable?'可执行':'含未支持指令'} · ${Object.keys(current.stmts).length} 个标签。点击箭头跟随调用或分支；参数修改进入当前草稿。`));
  if(!current.studio_flow&&current.runnable&&!current.gap&&Object.keys(catalog).length)root.append(button('启用结构编辑',()=>mutate(()=>{current.studio_flow=true;})));
  if(current.studio_flow){const input=el('input');input.placeholder='新分支标签';input.setAttribute('aria-label','新分支标签');root.append(input,button('新增分支',()=>{const label=input.value.trim();if(!/^[A-Za-z_][A-Za-z0-9_]{0,127}$/.test(label)||Object.hasOwn(current.stmts,label))return;mutate(()=>{current.stmts[label]=[['end',[]]];});}));}
  // Share one suggestion list per resource kind; retain free input for vars/IDs.
  const drafts=[];
  for(const key of Object.keys(localStorage).filter(k=>k.startsWith('firered.studio.draft.v1.'))){try{const rest=key.slice('firered.studio.draft.v1.'.length),dot=rest.indexOf('.'),d=JSON.parse(localStorage.getItem(key));drafts.push({table:rest.slice(0,dot),id:rest.slice(dot+1),value:d.value});}catch{}}
  const choices=scriptOperandChoices(operands,drafts);
  for(const [kind,pool]of Object.entries(choices)){const list=el('datalist');list.id='script-operands-'+kind;for(const [token,label]of Object.entries(pool))list.append(new Option(label,token));root.append(list);}
  const cards=new Map(),links=[];
  for(const [label,commands] of Object.entries(current.stmts)){
   const box=el('details');box.open=label===id;box.dataset.label=label;box.append(el('summary',`${label} · ${commands.length} 条指令`));cards.set(label,box);
   if(current.studio_flow&&label!==id){
    const rename=el('input');rename.value=label;rename.setAttribute('aria-label',`${label} 新标签名`);
    box.append(rename,button('重命名分支',()=>{try{const next=renameScriptLabel(id,current,label,rename.value.trim());mutate(()=>{current=next;});}catch(error){rename.setCustomValidity(error.message);rename.reportValidity();}}),button('删除分支',()=>mutate(()=>{delete current.stmts[label];})));
    rename.oninput=()=>rename.setCustomValidity('');
   }
   commands.forEach(([op,args],i)=>{
    const row=el('div');row.className='script-command';row.append(el('strong',`${i+1}. ${op}`));
    args.forEach((arg,j)=>{const field=el('label',`参数 ${j+1}`),input=el('input');input.value=String(arg);const kind=operands.references?.[op]?.[String(j)];if(kind&&choices[kind]){input.setAttribute('list','script-operands-'+kind);input.title='选择已有资源标识，或输入引擎支持的变量／数字参数';input.dataset.operandKind=kind;}input.dataset.fieldPath=JSON.stringify(['stmts',label,String(i),'1',String(j)]);input.setAttribute('aria-label',`${label} 指令 ${i+1} 参数 ${j+1}`);input.onchange=()=>{let v=input.value;if(typeof arg==='number'){v=Number(v);if(!Number.isFinite(v)){input.value=arg;return;}}current.stmts[label][i][1][j]=v;change(structuredClone(current));draw();};field.append(input);row.append(field);});
    if(catalog[op]?.help){const help=el('small',catalog[op].help);help.className='hint';row.append(help);}
    if(current.studio_flow){const select=el('select');select.setAttribute('aria-label',`${label} 指令 ${i+1} 类型`);for(const name of Object.keys(catalog))select.append(new Option(name,name));select.value=op;select.onchange=()=>mutate(()=>{current.stmts[label][i]=[select.value,structuredClone(catalog[select.value].example)];});row.append(select);const up=button('上移',()=>mutate(()=>{[current.stmts[label][i-1],current.stmts[label][i]]=[current.stmts[label][i],current.stmts[label][i-1]];}));up.disabled=i===0;const down=button('下移',()=>mutate(()=>{[current.stmts[label][i+1],current.stmts[label][i]]=[current.stmts[label][i],current.stmts[label][i+1]];}));down.disabled=i===commands.length-1;row.append(up,down,button('删除指令',()=>mutate(()=>current.stmts[label].splice(i,1))));}
    if(current.studio_flow&&catalog[op]?.arities?.length>1){
     const form=el('select');form.setAttribute('aria-label',`${label} 指令 ${i+1} 参数形式`);
     for(const count of catalog[op].arities)form.append(new Option(`${count} 个参数`,String(count)));
     form.value=String(args.length);form.title='保留共用参数；新增参数采用示例值，请核对。减少参数可通过撤销恢复。';
     form.onchange=()=>mutate(()=>{current.stmts[label][i][1]=scriptArgumentsForForm(op,args,Number(form.value),catalog);});row.append(form);
    }
    if(args.length&&['playse','playbgm','playfanfare','fadenewbgm','savebgm'].includes(op)){
     row.append(button(op==='playse'?'选择音效…':'选择音乐…',()=>chooseAudio(op==='playse'?'sfx':'bgm',String(args[0]),name=>{
      if(root.isConnected)mutate(()=>{current.stmts[label][i][1][0]=name;});
     })));
    }
    if(op==='applymovement'&&args.length>1){
     const matches=movements.filter(key=>key.split('/')[1]===args[1]);
     for(const key of matches)row.append(button('编辑动作 → '+key,()=>open?.('movements',key)));
     if(!matches.length)row.append(el('span','动作尚未保存或标签不存在'));
    }
    const target=flowTarget([op,args]);
    if(target){const b=el('button',`${op.startsWith('call')?'调用':'跳转'} → ${target}`);b.type='button';const local=Object.hasOwn(current.stmts,target),owner=targets[target];
     if(!local&&!owner){b.disabled=true;row.append(el('span','目标未解析'));}
     else if(!local&&owner.engine){b.disabled=true;b.title='引擎内置脚本';}
     else b.onclick=()=>{if(local){const dest=cards.get(target);dest.open=true;dest.scrollIntoView({block:'nearest'});dest.querySelector('summary').focus();}else open?.(owner.table,owner.id);};
     row.append(b);links.push(`${label}:${i+1} → ${target}`);
    }else if(op==='end'||op==='return')row.append(el('span',op==='return'?'返回调用处':'结束'));
    box.append(row);
   });if(current.studio_flow){const select=el('select');select.setAttribute('aria-label',`${label} 新指令`);for(const op of Object.keys(catalog))select.append(new Option(op,op));select.value='delay';box.append(select,button('插入指令',()=>mutate(()=>{const op=select.value;current.stmts[label].splice(Math.max(0,current.stmts[label].length-1),0,[op,op==='delay'?['1']:structuredClone(catalog[op].example)]);})));}root.append(box);
  }
  const overview=el('details'),summary=el('summary',`调用与分支关系 · ${links.length}`);overview.append(summary,el('pre',links.join('\n')||'顺序执行，无分支'));root.insertBefore(overview,root.children[2]||null);
 }
 draw();return root;
}

export function mapBindingsEditor(value,choices,change){
 let current=structuredClone(value);const root=document.createElement('section');root.setAttribute('aria-label','地图剧情绑定');
 const el=(tag,text)=>{const n=document.createElement(tag);if(text!==undefined)n.textContent=text;return n;};
 const button=(text,fn)=>{const b=el('button',text);b.type='button';b.onclick=fn;return b;};
 const edit=fn=>{fn();change(structuredClone(current));draw();};
 const select=(label,value,commit)=>{const s=el('select');s.setAttribute('aria-label',label);s.append(new Option('不绑定脚本',''));for(const id of new Set([value,...(choices.script||[])].filter(Boolean)))s.append(new Option(id,id));s.value=value||'';s.onchange=()=>commit(s.value);return s;};
 function draw(){
  root.replaceChildren(el('p','直接生命周期适合短状态更新。条件表按顺序检查相等关系，每次只执行第一个匹配项；每帧事件如需只执行一次，脚本应修改触发变量。'));
  for(const [tag,name] of Object.entries(choices.hooks||{})){const label=el('label',`${name} · ${tag}`);label.append(select(name+'脚本',current[tag],v=>edit(()=>{if(v)current[tag]=v;else delete current[tag];})));root.append(label);}
  for(const [tag,name] of Object.entries(choices.conditions||{})){
   const section=el('fieldset'),legend=el('legend',name);section.append(legend);const rows=current[tag];
   if(!Array.isArray(rows)){
    if(rows)section.append(el('p','原作条件表：'+rows+'。新建替代表会保留原脚本，并切换本地图的绑定。'));
    section.append(button(rows?'新建替代条件表':'新增'+name+'条件表',()=>edit(()=>{current[tag]=[];})));
   }else{
    rows.forEach((row,i)=>{const line=el('div');line.className='script-command';
     for(const [key,label] of [['var','条件左值'],['value','条件右值']]){const input=el('input');input.value=row[key];input.setAttribute('aria-label',`${name} 条件 ${i+1} ${label}`);input.onchange=()=>edit(()=>{row[key]=input.value;});line.append(input);}
     line.append(select(`${name} 条件 ${i+1} 目标脚本`,row.script,v=>edit(()=>{row.script=v;})));
     const up=button('上移条件',()=>edit(()=>{[rows[i-1],rows[i]]=[rows[i],rows[i-1]];}));up.disabled=i===0;line.append(up,button('删除条件',()=>edit(()=>rows.splice(i,1))));section.append(line);
    });
    const add=button('添加'+name+'条件',()=>edit(()=>rows.push({var:'VAR_STUDIO_EVENT',value:'0',script:''})));add.disabled=rows.length>=64;section.append(add,button('移除'+name+'条件表',()=>edit(()=>{delete current[tag];})));
   }
   const native=el('select');native.setAttribute('aria-label',name+' 原作条件表');native.append(new Option('选择原作条件表恢复…',''));for(const label of choices.condition_sources||[])native.append(new Option(label,label));native.value=typeof rows==='string'?rows:'';native.onchange=()=>{if(native.value)edit(()=>{current[tag]=native.value;});};section.append(native);root.append(section);
  }
  for(const tag of Object.keys(current).filter(t=>!Object.hasOwn(choices.hooks||{},t)&&!Object.hasOwn(choices.conditions||{},t)))root.append(el('p',`保留原有绑定：${tag} → ${current[tag]}`));
 }
 draw();return root;
}

export function scriptFlow(record, ...args) {
 if (record?.stmts) return nativeScriptFlow(record,...args);
 return scriptFlowEditor(record,...args);
}
