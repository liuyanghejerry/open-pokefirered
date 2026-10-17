const field=(parent,label,type,value)=>{const wrap=document.createElement('label'),input=document.createElement('input');wrap.textContent=label;input.setAttribute('aria-label',label);input.type=type;if(type==='checkbox')input.checked=!!value;else input.value=value;wrap.append(input);parent.append(wrap);return input;};
function shell(title){const dialog=document.createElement('dialog'),heading=document.createElement('h2'),form=document.createElement('div'),status=document.createElement('p'),cancel=document.createElement('button');dialog.className='ferry-dialog';heading.textContent=title;form.className='fields';status.setAttribute('role','status');cancel.textContent='取消';cancel.onclick=()=>dialog.close();dialog.append(heading,form,status,cancel);dialog.onclose=()=>dialog.remove();document.body.append(dialog);return {dialog,form,status,cancel};}
const operation=(tool,target,args)=>({tool,target,args_json:JSON.stringify(args)});
let requirementListId=0;
export function ferryRequirementsEditor(initial,items,change){
 const section=document.createElement('section'),heading=document.createElement('h3'),note=document.createElement('p'),rows=document.createElement('div'),add=document.createElement('button');let value=structuredClone(initial||[]);
 heading.textContent='航线开放条件';note.textContent='所有条件都满足才显示目的地；出发前再次检查。空列表表示始终开放，道具只检查、不消耗。标记和变量名称须与剧情脚本一致；临时状态不随存档保留。';add.textContent='添加开放条件';add.type='button';section.append(heading,note,rows,add);
 const emit=()=>change(structuredClone(value));
 const render=()=>{rows.replaceChildren();add.disabled=value.length>=16;value.forEach((row,index)=>{
  const group=document.createElement('fieldset'),legend=document.createElement('legend'),kind=document.createElement('select');group.className='fields';legend.textContent='条件 '+(index+1);kind.setAttribute('aria-label','条件 '+(index+1)+' 类型');for(const [id,label] of [['flag','剧情标记'],['var','变量比较'],['item','持有道具']])kind.add(new Option(label,id));kind.value=row.kind;group.append(legend,kind);
  kind.onchange=()=>{value[index]=kind.value==='flag'?{kind:'flag',flag:'FLAG_STUDIO_FERRY_OPEN',value:true}:kind.value==='var'?{kind:'var',var:'VAR_STUDIO_FERRY_PROGRESS',op:'ge',value:1}:{kind:'item',item:items?.[0]||'ITEM_SS_TICKET',count:1};emit();render();};
  const input=(label,key,type)=>{const el=field(group,'条件 '+(index+1)+' '+label,type,row[key]);el.onchange=()=>{row[key]=type==='checkbox'?el.checked:type==='number'?Number(el.value):el.value;emit();};return el;};
  if(row.kind==='flag'){input('标记','flag','text');input('已设置','value','checkbox');}
  else if(row.kind==='var'){
   input('变量','var','text');const op=document.createElement('select');op.setAttribute('aria-label','条件 '+(index+1)+' 比较');for(const [id,label] of [['eq','='],['ne','≠'],['lt','<'],['le','≤'],['gt','>'],['ge','≥']])op.add(new Option(label,id));op.value=row.op;op.onchange=()=>{row.op=op.value;emit();};group.append(op);const n=input('数值','value','number');n.min=0;n.max=65535;n.step=1;
  }else{
   const item=input('道具','item','text'),list=document.createElement('datalist');list.id='ferry-requirement-items-'+(++requirementListId);for(const name of items||[])list.append(new Option(name,name));item.setAttribute('list',list.id);group.append(list);const n=input('数量','count','number');n.min=1;n.max=999;n.step=1;
  }
  const remove=document.createElement('button');remove.type='button';remove.textContent='删除条件 '+(index+1);remove.onclick=()=>{value.splice(index,1);emit();render();};group.append(remove);rows.append(group);
 });};
 add.onclick=()=>{value.push({kind:'flag',flag:'FLAG_STUDIO_FERRY_OPEN',value:true});emit();render();};render();return section;
}
export async function newFerryDialog({route,api,context,review,open}){
 const pending=await context(),metadata=await api('record?table=ferry-ports&id=0');let rows=await api('records?table=ferry-ports');const reserved=new Set(metadata.choices.retired||[]);
 for(const d of pending.drafts||[])if(d.table==='ferry-ports'){
  if(d.value?._studio_delete){rows=rows.filter(r=>r.id!==d.id);reserved.add(Number(d.id));}
  else{const row=rows.find(r=>r.id===d.id);if(row)row.label=d.value.name||row.label;else rows.push({id:d.id,label:d.value.name});}
 }
 const {dialog,form,status}=shell(route?'新建渡轮航线':'新建渡轮港口');
 if(route){
  const choose=label=>{const wrap=document.createElement('label'),input=document.createElement('select');wrap.textContent=label;input.setAttribute('aria-label',label);for(const r of rows)input.add(new Option(r.id+' · '+r.label,r.id));wrap.append(input);form.append(wrap);return input;};
  const origin=choose('起点港口'),destination=choose('终点港口');if(rows.length>1)destination.selectedIndex=1;
  const east=field(form,'向东航行','checkbox',true),number=field(form,'船号','number',1),both=field(form,'同时建立反向航线','checkbox',true);number.min=1;number.max=99;number.step=1;
  let requirements=[];const choices=await api('record?table=ferry-routes&id=0:1');dialog.append(ferryRequirementsEditor([],choices.choices.item,next=>requirements=next));const hint=document.createElement('p');hint.textContent='同时建立反向航线时，两方向使用相同开放条件；可分别打开航线调整。';dialog.append(hint);
  const preview=document.createElement('button');preview.textContent='预览新航线';preview.onclick=async()=>{preview.disabled=true;try{const options=requirements.length?{requirements}:{};const operations=[operation('ferry.route',origin.value+':'+destination.value,{eastbound:east.checked,number:Number(number.value),...options})];if(both.checked)operations.push(operation('ferry.route',destination.value+':'+origin.value,{eastbound:!east.checked,number:Number(number.value),...options}));const p=await api('content-preview',{plan:{summary:'配置渡轮航线',operations},context:await context()});review(p);dialog.close();}catch(e){status.textContent=e.message;}finally{preview.disabled=false;}};dialog.append(preview);
 }else{
  const next=Array.from({length:116},(_,i)=>i+11).find(id=>!reserved.has(id)&&!rows.some(r=>Number(r.id)===id))??127,id=field(form,'新港口编号','number',next),name=field(form,'新港口名称','text','NEW PORT'),map=field(form,'靠岸地图','text','PalletTown'),x=field(form,'靠岸 X','number',8),y=field(form,'靠岸 Y','number',10);id.min=11;id.max=126;id.step=1;for(const n of [x,y]){n.min=0;n.step=1;}
  const create=document.createElement('button');create.textContent='创建港口草稿';create.onclick=async()=>{create.disabled=true;try{const p=await api('content-preview',{plan:{operations:[operation('ferry.port',id.value,{changes:{name:name.value,map:map.value,x:Number(x.value),y:Number(y.value)}})]},context:await context()});const d=p.drafts.find(d=>d.table==='ferry-ports');if(d.before!==null)throw Error('港口编号已存在，请从列表编辑');for(const d of p.drafts)localStorage.setItem('firered.studio.draft.v1.'+d.table+'.'+d.id,JSON.stringify({value:d.value,revision:d.revision}));dialog.close();await open({table:'ferry-ports',id:id.value});}catch(e){status.textContent=e.message;}finally{create.disabled=false;}};dialog.append(create);
 }
 dialog.showModal();return dialog;
}
export async function ferryCaptainDialog({id,value,api,context,review}){
 const pending=await context(),events=pending.drafts?.find(d=>d.table==='events'&&d.id===value.map)?.value||(await api('record?table=events&id='+encodeURIComponent(value.map))).value;
 const {dialog,form,status}=shell('绑定渡轮船员');
 const wrap=document.createElement('label'),npc=document.createElement('select');wrap.textContent='船员 NPC';npc.setAttribute('aria-label','船员 NPC');for(const n of events.objects||[])npc.add(new Option(n.local_id,n.local_id));wrap.append(npc);form.append(wrap);
 const script=field(form,'船员脚本标识','text','Studio_FerryCaptain_'+id),question=field(form,'出发提示','text','Where would you like to sail?$'),cancel=field(form,'取消提示','text','Come back any time!$');
 const preview=document.createElement('button');preview.textContent='预览船员绑定';preview.disabled=!npc.options.length;if(preview.disabled)status.textContent='先在靠岸地图中创建船员 NPC，再绑定此剧情。';preview.onclick=async()=>{preview.disabled=true;try{const label=script.value,q=label+'_Question',c=label+'_CancelText',p=await api('content-preview',{plan:{summary:'绑定港口 '+id+' 的渡轮船员',operations:[operation('text.create',q,{value:question.value}),operation('text.create',c,{value:cancel.value}),operation('script.ferry',label,{origin:id,question:q,cancel:c}),operation('npc.bind-script',value.map,{local_id:npc.value,script:label})]},context:await context()});review(p);dialog.close();}catch(e){status.textContent=e.message;}finally{preview.disabled=false;}};dialog.append(preview);dialog.showModal();return dialog;
}
