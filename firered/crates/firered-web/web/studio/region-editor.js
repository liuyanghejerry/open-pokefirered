// Two views share map identities: physical map connections and the player's atlas.
export function regionPlacement(positions,nodes,map,preferred){
 const lookup=new Map(nodes.map(n=>[n.id,n]));const boxes=Object.entries(positions).map(([id,p])=>({...p,...lookup.get(id)})).filter(n=>Number.isFinite(n.width)&&Number.isFinite(n.height));
 const start={x:Math.max(-10000,Math.min(10000,Math.round(preferred.x))),y:Math.max(-10000,Math.min(10000,Math.round(preferred.y)))};
 const sx=Math.max(32,map.width+4),sy=Math.max(32,map.height+4);
 for(let ring=0;ring<=40;ring++)for(let dy=-ring;dy<=ring;dy++)for(let dx=-ring;dx<=ring;dx++){
  if(Math.max(Math.abs(dx),Math.abs(dy))!==ring)continue;const p={x:start.x+dx*sx,y:start.y+dy*sy};if(Math.abs(p.x)>10000||Math.abs(p.y)>10000)continue;
  if(!boxes.some(b=>p.x< b.x+b.width+2&&p.x+map.width+2>b.x&&p.y<b.y+b.height+2&&p.y+map.height+2>b.y))return p;
 }
 throw Error('附近没有足够空位，请平移到空白处再放置地图');
}
export function createRegionEditor({container,api,message,openMap,newMap,header,onContextChange}) {
 const copy=v=>structuredClone(v), eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
 const dirs={up:'上',down:'下',left:'左',right:'右'}, opposite={up:'down',down:'up',left:'right',right:'left'};
 let mode='regions', documents={}, nodes=[], selected=null, active='kanto', view={x:30,y:30,z:2}, drag=null, tool='select', brush=1, loading=false;
 const images=new Map(), pending=new Set();let imageJobs=0,previewEpoch=0,savedNodes=[],draftSignature="";
 const mapDrafts=new Map(),eventDrafts=new Map();let assetDrafts=[];
 const el=(tag,text,cls)=>{const e=document.createElement(tag);if(text!==undefined)e.textContent=text;if(cls)e.className=cls;return e;};
 const button=(text,fn,id)=>{const b=el('button',text);if(id)b.id=id;b.onclick=async()=>{try{await fn();}catch(e){message(e.message);}};return b;};
 const input=(value,type='text')=>{const e=el('input');e.type=type;e.value=value;return e;};
 const field=(text,control)=>{control.setAttribute('aria-label',text);const l=el('label',undefined,'region-field');l.append(el('span',text),control);return l;};
 const select=items=>{const s=el('select');for(const [value,label] of items){const o=el('option',label);o.value=value;s.append(o);}return s;};
 const tabs=el('div',undefined,'region-tabs');tabs.setAttribute('role','tablist');
 for(const [id,label]of [['regions','地图拼接总览'],['world-maps','玩家地区大地图']]){const b=button(label,()=>switchMode(id));b.dataset.mode=id;b.setAttribute('role','tab');tabs.append(b);}
 const toolbar=el('div',undefined,'region-toolbar'), body=el('div',undefined,'region-body'), stage=el('div',undefined,'region-stage'), canvas=el('canvas'), inspector=el('aside',undefined,'region-inspector');
 canvas.id='region-canvas';canvas.tabIndex=0;canvas.setAttribute('aria-label','区域地图画布');stage.append(canvas);body.append(stage,inspector);
 const hint=el('p',undefined,'region-hint');container.replaceChildren(tabs,toolbar,hint,body);
 const doc=()=>documents[mode], region=()=>doc()?.value.regions.find(r=>r.id===active), node=id=>nodes.find(n=>n.id===id);
 const key=()=>`firered.studio.region-draft.v1.${mode}`;
 const sourceLinks=(all,id)=>all.filter(l=>l.source===id);
 const sameLinks=(a,b)=>JSON.stringify(a.map(r=>JSON.stringify([r.source,r.direction,r.target??null,r.offset])).sort())===JSON.stringify(b.map(r=>JSON.stringify([r.source,r.direction,r.target??null,r.offset])).sort());
 const asLinks=(id,rows)=>rows.map(r=>({source:id,target:r.map_name,direction:r.direction,offset:r.offset}));
 function currentLinks(){const d=doc();let result=copy(d.value.links||[]);for(const [id,events]of eventDrafts){if(!Array.isArray(events.connections)||Object.hasOwn(d.connectionBases||{},id)||!sameLinks(sourceLinks(d.value.links||[],id),sourceLinks(d.baseline.links||[],id)))continue;result=result.filter(l=>l.source!==id).concat(asLinks(id,events.connections));}return result;}
 const historySnapshot=()=>({value:copy(doc().value),warpBases:copy(doc().warpBases||{}),connectionBases:copy(doc().connectionBases||{})});
 function sync(){
   const d=doc();if(!d)return;d.dirty=!eq(d.value,d.baseline)||Object.entries(d.connectionBases||{}).some(([id,base])=>!sameLinks(sourceLinks(d.value.links||[],id),asLinks(id,base)));
   if(!container.hidden){header.save.disabled=!d.dirty||loading;header.undo.disabled=!d.undo.length;header.redo.disabled=!d.redo.length;header.dirty.textContent=d.dirty?'区域草稿 · 未保存':'区域已保存';}
   try{if(d.dirty)localStorage.setItem(key(),JSON.stringify({value:d.value,revision:d.revision,warp_bases:d.warpBases||{},connection_bases:d.connectionBases||{}}));else localStorage.removeItem(key());}catch{message('草稿存储空间不足，请导出或保存');}
 }
 function begin(){doc().undo.push(historySnapshot());if(doc().undo.length>60)doc().undo.shift();doc().redo=[];}
 function edit(fn){begin();fn();sync();renderInspector();draw();}
 function download(value,name){const a=el('a');a.href=URL.createObjectURL(new Blob([JSON.stringify(value,null,2)],{type:'application/json'}));a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);}
 function refreshDrafts(){
   const snapshots=[];mapDrafts.clear();eventDrafts.clear();assetDrafts=[];nodes=copy(savedNodes);
   for(const key of Object.keys(localStorage)){if(key.endsWith('.conflict'))continue;try{
     const d=JSON.parse(localStorage.getItem(key));if(!d?.value||d.value._studio_delete)continue;
     if(key.startsWith('firered.studio.draft.v1.maps.')){const id=key.slice('firered.studio.draft.v1.maps.'.length);if(!Number.isInteger(d.value.width)||!Number.isInteger(d.value.height))continue;mapDrafts.set(id,copy(d.value));snapshots.push([key,d.value]);const existing=nodes.find(n=>n.id===id),template=nodes.find(n=>n.id===d.value.template_map);if(existing)Object.assign(existing,{width:d.value.width,height:d.value.height,pendingEdit:true});else if(d.revision==='new'&&template)nodes.push({...template,id,width:d.value.width,height:d.value.height,custom:true,draft:true,pendingEdit:true,connections:[],warps:[]});}
     else if(key.startsWith('firered.studio.draft.v1.events.')){const id=key.slice('firered.studio.draft.v1.events.'.length);eventDrafts.set(id,copy(d.value));snapshots.push([key,d.value]);const n=nodes.find(n=>n.id===id);if(n)n.pendingEdit=true;}
     else if(key.startsWith('firered.studio.pixel.v1.')){assetDrafts.push(copy(d.value));snapshots.push([key,d.value]);}
   }catch{}}
   for(const n of nodes){const events=eventDrafts.get(n.id);if(events){n.warps=copy(events.warps||[]);n.connections=copy(events.connections||[]);}}
   const signature=JSON.stringify(snapshots.sort((a,b)=>a[0].localeCompare(b[0])));if(signature!==draftSignature){draftSignature=signature;images.clear();previewEpoch++;}
 }
 async function read(force=false){
   if(doc()&&!force){refreshDrafts();return;}const data=await api(mode);if(data.nodes){savedNodes=copy(data.nodes);images.clear();previewEpoch++;}refreshDrafts();
   documents[mode]={...data,baseline:copy(data.value),undo:[],redo:[],dirty:false,warpBases:{},connectionBases:{}};
   try{const draft=JSON.parse(localStorage.getItem(key())||'null');if(draft){if(draft.revision===data.revision){doc().value=draft.value;doc().warpBases=copy(draft.warp_bases||{});doc().connectionBases=copy(draft.connection_bases||{});message('已恢复区域草稿');}else{localStorage.setItem(key()+'.conflict',JSON.stringify(draft));message('项目已变化，旧区域草稿保留为冲突备份，可导出');}}}catch{}
 }
 async function switchMode(id){mode=id;await read();if(!region())active=doc().value.regions[0].id;selected=null;tool='select';renderToolbar();renderInspector();fit();sync();}
 function focusMap(id){
   const owner=doc().value.regions.find(r=>Object.hasOwn(r.positions,id)),n=node(id);if(!owner||!n)return;
   selected=id;if(active!==owner.id){active=owner.id;renderToolbar();}size();const p=owner.positions[id];
   view.z=Math.max(.65,Math.min(16,(canvas.width-64)/Math.max(1,n.width),(canvas.height-64)/Math.max(1,n.height)));
   view.x=canvas.width/2-(p.x+n.width/2)*view.z;view.y=canvas.height/2-(p.y+n.height/2)*view.z;
   const find=toolbar.querySelector('#region-search');if(find)find.value=id;renderInspector();draw();
 }
 function renderToolbar(){
   for(const b of tabs.children){const on=b.dataset.mode===mode;b.classList.toggle('active',on);b.setAttribute('aria-selected',String(on));}
   toolbar.replaceChildren();const regions=select(doc().value.regions.map(r=>[r.id,r.name]));regions.id='region-select';regions.value=active;regions.onchange=()=>{active=regions.value;selected=null;renderToolbar();renderInspector();fit();};toolbar.append(field('区域',regions));
   const rename=input(region().name);rename.setAttribute('aria-label','区域名称');rename.onchange=()=>{edit(()=>region().name=rename.value);renderToolbar();};toolbar.append(rename);
   if(mode==='regions'){
     const find=input('','search');find.id='region-search';find.placeholder='定位地图…';find.setAttribute('list','region-map-list');
     const list=el('datalist');list.id='region-map-list';for(const id of doc().value.regions.flatMap(r=>Object.keys(r.positions))){const o=el('option');o.value=id;list.append(o);}
     find.value=selected||'';find.oninput=()=>focusMap(find.value);find.onchange=()=>{if(selected!==find.value)focusMap(find.value);};find.onkeydown=e=>{if(e.key==='Enter'){e.preventDefault();focusMap(find.value);}};
     const indoor=input('','checkbox');indoor.id='region-interiors';indoor.checked=Boolean(doc().interiors);indoor.onchange=()=>{doc().interiors=indoor.checked;fit();};toolbar.append(find,list,field('显示室内地图',indoor),button('＋ 新建地图',newMap,'region-new-map'));
     const placed=new Set(doc().value.regions.flatMap(r=>Object.keys(r.positions))),unplaced=nodes.filter(n=>!placed.has(n.id));
     if(unplaced.length){const pending=select(unplaced.map(n=>[n.id,n.id+(n.draft?' · 未保存':'')]));pending.id='region-unplaced';toolbar.append(field('待放置地图',pending),button('放入当前区域',()=>{
       const n=node(pending.value);if(!n||doc().value.regions.some(r=>Object.hasOwn(r.positions,n.id)))throw Error('地图已放置，请重新选择');
       const anchor=selected&&region().positions[selected],a=node(selected),preferred=anchor?{x:anchor.x+a.width+4,y:anchor.y}:{x:(canvas.width/2-view.x)/view.z-n.width/2,y:(canvas.height/2-view.y)/view.z-n.height/2};
       const position=regionPlacement(region().positions,nodes,n,preferred);edit(()=>{region().positions[n.id]=position;selected=n.id;});renderToolbar();focusMap(n.id);message('地图已放入区域草稿；可拖动或修改坐标，再用保存全部草稿一起保存。');
     },'region-place-map'));}

   }else{
     const tools=select([['select','选择 / 移动地点'],['paint','绘制底图']]);tools.id='world-tool';tools.value=tool;tools.onchange=()=>{tool=tools.value;};
     const colors=select([['0','水面'],['1','陆地'],['2','沙地'],['3','山地 / 森林'],['4','雪地']]);colors.id='world-brush';colors.value=String(brush);colors.onchange=()=>brush=Number(colors.value);
     toolbar.append(tools,colors,button('＋ 地点',()=>{let i=1;while(doc().value.regions.some(r=>r.locations.some(l=>l.id===`PLACE_${i}`)))i++;edit(()=>{region().locations.push({id:`PLACE_${i}`,name:`NEW PLACE ${i}`,x:0,y:0,width:1,height:1,kind:'landmark',maps:[]});selected=`PLACE_${i}`;});},'world-add-location'));
   }
   toolbar.append(button('适应画布',fit),button('−',()=>zoom(.8)),button('＋',()=>zoom(1.25)),button('导出草稿',()=>download({value:doc().value,revision:doc().revision},`${mode}.json`)),button('重新载入',async()=>{if(doc().dirty&&!confirm('丢弃当前区域草稿并重新载入？'))return;localStorage.removeItem(key());await read(true);selected=null;if(!region())active=doc().value.regions[0].id;renderToolbar();renderInspector();fit();sync();}));
   if(localStorage.getItem(key()+'.conflict'))toolbar.append(button('导出冲突备份',()=>download(JSON.parse(localStorage.getItem(key()+'.conflict')),`${mode}-conflict.json`)));
   hint.textContent=mode==='regions'?'拖动地图排列，双击打开；中键 / 空白处拖动平移，滚轮缩放。移动布局不会修改通路，连接需在右侧明确设置。预览包含未保存的地图、NPC和像素草稿，保存并构建后才进入游戏。':'20 × 15 格底图，与游戏 Town Map 共用数据。选择地点可移动、调整范围并绑定游戏地图；可为地点配置飞行落点。';
 }
 function visible(){const r=region();return mode==='regions'?Object.entries(r.positions).filter(([id])=>doc().interiors||node(id)?.outdoors||id===selected).map(([id,p])=>({...p,...node(id)})):r.locations;}
 function size(){const r=stage.getBoundingClientRect();canvas.width=Math.max(100,Math.floor(r.width));canvas.height=Math.max(100,Math.floor(r.height));}
 function fit(){size();const items=mode==='regions'?visible():[{x:0,y:0,width:20,height:15}];if(!items.length)return draw();const x=Math.min(...items.map(p=>p.x)),y=Math.min(...items.map(p=>p.y)),w=Math.max(...items.map(p=>p.x+p.width))-x,h=Math.max(...items.map(p=>p.y+p.height))-y;view.z=Math.min((canvas.width-50)/Math.max(1,w),(canvas.height-50)/Math.max(1,h),mode==='regions'?6:40);view.x=(canvas.width-w*view.z)/2-x*view.z;view.y=(canvas.height-h*view.z)/2-y*view.z;draw();}
 function zoom(f){const x=canvas.width/2,y=canvas.height/2,old=view.z;view.z=Math.max(.1,Math.min(70,view.z*f));view.x=x-(x-view.x)*view.z/old;view.y=y-(y-view.y)*view.z/old;draw();}
 async function thumbnail(id){
   const epoch=previewEpoch,key=epoch+':'+id;
   if(images.has(id)||pending.has(key)||imageJobs>=3)return;
   pending.add(key);imageJobs++;
   try{const value=mapDrafts.get(id),events=eventDrafts.get(id);const data=value||events||assetDrafts.length?await api('map-draft-thumbnail',{id,...(value?{value}:{}),...(events?{events}:{}),bundles:assetDrafts}):await api('map-thumbnail?id='+encodeURIComponent(id)),img=new Image();img.src=data.image;await img.decode();if(epoch===previewEpoch)images.set(id,img);}
   catch{if(epoch===previewEpoch)images.set(id,null);}
   finally{pending.delete(key);imageJobs--;if(!container.hidden)draw();}
 }
 function draw(){
   if(!doc()||!region())return;const c=canvas.getContext('2d');c.imageSmoothingEnabled=false;c.fillStyle='#101b24';c.fillRect(0,0,canvas.width,canvas.height);c.save();c.translate(view.x,view.y);c.scale(view.z,view.z);c.lineWidth=1/view.z;
   if(mode==='world-maps'){
     const r=region();for(let i=0;i<r.cells.length;i++){c.fillStyle=doc().palette[r.cells[i]];c.fillRect(i%20,Math.floor(i/20),1,1);}c.strokeStyle='#122c352b';for(let x=0;x<=20;x++){c.beginPath();c.moveTo(x,0);c.lineTo(x,15);c.stroke();}for(let y=0;y<=15;y++){c.beginPath();c.moveTo(0,y);c.lineTo(20,y);c.stroke();}
     for(const l of r.locations){c.fillStyle=l.kind==='city'?'#d4664e':l.kind==='route'?'#e7ca72':'#536777';for(let y=0;y<l.height;y++)for(let x=0;x<l.width;x++)c.fillRect(l.x+x+.125,l.y+y+.125,.75,.75);if(l.id===selected){c.strokeStyle='#fff';c.lineWidth=2/view.z;c.strokeRect(l.x,l.y,l.width,l.height);}}
   }else{
     const items=visible(),ids=new Set(items.map(n=>n.id));
     for(const n of items){const sx=n.x*view.z+view.x,sy=n.y*view.z+view.y;if(sx>canvas.width||sy>canvas.height||sx+n.width*view.z<0||sy+n.height*view.z<0)continue;
       c.fillStyle=n.custom?'#38564f':'#263e4b';c.fillRect(n.x,n.y,n.width,n.height);
       const image=images.get(n.id);if(image)c.drawImage(image,n.x,n.y,n.width,n.height);else if(view.z>=.65&&(!n.draft||mapDrafts.has(n.id)))thumbnail(n.id);
       c.strokeStyle=n.id===selected?'#ffda8b':'#739291';c.lineWidth=(n.id===selected?3:1)/view.z;c.strokeRect(n.x,n.y,n.width,n.height);
       if(view.z>.55||n.id===selected){const label=(n.pendingEdit?'草稿 · ':'')+n.id;const size=11/view.z;c.font=`${size}px sans-serif`;c.fillStyle='#08151ce6';c.fillRect(n.x,n.y,Math.min(n.width,c.measureText(label).width),size*1.3);c.fillStyle='#e4f4f5';c.save();c.beginPath();c.rect(n.x,n.y,n.width,n.height);c.clip();c.fillText(label,n.x,n.y+size);c.restore();}
     }
     if(selected&&ids.has(selected)){const a=node(selected),p=region().positions[selected];
       for(const l of currentLinks().filter(l=>l.source===selected&&ids.has(l.target))){const b=node(l.target),q=region().positions[l.target];c.strokeStyle='#ffcb72';c.lineWidth=2/view.z;c.beginPath();c.moveTo(p.x+a.width/2,p.y+a.height/2);c.lineTo(q.x+b.width/2,q.y+b.height/2);c.stroke();}
       c.setLineDash([5/view.z,4/view.z]);for(const w of warps(selected)){const q=region().positions[w.dest_map_name],b=node(w.dest_map_name);if(!q||!b||!ids.has(b.id))continue;c.strokeStyle='#a7dbed';c.beginPath();c.moveTo(p.x+w.x,p.y+w.y);c.lineTo(q.x+b.width/2,q.y+b.height/2);c.stroke();}c.setLineDash([]);
     }
   }
   c.restore();canvas.dataset.zoom=String(view.z);canvas.dataset.selectedMap=mode==='regions'?(selected||''):'';canvas.dataset.pendingMaps=String(nodes.filter(n=>n.draft).length);canvas.dataset.draftPreviewCount=String(mode==='regions'?visible().filter(n=>n.pendingEdit).length:0);canvas.dataset.previewCount=String(mode==='regions'?visible().filter(n=>images.get(n.id)).length:0);
 }
 function warps(id){return doc().value.warps?.[id]||node(id)?.warps||[];}
 function mapSelect(value){const s=select(nodes.map(n=>[n.id,n.id]));s.value=value||nodes[0]?.id;return s;}
 function renderInspector(){
   onContextChange?.();
   inspector.replaceChildren(el('h2',mode==='regions'?'地图与连接':'地点与绑定'));
   if(!selected){inspector.append(el('p','在画布中选择地图或地点。'));
     const id=input(''),name=input('');id.placeholder='region_id';name.placeholder='区域名称';inspector.append(field('新区域标识',id),field('新区域名称',name),button('创建区域',()=>{if(!/^[A-Za-z0-9_-]{1,80}$/.test(id.value)||!name.value||doc().value.regions.some(r=>r.id===id.value))throw Error('填写唯一标识和区域名称');edit(()=>{doc().value.regions.push(mode==='regions'?{id:id.value,name:name.value,positions:{}}:{id:id.value,name:name.value,width:20,height:15,cells:Array(300).fill(0),locations:[]});active=id.value;});renderToolbar();fit();}));return;}
   if(mode==='world-maps'){worldInspector();return;}
   const n=node(selected),p=region().positions[selected];if(!n||!p){selected=null;return renderInspector();}
   inspector.append(el('h3',n.id),el('p',`${n.width} × ${n.height} 格`),button('打开地图',()=>openMap(n.id)),button('编辑 NPC / 事件 / 对话',()=>openMap(n.id,true)));
   const x=input(p.x,'number'),y=input(p.y,'number');x.onchange=()=>edit(()=>p.x=Number(x.value));y.onchange=()=>edit(()=>p.y=Number(y.value));inspector.append(field('布局 X',x),field('布局 Y',y));
   const membership=select(doc().value.regions.map(r=>[r.id,r.name]));membership.value=active;membership.onchange=()=>edit(()=>{const r=doc().value.regions.find(r=>r.id===membership.value);r.positions[selected]=copy(p);delete region().positions[selected];active=r.id;renderToolbar();fit();});inspector.append(field('所属区域',membership));
   inspector.append(el('h3','边界通路'));
   for(const l of currentLinks().filter(l=>l.source===selected)){const row=el('div',undefined,'region-link');row.append(el('span',`${dirs[l.direction]} → ${l.target||'动态'} (${l.offset})`),button('移除',()=>edit(()=>unlink(l.source,l.direction))));inspector.append(row);}
   const target=mapSelect(doc().lastTarget),dir=select(Object.entries(dirs)),offset=input(0,'number'),both=input('','checkbox');both.checked=true;
   inspector.append(field('目标地图',target),field('方向',dir),field('沿边偏移（格）',offset),field('同时建立反向通路',both),button('从布局取偏移',()=>{const q=region().positions[target.value];if(!q)throw Error('目标不在当前区域');offset.value=String(dir.value==='up'||dir.value==='down'?q.x-p.x:q.y-p.y);}),button('连接并对齐',()=>{
     const b=node(target.value),d=dir.value,o=Number(offset.value),axis=d==='up'||d==='down'?'width':'height';if(!b||b.id===n.id||!Number.isInteger(o)||Math.abs(o)>255||o>=n[axis]||o+b[axis]<=0)throw Error('边界没有重叠或偏移无效');
     if(!region().positions[b.id])throw Error('先将两张地图移入同一区域');
     edit(()=>{unlink(n.id,d);if(both.checked)unlink(b.id,opposite[d]);doc().value.links.push({source:n.id,target:b.id,direction:d,offset:o});if(both.checked)doc().value.links.push({source:b.id,target:n.id,direction:opposite[d],offset:-o});const q=region().positions[b.id];q.x=d==='left'?p.x-b.width:d==='right'?p.x+n.width:p.x+o;q.y=d==='up'?p.y-b.height:d==='down'?p.y+n.height:p.y+o;doc().lastTarget=b.id;});
   },'region-connect'));
   inspector.append(el('h3','出入口'));
   warps(n.id).forEach((w,i)=>{const row=el('div',undefined,'region-link');row.append(el('span',`#${i} (${w.x}, ${w.y}) → ${w.dest_map_name||'动态'} #${w.dest_warp_id}`),button('编辑',()=>warpEditor(n.id,i)));inspector.append(row);});
   inspector.append(button('＋ 新增双向出入口',()=>warpEditor(n.id,null)));
 }
 function unlink(source,direction){
   const d=doc(),links=currentLinks(),l=links.find(l=>l.source===source&&l.direction===direction);
   for(const id of [source,l?.target].filter(id=>node(id))){if(!Object.hasOwn(d.connectionBases,id))d.connectionBases[id]=copy(node(id).connections||[]);}
   d.value.links=links.filter(a=>!(a.source===source&&a.direction===direction)&&!(l&&a.source===l.target&&a.target===source&&a.direction===opposite[direction]&&a.offset===-l.offset));
 }
 function warpEditor(id,index){
   const current=index===null?{x:0,y:0,elevation:0,dest_warp_id:0}:warps(id)[index];const box=el('div',undefined,'warp-edit');inspector.querySelector('.warp-edit')?.remove();
   const target=mapSelect(current.dest_map_name),x=input(current.x,'number'),y=input(current.y,'number'),elevation=input(current.elevation,'number'),tx=input(0,'number'),ty=input(0,'number'),dest=input(current.dest_warp_id,'number');
   box.append(el('h3',index===null?'新建双向入口':'修改入口'),field('本图 X',x),field('本图 Y',y),field('入口高度（0 = 任意）',elevation),field('目标地图',target));
   if(index===null)box.append(field('目标 X',tx),field('目标 Y',ty));else box.append(field('目标入口编号（从 0 开始）',dest));
   box.append(button('应用到草稿',()=>{
     const a=node(id),b=node(target.value),xx=Number(x.value),yy=Number(y.value),ex=Number(elevation.value),bx=Number(tx.value),by=Number(ty.value),di=Number(dest.value);
     if(![xx,yy,ex,bx,by,di].every(Number.isInteger)||xx<0||yy<0||xx>=a.width||yy>=a.height||ex<0||ex>15||!b)throw Error('入口坐标 / 高度无效');
     if(index===null&&(a.id===b.id||bx<0||by<0||bx>=b.width||by>=b.height))throw Error('双向入口目标坐标无效');
     if(index!==null&&(di<0||di>=warps(b.id).length))throw Error('目标入口编号不存在');
     edit(()=>{for(const name of [id,...(index===null?[b.id]:[])])if(!Object.hasOwn(doc().value.warps||{},name))doc().warpBases[name]=copy(node(name)?.warps||[]);doc().value.warps??={};const wa=copy(warps(id)),wb=copy(warps(b.id));if(index===null){const ai=wa.length,bi=wb.length;wa.push({x:xx,y:yy,elevation:ex,dest_map_name:b.id,dest_warp_id:bi});wb.push({x:bx,y:by,elevation:ex,dest_map_name:id,dest_warp_id:ai});doc().value.warps[b.id]=wb;}else wa[index]={...wa[index],x:xx,y:yy,elevation:ex,dest_map_name:b.id,dest_warp_id:di};doc().value.warps[id]=wa;});message('出入口已加入区域草稿；入口格应使用可通行的门或阶梯图块。');
   }));inspector.append(box);box.scrollIntoView({block:'nearest'});
 }
 function worldInspector(){
   const l=region().locations.find(l=>l.id===selected);if(!l){selected=null;return renderInspector();}
   inspector.append(el('h3',l.id));const name=input(l.name),kind=select([['city','城镇'],['route','道路'],['landmark','地标']]);name.onchange=()=>edit(()=>l.name=name.value);kind.value=l.kind;kind.onchange=()=>edit(()=>l.kind=kind.value);inspector.append(field('显示名称',name),field('类型',kind));
   for(const [k,label]of [['x','X'],['y','Y'],['width','宽'],['height','高']]){const n=input(l[k],'number');n.onchange=()=>{const v=Number(n.value),candidate={...l,[k]:v};if(!Number.isInteger(v)||candidate.x<0||candidate.y<0||candidate.width<1||candidate.height<1||candidate.x+candidate.width>20||candidate.y+candidate.height>15){message('地点范围应在 20 × 15 格以内');n.value=l[k];return;}edit(()=>l[k]=v);};inspector.append(field(label,n));}
   inspector.append(el('h3','关联的游戏地图'));
   for(const id of l.maps){const row=el('div',undefined,'region-link');row.append(button(id,()=>openMap(id)),button('解除',()=>edit(()=>l.maps=l.maps.filter(m=>m!==id))));inspector.append(row);}
   const bind=mapSelect();inspector.append(bind,button('绑定地图',()=>{const id=bind.value,existing=doc().value.regions.flatMap(r=>r.locations).find(a=>a.maps.includes(id));if(existing)throw Error(`此地图已绑定 ${existing.name}，请先解除`);edit(()=>l.maps.push(id));}));
   inspector.append(el('h3','飞行落点'));
   const flyEnabled=input('','checkbox');flyEnabled.checked=Boolean(l.fly);flyEnabled.disabled=!l.maps.length;flyEnabled.onchange=()=>edit(()=>{if(flyEnabled.checked){if(!l.maps.length)throw Error('请先绑定目标地图');l.fly={map:l.maps[0],x:0,y:0};}else delete l.fly;});inspector.append(field('自定义飞行落点',flyEnabled));
   if(l.fly){const target=select(l.maps.map(id=>[id,id]));target.value=l.fly.map;target.onchange=()=>edit(()=>l.fly.map=target.value);inspector.append(field('降落地图',target));for(const [key,label] of [['x','降落 X'],['y','降落 Y']]){const n=input(l.fly[key],'number');n.onchange=()=>edit(()=>l.fly[key]=Number(n.value));inspector.append(field(label,n));}inspector.append(button('打开降落地图',()=>openMap(l.fly.map)));}
   inspector.append(el('p','坐标使用地图格数，保存时检查边界和阻挡。关闭自定义落点后，原生地点恢复默认落点，新地点取消飞行。'));
   const remove=button('删除地点',()=>edit(()=>{region().locations=region().locations.filter(a=>a!==l);selected=null;}));remove.disabled=(doc().protected_locations||[]).includes(l.id);inspector.append(remove);
   inspector.append(el('p','室内地图优先使用显式绑定，其次按所属城镇名称匹配。原生飞行地点的 ID 保持稳定，不能删除；落点可显式调整。'));
 }
 function point(e){const r=canvas.getBoundingClientRect();return {x:(e.clientX-r.left-view.x)/view.z,y:(e.clientY-r.top-view.y)/view.z};}
 canvas.onpointerdown=e=>{if(!doc())return;canvas.focus();canvas.setPointerCapture(e.pointerId);const p=point(e),hit=visible().slice().reverse().find(n=>p.x>=n.x&&p.x<n.x+n.width&&p.y>=n.y&&p.y<n.y+n.height);
   if(e.button===1||e.button===2){drag={kind:'pan',client:[e.clientX,e.clientY],view:{...view}};return;}
   if(mode==='world-maps'&&tool==='paint'){begin();drag={kind:'paint',last:p};paint(p,p);return;}
   if(hit){selected=hit.id;const position=mode==='regions'?region().positions[selected]:hit;drag={kind:'move',start:p,position:{x:position.x,y:position.y},changed:false};renderInspector();draw();}else{selected=null;drag={kind:'pan',client:[e.clientX,e.clientY],view:{...view}};renderInspector();draw();}
 };
 function paint(a,b){const steps=Math.max(1,Math.ceil(Math.max(Math.abs(a.x-b.x),Math.abs(a.y-b.y))*2));for(let i=0;i<=steps;i++){const x=Math.floor(a.x+(b.x-a.x)*i/steps),y=Math.floor(a.y+(b.y-a.y)*i/steps);if(x>=0&&y>=0&&x<20&&y<15)region().cells[y*20+x]=brush;}draw();}
 canvas.onpointermove=e=>{if(!drag)return;const p=point(e);if(drag.kind==='pan'){view.x=drag.view.x+e.clientX-drag.client[0];view.y=drag.view.y+e.clientY-drag.client[1];draw();return;}if(drag.kind==='paint'){paint(drag.last,p);drag.last=p;return;}
   const dx=Math.round(p.x-drag.start.x),dy=Math.round(p.y-drag.start.y);if(!dx&&!dy&&!drag.changed)return;if(!drag.changed){begin();drag.changed=true;}const n=mode==='regions'?region().positions[selected]:region().locations.find(l=>l.id===selected);n.x=Math.round(Math.max(mode==='regions'?-10000:0,Math.min(mode==='regions'?10000:20-n.width,drag.position.x+dx)));n.y=Math.round(Math.max(mode==='regions'?-10000:0,Math.min(mode==='regions'?10000:15-n.height,drag.position.y+dy)));draw();
 };
 function finish(){if(!drag)return;drag=null;sync();renderInspector();}
 canvas.onpointerup=finish;canvas.onpointercancel=finish;canvas.oncontextmenu=e=>e.preventDefault();canvas.ondblclick=()=>{if(mode==='regions'&&selected)openMap(selected);};canvas.onwheel=e=>{e.preventDefault();zoom(e.deltaY<0?1.15:1/1.15);};
 new ResizeObserver(()=>{if(!container.hidden){size();draw();}}).observe(stage);
 function rebaseSaved(records,values,editing=true){let changed=false;for(const saved of records){const d=documents[saved.table],sent=values.find(v=>v.table===saved.table&&v.id===saved.id);if(d&&sent&&d.revision===sent.revision){d.revision=saved.revision;d.baseline=copy(sent.value);if(!editing||saved.table!==mode){d.value=copy(sent.value);d.warpBases={};d.connectionBases={};d.undo=[];d.redo=[];}changed=changed||saved.table===mode;}}if(changed)sync();}
 async function save(){if(!doc()||loading)return;if(mode==='regions'&&(mapDrafts.size||eventDrafts.size||assetDrafts.length)){message('区域含关联地图、事件或像素草稿；请使用顶部“保存全部草稿”一起保存。');return;}loading=true;sync();const d=doc(),saved=copy(d.value),which=mode;try{const result=await api('save-'+which,{value:saved,revision:d.revision});d.revision=result.revision;d.baseline=copy(result.value);if(eq(d.value,saved)){d.value=copy(result.value);d.warpBases={};d.connectionBases={};}if(result.nodes){savedNodes=copy(result.nodes);refreshDrafts();images.clear();previewEpoch++;}message('区域已保存；构建试玩后游戏使用新的连接、出入口或地区大地图。');}catch(e){message(e.message);}finally{loading=false;sync();draw();}}
 function undo(redo=false){const d=doc(),from=redo?d.redo:d.undo,to=redo?d.undo:d.redo;if(!from.length)return;to.push(historySnapshot());const snapshot=from.pop();d.value=snapshot.value;d.warpBases=snapshot.warpBases;d.connectionBases=snapshot.connectionBases;if(!region())active=d.value.regions[0].id;selected=null;sync();renderToolbar();renderInspector();draw();}
 const context=()=>doc()?{table:mode,id:'overview',region_id:active,selected,value:copy(doc().value),revision:doc().revision,warp_bases:copy(doc().warpBases||{}),connection_bases:copy(doc().connectionBases||{})}:null;
 async function assistantVisual(){
   if(!doc()||!region()||container.hidden||drag)throw Error('请先打开区域画布并完成当前操作。');
   refreshDrafts();
   const signature=()=>JSON.stringify([context(),active,selected,view,canvas.width,canvas.height,draftSignature,Boolean(drag)]),before=signature(),snapshot=context();
   if(canvas.width>2048||canvas.height>2048)throw Error('区域视口过大，请缩小窗口后重新附图。');
   const items=mode==='regions'?visible().filter(n=>n.x*view.z+view.x<canvas.width&&n.y*view.z+view.y<canvas.height&&(n.x+n.width)*view.z+view.x>0&&(n.y+n.height)*view.z+view.y>0):[];
   if(items.length>128)throw Error('视口内地图过多，请放大到需要调整的区域后重新附图。');
   const deadline=Date.now()+20000;
   while(items.some(n=>!images.get(n.id))){
     if(items.some(n=>images.has(n.id)&&!images.get(n.id)))throw Error('区域地图预览未能加载，请重新载入后再附图。');
     if(Date.now()>deadline)throw Error('区域地图预览仍在加载，请稍后重新附图。');
     await Promise.race([Promise.all(items.filter(n=>!images.has(n.id)).map(n=>thumbnail(n.id))),new Promise(resolve=>setTimeout(resolve,200))]);
     await new Promise(resolve=>setTimeout(resolve,30));refreshDrafts();
     if(signature()!==before)throw Error('区域视口或关联草稿已变化，请重新附图。');
   }
   draw();if(signature()!==before)throw Error('区域视口或关联草稿已变化，请重新附图。');
   return {kind:mode==='regions'?'region':'world',id:'overview',value:snapshot.value,region_id:active,selected,viewport:{...copy(view),width:canvas.width,height:canvas.height},...(mode==='regions'?{maps:items.map(({id,x,y,width,height})=>({id,x,y,width,height}))}:{}),image:canvas.toDataURL('image/png')};
 }
 return {focus:()=>doc()?{table:mode,id:'overview',region_id:active,selected}:null,assistantVisual,context,reload:async(which=mode)=>{mode=which;await read(true);await switchMode(mode);},open:async()=>{await read(Boolean(doc()&&!doc().dirty));if(mode!=='regions'){const data=await api('regions');savedNodes=copy(data.nodes);refreshDrafts();}await switchMode(mode);},save,rebaseSaved,undo,redo:()=>undo(true),currentDirty:()=>Boolean(doc()?.dirty),dirty:()=>Object.values(documents).some(d=>d.dirty)};
}
