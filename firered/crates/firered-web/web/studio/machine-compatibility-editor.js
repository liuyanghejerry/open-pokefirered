// Explicit species lists override the copied machine's compatibility, not its use behavior.
export function machineCompatibilityEditor(value,species,onChange){
 const box=document.createElement('section');box.className='related-editor';box.style.gridColumn='1 / -1';box.setAttribute('aria-label','技能机学习范围');
 const title=document.createElement('h3');title.textContent='技能机学习范围';box.append(title);
 const field=(name,input)=>{const l=document.createElement('label');l.className='field';input.setAttribute('aria-label',name);l.append(name,input);return l;};
 const mode=document.createElement('select');mode.append(new Option('沿用原作模板','template'),new Option('指定宝可梦名单','list'));mode.value=value.mode;mode.onchange=()=>onChange({mode:mode.value,species:[]});box.append(field('兼容性模式',mode));
 const hint=document.createElement('p');hint.className='hint';hint.textContent=value.mode==='template'?'沿用效果模板对应的原作技能机／秘传机兼容性。':'仅名单内的宝可梦可以学习；空名单表示都不能学。消耗与重复使用规则仍由技能机／秘传机模板决定。';box.append(hint);
 if(value.mode==='list'){
  for(const name of value.species){const row=document.createElement('div');row.className='assistant-actions';const text=document.createElement('span');text.textContent=name;const remove=document.createElement('button');remove.type='button';remove.textContent='移除 '+name;remove.onclick=()=>onChange({mode:'list',species:value.species.filter(s=>s!==name)});row.append(text,remove);box.append(row);}
  const add=document.createElement('select');const remaining=species.filter(s=>s!=='NONE'&&!value.species.includes(s));add.append(...remaining.map(s=>new Option(s,s)));const button=document.createElement('button');button.type='button';button.textContent='添加可学习宝可梦';button.disabled=!remaining.length;button.onclick=()=>onChange({mode:'list',species:[...value.species,add.value]});box.append(field('新增可学习宝可梦',add),button);
 }
 return box;
}
