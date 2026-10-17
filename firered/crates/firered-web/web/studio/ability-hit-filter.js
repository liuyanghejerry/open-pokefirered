export const defaultHitFilter=()=>({chance_percent:100,contact:'any',move_type:'ANY',category:'any',hp_at_most_percent:100});
export function abilityHitFilter(filter,types,change,remove){
 const group=document.createElement('div');group.className='fields';
 const note=document.createElement('p');note.style.gridColumn='1 / -1';note.textContent='所有条件同时满足才按概率触发。HP 检查本次伤害与接触反应后的特性持有者；每次连击分别判断，固定伤害也可触发。';group.append(note);
 const field=(key,title,options)=>{const label=document.createElement('label'),input=document.createElement(options?'select':'input');label.textContent=title;label.style.display='flex';label.style.flexDirection='column';label.style.gap='.4rem';input.style.width='100%';input.setAttribute('aria-label',title);
  if(options)for(const [id,text]of options)input.add(new Option(text,id));else{input.type='number';input.min=1;input.max=100;input.step=1;}input.value=filter[key];
  input.onchange=()=>{const next=options?input.value:Number(input.value);if(!options&&(!input.value||!Number.isInteger(next)||next<1||next>100)){input.setCustomValidity('需要 1–100 的整数');input.reportValidity();input.value=filter[key];input.setCustomValidity('');return;}if(next!==filter[key]){filter={...filter,[key]:next};change(filter);}};label.append(input);group.append(label);};
 field('chance_percent','触发概率（%）');field('contact','接触条件',[['any','任何攻击'],['contact','仅接触攻击'],['non_contact','仅非接触攻击']]);field('move_type','触发招式属性',(types||['ANY']).map(t=>[t,t==='ANY'?'全部属性':t.replace('TYPE_','')]));field('category','触发伤害类别',[['any','全部类别'],['physical','物理'],['special','特殊']]);field('hp_at_most_percent','触发时持有者 HP 不高于（%）');
 const button=document.createElement('button');button.textContent='移除命中条件';button.style.alignSelf='end';button.onclick=remove;group.append(button);return group;
}
