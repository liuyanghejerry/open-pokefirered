// Shared party controls; changes go through the editor's draft/undo lifecycle.
export function trainerParty(party,choices,change){
 const root=document.createElement('div');root.className='fields';
 const button=(label,action,disabled=false)=>{const b=document.createElement('button');b.type='button';b.textContent=label;b.disabled=disabled;b.onclick=action;return b;};
 const edit=fn=>{const next=structuredClone(party);fn(next);change(next);};
 const select=(label,value,options,commit)=>{const l=document.createElement('label');l.textContent=label;const s=document.createElement('select');s.setAttribute('aria-label',label);for(const name of new Set([value,...options])){const o=document.createElement('option');o.value=name;o.textContent=name;s.append(o);}s.value=value;s.onchange=()=>commit(s.value);l.append(s);return l;};
 party.forEach((mon,i)=>{
  const box=document.createElement('fieldset');box.style.gridColumn='1 / -1';const title=document.createElement('legend');title.textContent=`成员 ${i+1} · ${mon.species}`;box.append(title);
  box.append(select(`成员 ${i+1} 宝可梦`,mon.species,choices.species||[],v=>edit(p=>p[i].species=v)));
  for(const [key,label,min,max] of [['level','等级',1,100],['iv','IV 强度',0,255]]){const l=document.createElement('label'),input=document.createElement('input');l.textContent=label;input.type='number';input.min=min;input.max=max;input.step=1;input.value=mon[key];input.setAttribute('aria-label',`成员 ${i+1} ${label}`);input.onchange=()=>{const n=Number(input.value);if(input.value===''||!Number.isInteger(n)||n<min||n>max){input.value=mon[key];return;}edit(p=>p[i][key]=n);};l.append(input);box.append(l);}
  box.append(select(`成员 ${i+1} 携带道具`,mon.held_item||'NONE',choices.held_item||['NONE'],v=>edit(p=>p[i].held_item=v)));
  const moves=document.createElement('div');const note=document.createElement('p');note.textContent=mon.moves.length?'自定义招式':'未指定招式：游戏按等级生成招式';moves.append(note);
  mon.moves.forEach((move,j)=>{moves.append(select(`成员 ${i+1} 招式 ${j+1}`,move,(choices.moves||[]).filter(m=>!mon.moves.includes(m)),v=>edit(p=>p[i].moves[j]=v)),button(`删除成员 ${i+1} 招式 ${j+1}`,()=>edit(p=>p[i].moves.splice(j,1))));});
  const nextMove=(choices.moves||[]).find(m=>!mon.moves.includes(m)&&m!=='NONE');
  moves.append(button(`添加成员 ${i+1} 招式`,()=>edit(p=>p[i].moves.push(nextMove)),mon.moves.length>=4||!nextMove));box.append(moves);
  box.append(button(`上移成员 ${i+1}`,()=>edit(p=>[p[i-1],p[i]]=[p[i],p[i-1]]),i===0),button(`下移成员 ${i+1}`,()=>edit(p=>[p[i],p[i+1]]=[p[i+1],p[i]]),i===party.length-1),button(`删除成员 ${i+1}`,()=>edit(p=>p.splice(i,1)),party.length<=1));root.append(box);
 });
 root.append(button('添加队伍成员',()=>edit(p=>p.push({species:choices.species?.find(s=>s==='BULBASAUR')||choices.species?.[0]||'BULBASAUR',level:5,iv:0,moves:[],held_item:'NONE'})),party.length>=6));return root;
}
