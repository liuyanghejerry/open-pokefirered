const $ = id => document.getElementById(id);
const clone = value => structuredClone(value);
const MT=globalThis.StudioMapTools;
const state = {activity:'maps', entries:[], selected:null, value:null, baseline:null, revision:null, undo:[], redo:[], generation:0, dirty:false, map:null, image:null, tile:1, stroke:null};
const locked = new Set(['name','id','local_id','graphics_id','movement_type','script','flag','trainer_type','gap','runnable']);
const labels = {base_hp:'HP',base_atk:'攻击',base_def:'防御',base_speed:'速度',base_spatk:'特攻',base_spdef:'特防',catch_rate:'捕获率',exp_yield:'经验',types:'属性',abilities:'特性',party:'队伍',species:'宝可梦',moves:'招式',level:'等级',power:'威力',accuracy:'命中率',price:'价格',description:'说明',display:'显示名称',name:'标识',stmts:'指令',mons:'遭遇槽位',rate:'遭遇率',min_level:'最低等级',max_level:'最高等级'};
function message(text) { $('status').textContent=text; }
async function api(path, body) {
  const response=await fetch('/api/studio/'+path,body===undefined?{}:{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
  const data=await response.json(); if(!response.ok) throw Error(data.error||response.statusText); return data;
}
function draftKey(){return `firered.studio.draft.v1.${state.activity}.${state.selected}`;}
function dirty(){
  state.dirty=JSON.stringify(state.value)!==JSON.stringify(state.baseline);
  $('dirty').textContent=state.dirty?'未保存 · 草稿留在本机':'已保存';
  $('save').disabled=!state.dirty || Boolean(state.map?.readonly);
  $('undo').disabled=!state.undo.length; $('redo').disabled=!state.redo.length;
  if(state.selected) try {
    if(state.dirty)localStorage.setItem(draftKey(),JSON.stringify({value:state.value,revision:state.revision}));
    else localStorage.removeItem(draftKey());
  } catch {message('浏览器草稿空间不足，请保存或导出当前修改');}
}
function beginChange(){state.undo.push(clone(state.value));if(state.undo.length>60)state.undo.shift();state.redo=[];}
function atPath(path){let obj=state.value;for(const k of path)obj=obj[k];return obj;}
function setPath(path,value){if(!path.length)state.value=value;else{const parent=atPath(path.slice(0,-1));parent[path.at(-1)]=value;}}
function buildFields(value,path=[],depth=0){
  if(value!==null && typeof value==='object'){
    const group=document.createElement('div'); group.className='fields';
    for(const [key,child] of Object.entries(value)) {
      if(child!==null && typeof child==='object'){
        const details=document.createElement('details');details.style.gridColumn='1 / -1';details.open=depth<1;
        const title=document.createElement('summary'); title.textContent=`${labels[key]||key} · ${Object.keys(child).length}`;details.append(title);
        // Lazy fields keep large script records responsive.
        let mounted=false;const mount=()=>{if(!mounted){details.append(buildFields(child,[...path,key],depth+1));mounted=true;}};
        if(details.open)mount();else details.addEventListener('toggle',()=>{if(details.open)mount();});
        group.append(details);
      }else group.append(buildFields(child,[...path,key],depth+1));
    }return group;
  }
  const field=document.createElement('label');field.className='field';const label=document.createElement('span');label.textContent=labels[path.at(-1)]||path.at(-1)||'文本内容';
  const optionKey=path.filter(k=>!/^\d+$/.test(k)).at(-1);
  const options=typeof value==='string'?state.choices?.[optionKey]:null;
  const input=document.createElement(options?'select':typeof value==='string' && (value.length>70 || value.includes('\n') || !path.length)?'textarea':'input');
  if(options){for(const item of [...new Set([value,...options])]){const opt=document.createElement('option');opt.value=item;opt.textContent=item;input.append(opt);}input.value=value;}
  else if(typeof value==='boolean'){input.type='checkbox';input.checked=value;}
  else if(typeof value==='number'){input.type='number';input.step='1';input.value=value;}
  else input.value=value===null?'null':value;
  // Script opcodes and IDs remain stable; operands have typed controls.
  input.disabled=value===null || (locked.has(path.at(-1))||path.at(-1)==='type_id') || (state.activity==='scripts' && path.includes('stmts') && path.at(-1)==='0' && path.length===4);
  input.addEventListener('change',()=>{let next=typeof value==='boolean'?input.checked:typeof value==='number'?Number(input.value):input.value;
    if(typeof value==='number'&&(!Number.isInteger(next)||input.value==='')){message('请输入整数');input.value=atPath(path);return;}
    beginChange();setPath(path,next);if(optionKey==='move_type'){setPath([...path.slice(0,-1),'type_id'],state.choices.type_ids[next]);renderForm();}dirty();});
  field.append(label,input);return field;
}
function renderForm(){ $('form').replaceChildren(buildFields(state.value)); }
function paintMap(){
  if(!state.map||!state.image)return;
  const {width,height}=state.map, canvas=$('map'), zoom=Number($('zoom').value);
  canvas.width=width*16;canvas.height=height*16;canvas.style.width=`${width*16*zoom}px`;canvas.style.height=`${height*16*zoom}px`;
  const ctx=canvas.getContext('2d');ctx.imageSmoothingEnabled=false;ctx.fillStyle='#263139';ctx.fillRect(0,0,canvas.width,canvas.height);
  for(let i=0;i<state.value.length;i++){
    const b=state.value[i],id=b&1023,x=i%width*16,y=Math.floor(i/width)*16;
    ctx.drawImage(state.image,id%16*16,Math.floor(id/16)*16,16,16,x,y,16,16);
    if($('overlay').checked&&(b&3072)){ctx.fillStyle='#f4566266';ctx.fillRect(x,y,16,16);}
  }
  for(const [kind,color] of [['warps','#6bdfed'],['objects','#ffc77e']])for(const e of state.map.events[kind]||[]){ctx.strokeStyle=color;ctx.lineWidth=1;ctx.strokeRect(e.x*16+.5,e.y*16+.5,15,15);}
  if($('grid-map').checked){ctx.strokeStyle='#192b3a88';ctx.lineWidth=.5;ctx.beginPath();for(let x=0;x<=width;x++){ctx.moveTo(x*16,0);ctx.lineTo(x*16,height*16);}for(let y=0;y<=height;y++){ctx.moveTo(0,y*16);ctx.lineTo(width*16,y*16);}ctx.stroke();}
  if(state.dragBox){const [a,b]=state.dragBox;ctx.strokeStyle='#fff';ctx.lineWidth=1;ctx.strokeRect(Math.min(a[0],b[0])*16+.5,Math.min(a[1],b[1])*16+.5,(Math.abs(a[0]-b[0])+1)*16-1,(Math.abs(a[1]-b[1])+1)*16-1);}
  else if(state.hover){const [x,y]=state.hover,p=brushPattern();if($('cursor-outline').checked){ctx.strokeStyle='white';ctx.lineWidth=1;const smart=smartEnabled({shiftKey:state.hoverShift});ctx.strokeRect(x*16+.5,y*16+.5,(smart?2:p.width)*16-1,(smart?2:p.height)*16-1);}if($('player-view').checked){ctx.strokeStyle='#ffd487';ctx.strokeRect(x*16+8-120,y*16+8-80,240,160);}}
}
function render(){if(state.map)paintMap();else renderForm();dirty();}
function populateList(){
 const q=$('search').value.toLowerCase();const filtered=state.entries.filter(e=>(e.label+' '+e.id).toLowerCase().includes(q));
 $('records').replaceChildren();for(const entry of filtered.slice(0,250)){
 const button=document.createElement('button');button.textContent=entry.label||entry.id;button.classList.toggle('selected',entry.id===state.selected);button.onclick=()=>load(entry).catch(e=>message(e.message));$('records').append(button);}
 if(filtered.length>250){const p=document.createElement('p');p.textContent=`显示前 250 / ${filtered.length} 项，请搜索缩小范围`;$('records').append(p);}
}
async function load(entry){
 const generation=++state.generation;message('载入中…');
 const data=await api(state.activity==='maps'?'map?id='+encodeURIComponent(entry.id):'record?table='+state.activity+'&id='+encodeURIComponent(entry.id));
 if(generation!==state.generation)return;
 state.selected=entry.id;state.choices=data.choices||{};state.map=state.activity==='maps'?data:null;state.value=clone(state.map?data.blocks:data.value);state.baseline=clone(state.value);state.revision=data.revision;state.undo=[];state.redo=[];
 let recovered=false,conflict=false;
 try{const draft=JSON.parse(localStorage.getItem(draftKey())||'null');if(draft){if(draft.revision===state.revision){state.value=draft.value;recovered=true;}else{conflict=true;message('源文件已改变，旧草稿未覆盖新数据。可在重新载入前导出旧草稿。');}}}catch{}
 // Do not delete a conflicting stored draft while showing the server version.
 if(conflict){const old=localStorage.getItem(draftKey());localStorage.setItem(draftKey()+'.conflict',old);}
 $('export-conflict').hidden=!localStorage.getItem(draftKey()+'.conflict');
 $('empty').hidden=true;$('content').hidden=false;$('title').textContent=entry.label||entry.id;$('source').textContent=state.map?`${data.width} × ${data.height} · ${data.readonly?'城都生成地图':'火红地图资源'}`:data.source;
 $('map-tools').hidden=!state.map;$('map-area').hidden=!state.map;$('form').hidden=Boolean(state.map);
 $('notice').textContent=state.map?(data.readonly?'这张城都地图由生成器管理；请在地图工坊编辑已接入的源项目。此处可查看图块、NPC 和出口。':'选择元瓦片绘制地形；碰撞与高度分别编辑。NPC / 出口以方框标记，其格子的碰撞受保护。'):(state.activity==='scripts'?'脚本参数编辑：保留指令、标签与指令数量。参数修改后需构建并在游戏中验证剧情。':'表单直接对应游戏数据。标识、字段和列表长度保持固定；保存后构建试玩生效。');
 if(state.map){
  const image=new Image();image.src=data.atlas;await image.decode();if(generation!==state.generation)return;state.image=image;
  state.pattern=null;state.tile=1;state.hover=null;state.dragBox=null;state.atlasBox=null;state.protected=new Set(['warps','objects'].flatMap(k=>(data.events[k]||[]).map(e=>e.y*data.width+e.x)));drawAtlas();renderSelection();renderPrefabs();
  for(const el of [$('collision'),$('elevation')])el.disabled=data.readonly;
  $('events').replaceChildren();
  if(!data.readonly){const b=document.createElement('button');b.textContent='编辑本地图的 NPC 与出口';b.onclick=async()=>{try{const id=data.id;await activate('events');await load(state.entries.find(e=>e.id===id));}catch(e){message(e.message);}};$('events').append(b);}
  if(data.workshop){const b=document.createElement('button');b.textContent='在地图工坊制作';b.onclick=()=>activate('workshop',data.workshop);$('events').append(b);}
  for(const [kind,items] of Object.entries(data.events))if(Array.isArray(items)&&['objects','warps'].includes(kind))for(const e of items){const b=document.createElement('button');b.textContent=`${kind==='warps'?'出口':'NPC'} (${e.x}, ${e.y}) · ${e.dest_map_name||e.local_id||e.graphics_id||''}`;
  b.onclick=()=>{if(kind==='warps'&&state.entries.some(r=>r.id===e.dest_map_name))load(state.entries.find(r=>r.id===e.dest_map_name)).catch(err=>message(err.message));else message(JSON.stringify(e));};$('events').append(b);}
 }
 render();populateList();message(conflict?'源文件已变化；旧草稿保留为冲突备份，导出草稿可取回。':recovered?'已恢复未保存草稿':'内容已载入');
}
async function activate(id,project=null){
 ++state.generation;state.activity=id;state.stroke=null;state.hover=null;state.selected=null;state.map=null;state.value=null;state.baseline=null;state.undo=[];state.redo=[];state.dirty=false;
 for(const b of $('activities').children)b.classList.toggle('active',b.dataset.id===id);
 $('workshop').hidden=id!=='workshop';$('browser').hidden=id==='workshop';$('content').hidden=true;$('empty').hidden=id==='workshop';$('save').disabled=true;$('undo').disabled=true;$('redo').disabled=true;$('dirty').textContent='';
 if(id==='workshop'){const f=$('workshop').querySelector('iframe');if(!f.src)f.src=f.dataset.src+(project?'&project='+encodeURIComponent(project):'');else if(project){const select=f.contentDocument?.getElementById('project');if(select&&select.value!==project){select.value=project;select.dispatchEvent(new Event('change'));}}message('地图工坊 · 与独立入口共用项目、草稿与生成规则');return;}
 $('browser-title').textContent=id==='maps'?'全地图':state.catalog.tables.find(t=>t.id===id).label;$('search').value='';
 const generation=state.generation;
 const entries=id==='maps'?state.catalog.maps.map(m=>({...m,label:m.id})):await api('records?table='+id);
 if(generation!==state.generation)return;state.entries=entries;populateList();message(`${entries.length} 项内容`);
}
$('search').oninput=populateList;
$('undo').onclick=()=>{if(!state.undo.length)return;state.redo.push(clone(state.value));state.value=state.undo.pop();render();};
$('redo').onclick=()=>{if(!state.redo.length)return;state.undo.push(clone(state.value));state.value=state.redo.pop();render();};
$('save').onclick=async()=>{
 const activity=state.activity,selected=state.selected,generation=state.generation,value=clone(state.value),expected=state.revision;
 try{const result=await api(state.map?'save-map':'save-record',state.map?{id:selected,blocks:value,revision:expected}:{table:activity,id:selected,value,revision:expected});
 if(generation===state.generation){state.revision=result.revision;state.baseline=value;dirty();}message('已保存；构建试玩后游戏使用新内容');}catch(e){message(e.message);}
};
$('reload').onclick=()=>{if(state.dirty&&!confirm('丢弃当前未保存草稿，重新载入源文件？'))return;localStorage.removeItem(draftKey());load(state.entries.find(e=>e.id===state.selected)).catch(e=>message(e.message));};
function downloadDraft(value,suffix=''){
 const blob=new Blob([JSON.stringify({activity:state.activity,id:state.selected,...value},null,2)],{type:'application/json'});
 const a=document.createElement('a');a.href=URL.createObjectURL(blob);a.download=`${state.activity}-${state.selected}${suffix}.json`;a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);
}
$('export').onclick=()=>downloadDraft({value:state.value,revision:state.revision});
$('export-conflict').onclick=()=>downloadDraft(JSON.parse(localStorage.getItem(draftKey()+'.conflict')),'-conflict');
function sameShape(a,b){
 if(a===null||b===null)return a===b;
 if(typeof a!==typeof b||Array.isArray(a)!==Array.isArray(b))return false;
 if(typeof a!=='object')return typeof b!=='number'||Number.isInteger(b);
 const keys=Object.keys(a);return keys.length===Object.keys(b).length&&keys.every(k=>Object.hasOwn(b,k)&&sameShape(a[k],b[k]));
}
$('import').onclick=()=>$('import-file').click();
$('import-file').onchange=async e=>{try{
 const file=e.target.files[0];if(!file)return;if(file.size>262144)throw Error('草稿超过 256KB');
 const data=JSON.parse(await file.text());
 if(data.activity!==state.activity||data.id!==state.selected)throw Error('请先选择草稿对应的模块与记录');
 if(state.map?.readonly)throw Error('城都生成地图请在地图工坊导入源项目');
 if(!sameShape(state.baseline,data.value))throw Error('草稿格式错误');
 beginChange();state.value=data.value;render();message('草稿已导入，保存时会校验字段、引用及文件版本');
 }catch(error){message(error.message);}finally{e.target.value='';}};

function currentPattern(){return state.pattern||{width:1,height:1,cells:[state.tile],sourceCells:[state.tile]};}
function brushPattern(){const layer=$('layer').value;return layer==='tiles'?currentPattern():{width:1,height:1,cells:[Number($(layer).value)]};}
function paintOptions(){return {layer:$('layer').value,copyAttributes:$('copy-attributes').checked&&Boolean(currentPattern().fromMap),protected:state.protected};}
function setPattern(pattern){state.pattern=clone(pattern);state.pattern.sourceCells ||= [...pattern.cells];state.tile=pattern.cells.find(v=>v!==null)&1023;state.atlasBox=null;renderSelection();drawAtlas();paintMap();}
function renderSelection(){
 if(!state.image)return;const p=currentPattern(),c=$('selection');c.width=p.width*16;c.height=p.height*16;c.style.width=`${Math.min(p.width*32,256,144*p.width/p.height)}px`;
 const ctx=c.getContext('2d');ctx.clearRect(0,0,c.width,c.height);
 for(let i=0;i<p.cells.length;i++){const value=p.sourceCells?.[i]??p.cells[i];if(value===null)continue;const id=value&1023,x=i%p.width*16,y=Math.floor(i/p.width)*16;ctx.drawImage(state.image,id%16*16,Math.floor(id/16)*16,16,16,x,y,16,16);if(p.cells[i]===null){ctx.fillStyle='#172029cc';ctx.fillRect(x,y,16,16);}}
 $('tile-info').textContent=`选区 ${p.width} × ${p.height} · ${p.cells.filter(v=>v!==null).length} 格`;
 $('smart-path').disabled=p.width!==3||p.height!==3||p.cells.some(v=>v===null)||$('layer').value!=='tiles';
}
function drawAtlas(){if(!state.image)return;const c=$('atlas'),ctx=c.getContext('2d');c.width=state.image.width;c.height=state.image.height;ctx.drawImage(state.image,0,0);c.style.width=`${c.width*Number($('atlas-zoom').value)}px`;
 if(state.atlasBox){const [a,b]=state.atlasBox;ctx.strokeStyle='white';ctx.lineWidth=1;ctx.strokeRect(Math.min(a[0],b[0])*16+.5,Math.min(a[1],b[1])*16+.5,(Math.abs(a[0]-b[0])+1)*16-1,(Math.abs(a[1]-b[1])+1)*16-1);}}
function renderPrefabs(){const select=$('prefabs');select.replaceChildren();const empty=document.createElement('option');empty.value='';empty.textContent='选择兼容预制件…';select.append(empty);for(const [i,p]of(state.map.prefabs?.items||[]).entries()){const o=document.createElement('option');o.value=i;o.textContent=p.name;select.append(o);}}
$('prefabs').onchange=()=>{const item=state.map?.prefabs?.items[$('prefabs').value];if(item)setPattern(item.pattern);};
$('save-prefab').onclick=async()=>{const map=state.map;if(!map)return;try{const result=await api('save-prefab',{id:map.id,name:$('prefab-name').value,pattern:currentPattern(),revision:map.prefabs.revision});if(state.map===map){map.prefabs=result;renderPrefabs();}message('预制件已保存到项目素材库');}catch(e){message(e.message);}};
$('selection').onclick=e=>{const p=currentPattern(),r=e.currentTarget.getBoundingClientRect(),x=Math.floor((e.clientX-r.left)/r.width*p.width),y=Math.floor((e.clientY-r.top)/r.height*p.height),i=y*p.width+x;if(i>=0&&i<p.cells.length){p.cells[i]=p.cells[i]===null?p.sourceCells[i]:null;renderSelection();paintMap();}};
function atlasPoint(e){const c=$('atlas'),r=c.getBoundingClientRect();return [Math.max(0,Math.min(15,Math.floor((e.clientX-r.left)/r.width*16))),Math.max(0,Math.min(c.height/16-1,Math.floor((e.clientY-r.top)/r.height*c.height/16)))];}
let atlasStart=null;
$('atlas').onpointerdown=e=>{if(e.button!==0)return;e.preventDefault();atlasStart=atlasPoint(e);e.currentTarget.setPointerCapture(e.pointerId);state.atlasBox=[atlasStart,atlasStart];drawAtlas();};
$('atlas').onpointermove=e=>{if(atlasStart){state.atlasBox=[atlasStart,atlasPoint(e)];drawAtlas();}};
$('atlas').onpointerup=e=>{if(!atlasStart)return;const end=atlasPoint(e),start=atlasStart;atlasStart=null;const values=Array.from({length:state.image.height/16*16},(_,i)=>state.map.valid.includes(i)?i:null);const pattern=MT.selection(values,16,state.image.height/16,start,end);if(pattern.cells.every(v=>v===null))return;setPattern(pattern);state.atlasBox=[start,end];drawAtlas();};
$('atlas').onpointercancel=()=>{atlasStart=null;};$('atlas-zoom').onchange=drawAtlas;
for(const id of ['zoom','overlay','grid-map','cursor-outline','player-view'])$(id).onchange=paintMap;
$('layer').onchange=()=>{renderSelection();paintMap();};
function point(e){const r=$('map').getBoundingClientRect();return [Math.floor((e.clientX-r.left)/r.width*state.map.width),Math.floor((e.clientY-r.top)/r.height*state.map.height)];}
function line(a,b,fn){const steps=Math.max(Math.abs(b[0]-a[0]),Math.abs(b[1]-a[1]));if(!steps){fn(...b);return;}for(let n=0;n<=steps;n++)fn(Math.round(a[0]+(b[0]-a[0])*n/steps),Math.round(a[1]+(b[1]-a[1])*n/steps));}
function smartEnabled(event){const p=currentPattern();return $('layer').value==='tiles'&&p.width===3&&p.height===3&&!p.cells.some(v=>v===null)&&Boolean($('smart-path').checked)!==Boolean(event.shiftKey);}
function applyCell(x,y,event={}){
 if(!state.map||state.map.readonly)return;
 const p=brushPattern(),options=paintOptions();
 if(options.layer!=='tiles'&&(!Number.isInteger(p.cells[0])||p.cells[0]<0||p.cells[0]>(options.layer==='collision'?3:15)))return;
 if(smartEnabled(event))MT.smart(state.value,state.map,p,[[x,y]],options);else MT.stamp(state.value,state.map,p,x,y,options);
}
function snappedPoint(position,stroke,event){
 let p=[...position];
 if(event.ctrlKey||event.metaKey){if(!stroke.axis&& (p[0]!==stroke.last[0]||p[1]!==stroke.last[1])){stroke.anchor=[...stroke.last];stroke.axis=Math.abs(p[0]-stroke.last[0])>=Math.abs(p[1]-stroke.last[1])?'x':'y';}if(stroke.axis==='x')p[1]=stroke.anchor[1];if(stroke.axis==='y')p[0]=stroke.anchor[0];}
 else stroke.axis=null;
 const pattern=brushPattern();if(!smartEnabled(event))p=[stroke.start[0]+Math.round((p[0]-stroke.start[0])/pattern.width)*pattern.width,stroke.start[1]+Math.round((p[1]-stroke.start[1])/pattern.height)*pattern.height];
 return p;
}
function completeGesture(){const stroke=state.stroke;if(!stroke)return;
 if(stroke.before&&stroke.before.some((v,i)=>v!==state.value[i])){state.undo.push(stroke.before);if(state.undo.length>60)state.undo.shift();state.redo=[];}
 state.stroke=null;state.dragBox=null;paintMap();dirty();}
$('map').oncontextmenu=e=>e.preventDefault();
$('map').onpointerdown=e=>{
 if(!state.map||![0,1,2].includes(e.button))return;e.preventDefault();$('map').focus();$('map').setPointerCapture(e.pointerId);
 const p=point(e),tool=$('tool').value,scroll=$('map').parentElement;
 if(e.button===1||tool==='pan'){state.stroke={pan:true,origin:[e.clientX,e.clientY],scroll:[scroll.scrollLeft,scroll.scrollTop]};return;}
 if(e.button===2||tool==='picker'){state.stroke={pick:true,start:p,last:p};state.dragBox=[p,p];paintMap();return;}
 if(tool==='inspect'||state.map.readonly)return;
 state.stroke={start:p,last:p,before:clone(state.value),axis:null,anchor:p};
 if(tool==='fill'){
  if(smartEnabled(e))MT.smartFlood(state.value,state.map,currentPattern(),p,paintOptions(),Boolean(e.ctrlKey||e.metaKey));
  else MT.flood(state.value,state.map,brushPattern(),p,paintOptions(),Boolean(e.ctrlKey||e.metaKey));
  completeGesture();return;
 }
 if(tool==='rect'){state.dragBox=[p,p];paintMap();return;}
 applyCell(...p,e);paintMap();
};
$('map').onpointermove=e=>{
 if(!state.map)return;const target=point(e);state.hover=target;state.hoverShift=e.shiftKey;
 const [x,y]=target;if(x>=0&&y>=0&&x<state.map.width&&y<state.map.height){const b=state.value[y*state.map.width+x];$('cell-info').textContent=`(${x}, ${y}) · #${b&1023} · 碰撞 ${(b>>10)&3} · 高度 ${b>>12}`;}
 const stroke=state.stroke;if(!stroke){paintMap();return;}
 if(stroke.pan){const scroll=$('map').parentElement;scroll.scrollLeft=stroke.scroll[0]-(e.clientX-stroke.origin[0]);scroll.scrollTop=stroke.scroll[1]-(e.clientY-stroke.origin[1]);return;}
 if(stroke.pick||$('tool').value==='rect'){stroke.last=target;state.dragBox=[stroke.start,target];paintMap();return;}
 const end=snappedPoint(target,stroke,e),pattern=brushPattern();
 if(smartEnabled(e))line(stroke.last,end,(px,py)=>applyCell(px,py,e));
 else {const grid=p=>[(p[0]-stroke.start[0])/pattern.width,(p[1]-stroke.start[1])/pattern.height];line(grid(stroke.last),grid(end),(px,py)=>applyCell(stroke.start[0]+px*pattern.width,stroke.start[1]+py*pattern.height,e));}
 stroke.last=end;paintMap();
};
$('map').onpointerup=e=>{const stroke=state.stroke;if(!stroke)return;
 if(stroke.pick){const pattern=MT.selection(state.value,state.map.width,state.map.height,stroke.start,point(e));pattern.fromMap=true;setPattern(pattern);}
 else if(!stroke.pan&&$('tool').value==='rect')MT.rectangle(state.value,state.map,brushPattern(),stroke.start,point(e),paintOptions());
 completeGesture();};
$('map').onpointercancel=completeGesture;$('map').onpointerleave=()=>{if(!state.stroke){state.hover=null;paintMap();}};
function zoomBy(delta){const select=$('zoom');select.value=Math.max(1,Math.min(4,Number(select.value)+delta));paintMap();}
$('map').addEventListener('wheel',e=>{if(e.ctrlKey||e.metaKey){e.preventDefault();zoomBy(e.deltaY<0?1:-1);}},{passive:false});

$('build').onclick=async()=>{try{const r=await fetch('/api/editor/build',{method:'POST',headers:{'Content-Type':'application/json'},body:'{}'});const data=await r.json();if(!r.ok)throw Error(data.error);message('开始构建已保存内容；未保存草稿不会参与构建');pollBuild();}catch(e){message(e.message);}};
async function pollBuild(){try{const job=await(await fetch('/api/editor/job')).json();message(job.error||job.phase);$('build').disabled=job.running;if(job.running)setTimeout(pollBuild,1200);}catch(e){message(e.message);}}
function refreshPlay(){$('game').src='/?mode='+$('play-mode').value+'&embedded=1';}
$('play').onclick=()=>{if(!$('game').src)refreshPlay();$('play-dialog').showModal();};$('close-play').onclick=()=>$('play-dialog').close();$('refresh-play').onclick=refreshPlay;$('play-mode').onchange=refreshPlay;
window.addEventListener('keydown',e=>{
 if(['INPUT','TEXTAREA','SELECT'].includes(e.target.tagName)||e.target.isContentEditable)return;
 if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='z'){e.preventDefault();$(e.shiftKey?'redo':'undo').click();return;}
 if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='y'){e.preventDefault();$('redo').click();return;}
 if(!state.map)return;
 if((e.ctrlKey||e.metaKey)&&['+','=','-'].includes(e.key)){e.preventDefault();zoomBy(e.key==='-'?-1:1);return;}
 if(e.ctrlKey||e.metaKey||e.altKey)return;
 const tool={n:'paint',b:'fill',r:'rect',e:'picker',p:'inspect',m:'pan'}[e.key.toLowerCase()];if(tool){e.preventDefault();$('tool').value=tool;}
 for(const [key,id]of [['c','cursor-outline'],['v','player-view']])if(e.key.toLowerCase()===key){e.preventDefault();$(id).checked=!$(id).checked;paintMap();}
});
window.addEventListener('beforeunload',e=>{if(state.dirty){e.preventDefault();e.returnValue='';}});
(async()=>{try{state.catalog=await api('catalog');for(const [id,label] of [['maps','全地图'],['workshop','地图制作'],...state.catalog.tables.map(t=>[t.id,t.label])]){const button=document.createElement('button');button.textContent=label;button.dataset.id=id;button.onclick=()=>activate(id).catch(e=>message(e.message));$('activities').append(button);}await activate('maps');}catch(e){message(e.message);}})();
