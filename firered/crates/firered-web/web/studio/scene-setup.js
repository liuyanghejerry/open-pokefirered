// Rehearsal-only controls. The JSON remains the single source of truth.
export function createSceneSetup({initial,helpers,names,states=()=>[]}){
 const {el,input,select,field,btn}=helpers,root=el('details'),body=el('div'),error=el('p');root.append(el('summary','试玩队伍与背包'),error,body);error.setAttribute('role','alert');
 const read=()=>{const v=JSON.parse(initial.value);if(!v||Array.isArray(v)||typeof v!=='object')throw Error('初始状态必须是对象');if(v.party!==undefined&&(!Array.isArray(v.party)||v.party.some(m=>!m||typeof m!=='object'||!Array.isArray(m.moves))))throw Error('party 需要队员数组，每位队员包含 moves 数组');if(v.bag!==undefined&&(!v.bag||Array.isArray(v.bag)||typeof v.bag!=='object'))throw Error('bag 需要道具到数量的对象');return v;};
 const options=(table,current)=>[...new Set([...names(table).filter(n=>n!=='NONE'),...(current?[current]:[])])];
 const change=(fn,redraw=true)=>{try{const v=read();fn(v);initial.value=JSON.stringify(v,null,2);error.textContent='';if(redraw)render();}catch(e){error.textContent=e.message;}};
 const choose=(label,table,value,onchange,empty=false)=>{const c=select([...(empty?[['','无']]:[]),...options(table,value)],value||'');c.onchange=()=>onchange(c.value);return field(label,c);};
 function render(){let v;try{v=read();error.textContent='';}catch(e){error.textContent=e.message;return;}const expanded=new Set([...body.querySelectorAll('details[data-setup-section][open]')].map(section=>section.dataset.setupSection));body.replaceChildren();
  const party=input('','checkbox');party.checked=v.party!==undefined;party.onchange=()=>change(v=>{if(party.checked)v.party=[];else delete v.party;});body.append(field('使用自定义试玩队伍',party));
  if(v.party!==undefined){
   v.party.forEach((mon,i)=>{const row=el('fieldset');row.className='fields';row.append(el('legend','试玩队员 '+(i+1)));row.append(choose(`试玩队员 ${i+1} 宝可梦`,'pokemon',mon.species,n=>change(v=>v.party[i].species=n,false)));
    const level=input(mon.level,'number');level.min=1;level.max=100;level.oninput=()=>change(v=>{v.party[i].level=Number(level.value);},false);row.append(field(`试玩队员 ${i+1} 等级`,level));
    const friendship=input(mon.friendship??'','number');friendship.min=0;friendship.max=255;friendship.oninput=()=>change(v=>{if(friendship.value==='')delete v.party[i].friendship;else {const n=Number(friendship.value);if(!Number.isInteger(n)||n<0||n>255)throw Error('亲密度需要0–255的整数');v.party[i].friendship=n;}},false);row.append(field(`试玩队员 ${i+1} 亲密度（可留空）`,friendship));
    for(let j=0;j<4;j++)row.append(choose(`试玩队员 ${i+1} 招式 ${j+1}`,'moves',mon.moves[j],n=>change(v=>{const moves=[...v.party[i].moves];moves[j]=n;v.party[i].moves=moves.filter(Boolean);}),true));
    row.append(choose(`试玩队员 ${i+1} 携带道具`,'items',mon.held_item,n=>change(v=>{if(n)v.party[i].held_item=n;else delete v.party[i].held_item;},false),true),btn(`移除试玩队员 ${i+1}`,()=>change(v=>v.party.splice(i,1))));body.append(row);
   });
   const add=btn('添加试玩队员',()=>change(v=>{if(v.party.length>=6)throw Error('试玩队伍最多6只');const species=options('pokemon').includes('CHARMANDER')?'CHARMANDER':options('pokemon')[0];const move=options('moves').includes('TACKLE')?'TACKLE':options('moves')[0];if(!species||!move)throw Error('需要可用的宝可梦与招式');v.party.push({species,level:5,moves:[move]});}));add.disabled=v.party.length>=6;body.append(add);
  }
  const bag=input('','checkbox');bag.checked=v.bag!==undefined;bag.onchange=()=>change(v=>{if(bag.checked)v.bag={};else delete v.bag;});body.append(field('使用自定义试玩背包',bag));
  if(v.bag!==undefined){Object.entries(v.bag).forEach(([id,count],i)=>{const row=el('div');row.className='fields';row.append(choose(`试玩道具 ${i+1}`,'items',id,n=>{change(v=>{if(n!==id&&Object.hasOwn(v.bag,n))throw Error('背包已包含该道具，请修改数量');const entries=Object.entries(v.bag).map(([k,value])=>[k===id?n:k,value]);v.bag=Object.fromEntries(entries);});if(error.textContent)row.querySelector('select').value=id;}));const quantity=input(count,'number');quantity.min=1;quantity.max=999;quantity.oninput=()=>change(v=>{v.bag[id]=Number(quantity.value);},false);row.append(field(`试玩道具 ${i+1} 数量`,quantity),btn(`移除试玩道具 ${i+1}`,()=>change(v=>{delete v.bag[id];})));body.append(row);});body.append(btn('添加试玩道具',()=>change(v=>{const id=options('items').find(id=>!Object.hasOwn(v.bag,id));if(!id)throw Error('没有其他可用道具');v.bag[id]=1;})));}
  for(const [key,title,prefix] of [['flags','剧情开关','FLAG_'],['variables','剧情变量','VAR_'],['trainer_progress','训练师进度','']]){
   const section=el('details');section.dataset.setupSection=key;section.open=expanded.has(key);section.append(el('summary','试玩'+title));if(key==='trainer_progress')section.append(el('p','次数 0 表示已完成初战；再战就绪需要该训练师已配置再战链，启动预览时会校验。'));
   const choices=prefix?states().filter(n=>n.startsWith(prefix)):options('trainers').map(n=>n.replace(/^TRAINER_/,''));
   const values=v[key]||{};if(typeof values!=='object'||Array.isArray(values)){error.textContent=key+' 需要对象';continue;}
   Object.entries(values).forEach(([id,current],i)=>{const row=el('div');row.className='fields';const picker=select([...new Set([...choices,id])],id);picker.onchange=()=>{const next=picker.value;change(v=>{if(next!==id&&Object.hasOwn(v[key],next))throw Error('已存在该配置');v[key]=Object.fromEntries(Object.entries(v[key]).map(([k,value])=>[k===id?next:k,value]));if(key==='trainer_progress')v.rematch_ready=(v.rematch_ready||[]).map(k=>k===id?next:k);});if(error.textContent)picker.value=id;};row.append(field(`试玩${title} ${i+1} 标识`,picker));
    const val=key==='flags'?select([['true','开启'],['false','关闭']],String(current)):input(current,'number');if(key!=='flags'){val.min=0;val.max=key==='variables'?65535:1000000;}val.onchange=()=>change(v=>{v[key][id]=key==='flags'?val.value==='true':Number(val.value);},false);row.append(field(`试玩${title} ${i+1} 值`,val));
    if(key==='trainer_progress'){const ready=input('','checkbox');ready.checked=(v.rematch_ready||[]).includes(id);ready.onchange=()=>change(v=>{v.rematch_ready=(v.rematch_ready||[]).filter(k=>k!==id);if(ready.checked)v.rematch_ready.push(id);},false);row.append(field(`试玩训练师 ${i+1} 再战就绪`,ready));}
    row.append(btn(`移除试玩${title} ${i+1}`,()=>change(v=>{delete v[key][id];if(key==='trainer_progress')v.rematch_ready=(v.rematch_ready||[]).filter(k=>k!==id);})));section.append(row);
   });section.append(btn('添加试玩'+title,()=>change(v=>{v[key]??={};const id=choices.find(n=>!Object.hasOwn(v[key],n));if(!id)throw Error('没有其他可用标识，可先创建相应内容');v[key][id]=key==='flags'?true:0;})));body.append(section);
  }
  body.append(el('p','仅设置本次独立试玩。关闭自定义设置会沿用默认值；开启但留空会清空该列表。高级 JSON 中的剧情标记等字段会保留。'));
 }
 initial.addEventListener('input',render);render();return root;
}
