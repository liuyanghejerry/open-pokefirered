export function menuEditor(value,choices,bind,message){
 const box=document.createElement('details'),title=document.createElement('summary');title.textContent='配置 NPC 多选对话';box.append(title);const hint=document.createElement('p');hint.textContent='选择已保存菜单，逐项填写选择后的对话。生成的整组方案会替换该 NPC 的交互，原脚本保留。';box.append(hint);
 const field=(label,input,parent=box)=>{const wrap=document.createElement('label');wrap.textContent=label;input.setAttribute('aria-label',label);wrap.append(input);parent.append(wrap);return input;};
 const choose=(label,rows)=>{const input=document.createElement('select');for(const [id,name] of rows)input.add(new Option(name,id));return field(label,input);};
 const menu=choose('剧情多选菜单',(choices.menu||[]).map(m=>[m.id,m.name])),npc=choose('多选对话 NPC',(value.objects||[]).map(n=>[n.local_id,n.local_id])),script=field('多选剧情标签',document.createElement('input'));script.value='StudioMenu_'+(npc.value||'NPC').replace(/[^A-Za-z0-9_]/g,'');
 const branches=document.createElement('div');box.append(branches);let responses=[];const cached=new Map();
 const render=()=>{branches.replaceChildren();const m=(choices.menu||[]).find(m=>m.id===menu.value);responses=(m?.items||[]).map((text,i)=>{const input=field(`选项 ${i}：${text}`,document.createElement('textarea'),branches);input.value=cached.get(m.id)?.[i]??`You chose option ${i+1}.`;input.oninput=()=>cached.set(m.id,responses.map(r=>r.value));return input;});};menu.onchange=render;render();
 const cancel=field('多选取消对话',document.createElement('textarea'));cancel.value='Come back any time.';const submit=document.createElement('button');submit.textContent='生成多选对话绑定方案';submit.disabled=!menu.options.length||!npc.options.length;
 submit.onclick=async()=>{submit.disabled=true;try{await bind({menu:menu.value,npc:npc.value,script:script.value.trim(),responses:responses.map(r=>r.value),cancel:cancel.value});}catch(e){message(e.message);}finally{submit.disabled=false;}};box.append(submit);return box;
}
