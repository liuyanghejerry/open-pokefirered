export function prizeEditor(value,choices,change){
 const root=document.createElement('section');root.className='notice';
 const note=document.createElement('p');note.textContent='游戏厅代币兑换：每个柜台最多七项，价格 1–9999，宝可梦等级 1–100。保存并构建后，菜单与实际扣币使用同一份配置。';root.append(note);
 const commit=fn=>{const next=structuredClone(value);fn(next);change(next);};
 for(const [kind,title,options] of [['mons','宝可梦',choices.species],['tms','技能机',choices.tm],['items','道具',choices.item]]){
  const heading=document.createElement('h3');heading.textContent=title+'柜台';root.append(heading);
  value.order[kind].forEach((key,index)=>{
   const row=document.createElement('div');row.className='fields';root.append(row);
   const select=document.createElement('select');select.setAttribute('aria-label',`${title}奖品 ${index+1}`);for(const id of options.filter(id=>id===key||!Object.hasOwn(value[kind],id)))select.add(new Option(id,id));select.value=key;
   select.onchange=()=>commit(next=>{next[kind][select.value]=next[kind][key];delete next[kind][key];next.order[kind][index]=select.value;});row.append(select);
   const number=(label,current,max,set)=>{const wrap=document.createElement('label'),input=document.createElement('input');wrap.textContent=label;input.type='number';input.min=1;input.max=max;input.value=current;input.setAttribute('aria-label',`${title}${label} ${index+1}`);input.onchange=()=>commit(next=>set(next,Number(input.value)));wrap.append(input);row.append(wrap);};
   number('代币',kind==='mons'?value[kind][key].coins:value[kind][key],9999,(next,n)=>{if(kind==='mons')next[kind][key].coins=n;else next[kind][key]=n;});
   if(kind==='mons')number('等级',value.mons[key].level,100,(next,n)=>next.mons[key].level=n);
   const button=(text,fn,disabled=false)=>{const b=document.createElement('button');b.textContent=`${title}${text} ${index+1}`;b.disabled=disabled;b.onclick=()=>commit(fn);row.append(b);};
   button('上移',next=>{[next.order[kind][index-1],next.order[kind][index]]=[next.order[kind][index],next.order[kind][index-1]];},index===0);
   button('下移',next=>{[next.order[kind][index+1],next.order[kind][index]]=[next.order[kind][index],next.order[kind][index+1]];},index===value.order[kind].length-1);
   button('删除',next=>{delete next[kind][key];next.order[kind].splice(index,1);});
  });
  const add=document.createElement('button');add.textContent='添加'+title+'奖品';const unused=options.find(k=>!Object.hasOwn(value[kind],k));add.disabled=value.order[kind].length>=7||!unused;add.onclick=()=>commit(next=>{next[kind][unused]=kind==='mons'?{coins:100,level:5}:100;next.order[kind].push(unused);});root.append(add);
 }
 return root;
}
