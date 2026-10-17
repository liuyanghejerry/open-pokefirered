export function tradeEditor(value,choices,bind,message){
 const section=document.createElement('details'),title=document.createElement('summary');title.textContent='配置 NPC 宝可梦交换';section.append(title);
 const note=document.createElement('p');note.textContent='选择已保存的交换记录和 NPC，填写对话，生成可预览、整组保存的剧情方案。原 NPC 交互会被替换，原脚本保留。';section.append(note);
 const field=(name,node)=>{const label=document.createElement('label');label.textContent=name;node.setAttribute('aria-label',name);label.append(node);section.append(label);return node;};
 const select=(name,rows)=>{const node=document.createElement('select');for(const [id,label] of rows)node.add(new Option(label,id));return field(name,node);};
 const trade=select('剧情交换记录',(choices.trade||[]).map(t=>[t.id,`${t.name} · ${t.requested_species} → ${t.species}`]));
 const npc=select('交换 NPC',(value.objects||[]).map(n=>[n.local_id,n.local_id]));
 const script=field('交换剧情标签',document.createElement('input'));script.value='StudioTrade_'+(npc.value||'NPC').replace(/[^A-Za-z0-9_]/g,'');
 const texts={};for(const [key,label,text] of [['question','交换确认对话','Would you like to trade your {STR_VAR_1} for my {STR_VAR_2}?'],['thanks','交换成功对话','Thank you for trading!'],['after','已交换对话','How is your new friend?'],['declined','取消交换对话','Come back if you change your mind.'],['wrong','种族不符对话','I am looking for {STR_VAR_1}.']]){texts[key]=field(label,document.createElement('textarea'));texts[key].value=text;}
 const button=document.createElement('button');button.textContent='生成交换绑定方案';button.disabled=!trade.options.length||!npc.options.length;
 button.onclick=async()=>{button.disabled=true;try{await bind({trade:trade.value,npc:npc.value,script:script.value.trim(),texts:Object.fromEntries(Object.entries(texts).map(([k,v])=>[k,v.value]))});}catch(e){message(e.message);}finally{button.disabled=false;}};section.append(button);return section;
}
