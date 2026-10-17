export function starterEditor(id,value,choices,read,review,message){
 const balls=['Bulbasaur','Squirtle','Charmander'],prefix='PalletTown_ProfessorOaksLab_',slot=balls.findIndex(b=>id===prefix+'EventScript_'+b+'Ball');
 if(slot<0)return null;
 const rows=value?.stmts||{},pick=(rows[id]||[]).find(([cmd,p])=>cmd==='setvar'&&p[0]==='VAR_TEMP_2'),gift=(rows[prefix+'EventScript_ChoseStarter']||[]).find(([cmd,p])=>cmd==='givemon'&&p[0]==='VAR_TEMP_2'),text=(rows[prefix+'EventScript_Confirm'+balls[slot]]||[]).find(([cmd])=>cmd==='msgbox');
 if(!pick||!gift||!text)return null;
 const box=document.createElement('details');box.open=true;box.className='related-editor';const title=document.createElement('summary');title.textContent='初始伙伴配置';box.append(title);
 const fields=document.createElement('div');fields.className='fields';box.append(fields);
 const field=(label,input)=>{const wrap=document.createElement('label');wrap.className='field';const caption=document.createElement('span');caption.textContent=label;wrap.append(caption);input.setAttribute('aria-label',label);wrap.append(input);fields.append(wrap);return input;};
 const species=field('初始伙伴种族',document.createElement('select'));for(const name of choices.species||[])if(name!=='NONE')species.add(new Option(name,name));species.value=pick[1][1].replace(/^SPECIES_/,'');
 const level=field('初始伙伴等级',document.createElement('input'));level.type='number';level.min=1;level.max=100;level.value=gift[1][1];
 const prompt=field('选球确认文案',document.createElement('textarea'));prompt.disabled=true;prompt.rows=4;prompt.parentElement.style.gridColumn='1 / -1';
 const hint=document.createElement('p');hint.textContent='种族、等级与确认文案一起生成修改方案。初始招式来自等级招式表；劲敌队伍在训练师中独立编辑。';box.append(hint);
 const submit=document.createElement('button');submit.textContent='生成初始伙伴方案';submit.disabled=true;box.append(submit);
 read({table:'texts',id:text[1][0]}).then(data=>{prompt.value=data.value;prompt.disabled=false;submit.disabled=false;}).catch(e=>message(e.message));
 submit.onclick=async()=>{submit.disabled=true;try{await review({tool:'starter.configure',target:String(slot),args_json:JSON.stringify({species:species.value,level:Number(level.value),prompt:prompt.value})});}catch(e){message(e.message);}finally{submit.disabled=false;}};
 return box;
}
