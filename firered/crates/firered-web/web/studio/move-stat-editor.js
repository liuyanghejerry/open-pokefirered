const EFFECT='EFFECT_STUDIO_STAT';
const STATS=[['attack','攻击'],['defense','防御'],['speed','速度'],['sp_atk','特攻'],['sp_def','特防'],['accuracy','命中率'],['evasion','闪避率']];
export function configureStatChanges(value,changes,target){
 const next=structuredClone(value),rows=structuredClone(changes).map(c=>({...c,stages:target!==16&&c.stages>0?-c.stages:c.stages}));
 Object.assign(next,{effect:EFFECT,stat_change:rows.length===1?rows[0]:rows,power:0,secondary_effect_chance:0,target,target_user:target===16,makes_contact:false,kings_rock:false,protect_affected:target!==16,magic_coat:target!==16,snatch:target===16,mirror_move:target!==16});
 return next;
}
export function configureStatMove(value,stat,stages,target){return configureStatChanges(value,[{stat,stages}],target);}
export function moveStatEditor(value,change){
 const section=document.createElement('section');section.className='notice';
 const title=document.createElement('h3');title.textContent='自定义能力变化';section.append(title);
 if(value.effect!==EFFECT){const button=document.createElement('button');button.textContent='配置能力变化招式';button.onclick=()=>change(configureStatMove(value,'attack',1,16));section.append(button);return section;}
 const rows=structuredClone(Array.isArray(value.stat_change)?value.stat_change:[value.stat_change]);
 const fields=document.createElement('div');fields.className='fields';section.append(fields);
 const select=(label,options,current,parent=fields)=>{const field=document.createElement('label'),input=document.createElement('select');field.textContent=label;input.setAttribute('aria-label',label);for(const [id,text] of options)input.add(new Option(text,id));input.value=current;field.append(input);parent.append(field);return input;};
 const target=select('能力变化目标',[[16,'自身'],[0,'选定对手'],[8,'所有对手']],value.target);
 const commit=()=>change(configureStatChanges(value,rows,Number(target.value)));target.onchange=commit;
 rows.forEach((row,i)=>{
  const group=document.createElement('div');group.className='fields';group.style.gridColumn='1 / -1';fields.append(group);
  const used=new Set(rows.filter((_,j)=>i!==j).map(c=>c.stat));
  const stat=select(i?'变化能力 '+(i+1):'变化能力',STATS.filter(([id])=>!used.has(id)),row.stat,group);
  const levels=Array.from({length:13},(_,n)=>n-6).filter(n=>n!==0&&(value.target===16||n<0));
  const stages=select(i?'变化等级 '+(i+1):'变化等级',levels.map(n=>[n,`${n>0?'+':''}${n} 级`]),row.stages,group);
  stat.onchange=()=>{row.stat=stat.value;commit();};stages.onchange=()=>{row.stages=Number(stages.value);commit();};
  const remove=document.createElement('button');remove.textContent='删除能力变化 '+(i+1);remove.disabled=rows.length===1;remove.onclick=()=>{rows.splice(i,1);commit();};group.append(remove);
 });
 const add=document.createElement('button');add.textContent='添加能力变化';add.disabled=rows.length>=7;add.onclick=()=>{rows.push({stat:STATS.find(([id])=>!rows.some(c=>c.stat===id))[0],stages:value.target===16?1:-1});commit();};section.append(add);
 const note=document.createElement('p');note.textContent='最多七项不同能力，按顺序结算，共用一次招式、PP 和每个目标的命中判定。自身可提升或降低；对手可降低。一项达到上限时，其余项仍可生效。';section.append(note);return section;
}
