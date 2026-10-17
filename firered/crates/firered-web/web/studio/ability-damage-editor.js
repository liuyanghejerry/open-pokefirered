// Ordinary damage rules remain explicit; protection, immunity and fixed damage stay in battle flow.
export function abilityDamageEditor(rules,types,otherEffects,change){
 const group=document.createElement('div');group.className='ability-damage-rules';
 const note=document.createElement('p');note.textContent='修正按威力计算的伤害；固定伤害与反击不变，普通招式属性免疫仍生效。预知未来类攻击在施放时保存倍率结果，落地不重算。HP 条件检查特性持有者；物理／特殊按第三世代招式属性划分。多条规则按列表顺序相乘、逐次取整，先攻击者后防守者。';group.append(note);
 const commit=fn=>{const next=structuredClone(rules);fn(next);change(next);};
 rules.forEach((rule,index)=>{
  const row=document.createElement('fieldset'),title=document.createElement('legend');title.textContent='伤害规则 '+(index+1);row.className='ability-damage-rule';row.append(title);
  const field=(key,label,options,min,max)=>{const wrap=document.createElement('label'),input=document.createElement(options?'select':'input');wrap.textContent=label;input.setAttribute('aria-label',`规则 ${index+1} ${label}`);
   if(options)for(const [id,text]of options)input.add(new Option(text,id));else{input.type='number';input.min=min;input.max=max;input.step=1;}input.value=rule[key];let committed=rule[key];input.onchange=()=>{const value=options?input.value:Number(input.value);if(!options&&(!Number.isInteger(value)||value<min||value>max||key==='multiplier_percent'&&value===100)){input.setCustomValidity('请填写范围内的整数；倍率 100 没有变化');input.reportValidity();input.value=rule[key];input.setCustomValidity('');return;}input.setCustomValidity('');if(value===committed)return;committed=value;commit(next=>next[index][key]=value);};wrap.append(input);row.append(wrap);};
  field('direction','方向',[['outgoing','造成伤害'],['incoming','受到伤害']]);field('move_type','招式属性',(types||['ANY']).map(t=>[t,t==='ANY'?'全部属性':t.replace('TYPE_','')]));field('category','伤害类别',[['any','全部类别'],['physical','物理'],['special','特殊']]);field('hp_at_most_percent','持有者 HP 不高于（%）',null,1,100);field('multiplier_percent','伤害倍率（%，100 无变化）',null,1,400);
  const actions=document.createElement('div');actions.className='ability-damage-actions';
  for(const [delta,text]of [[-1,'上移规则'],[1,'下移规则']]){const button=document.createElement('button');button.textContent=text;button.disabled=index+delta<0||index+delta>=rules.length;button.onclick=()=>commit(next=>[next[index],next[index+delta]]=[next[index+delta],next[index]]);actions.append(button);}
  const remove=document.createElement('button');remove.textContent='删除伤害规则';remove.disabled=rules.length===1&&!otherEffects;remove.onclick=()=>commit(next=>next.splice(index,1));actions.append(remove);row.append(actions);group.append(row);
 });
 const add=document.createElement('button');add.textContent='添加伤害规则';add.disabled=rules.length>=8;add.onclick=()=>commit(next=>next.push({direction:'outgoing',move_type:'ANY',category:'any',hp_at_most_percent:100,multiplier_percent:150}));group.append(add);return group;
}
