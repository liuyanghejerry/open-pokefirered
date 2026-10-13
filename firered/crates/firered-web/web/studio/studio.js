import {createRegionEditor} from './region-editor.js';
import {createAssistant} from './assistant.js';
import {relatedEditor} from './related.js';
const $ = id => document.getElementById(id);
const clone = value => structuredClone(value);
const MT=globalThis.StudioMapTools;
const state = {activity:'maps', entries:[], selected:null, value:null, baseline:null, revision:null, undo:[], redo:[], generation:0, dirty:false, map:null, image:null, tile:1, stroke:null};
const cave=globalThis.StudioCave?.create({state,$,message,render,dirty,beginChange});
let pixelMapTarget=null;
const pixels=globalThis.StudioPixels?.create({container:$('pixel-editor'),api,mount:mountPixelAsset,message});
const regions=createRegionEditor({container:$('region-editor'),api,message,newMap:newMapDialog,openMap:async(id,events=false)=>{await activate(events?'events':'maps');await load(state.entries.find(e=>e.id===id));},header:{save:$('save'),undo:$('undo'),redo:$('redo'),dirty:$('dirty')}});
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
function renderForm(){
 const gallery=document.createElement('section');gallery.className='resource-gallery';gallery.setAttribute('aria-label','资源预览');
 const resources=state.resources||{cards:[]};
 if(resources.cards.length||resources.note){
  const title=document.createElement('h3');title.textContent='资源预览';gallery.append(title);
  if(resources.note){const note=document.createElement('p');note.textContent=resources.note;gallery.append(note);}
  const cards=document.createElement('div');cards.className='resource-cards';
  for(const asset of resources.cards){
   const figure=document.createElement('figure'),img=document.createElement('img'),caption=document.createElement('figcaption'),source=document.createElement('small');
   img.src=asset.image;img.alt=asset.label;img.width=asset.width*2;img.height=asset.height*2;
   caption.textContent=asset.label;source.textContent=asset.source;figure.append(img,caption,source);cards.append(figure);
  }gallery.append(cards);
  for(const sound of resources.sounds||[]){const label=document.createElement('p'),audio=document.createElement('audio');label.textContent=sound.label;audio.controls=true;audio.preload='none';audio.src=sound.audio;audio.title=sound.source;gallery.append(label,audio);}
 }
 $('form').replaceChildren(gallery,buildFields(state.value));
 if(state.related)$('form').append(relatedEditor(state.related,api));
}
function paintMap(){
  if(!state.map||!state.image)return;
  if(!syncLayout())return;
  const {width,height}=state.map, canvas=$('map'), zoom=Number($('zoom').value);
  canvas.width=width*16;canvas.height=height*16;canvas.style.width=`${width*16*zoom}px`;canvas.style.height=`${height*16*zoom}px`;
  canvas.dataset.npcCount=String((state.npcImages||[]).length);
  const ctx=canvas.getContext('2d');ctx.imageSmoothingEnabled=false;ctx.fillStyle='#263139';ctx.fillRect(0,0,canvas.width,canvas.height);
  const sourceDrawn=cave?.draw(ctx);
  for(let i=0;!sourceDrawn&&i<state.value.blocks.length;i++){
    const b=state.value.blocks[i],id=b&1023,x=i%width*16,y=Math.floor(i/width)*16;
    ctx.drawImage(state.image,id%16*16,Math.floor(id/16)*16,16,16,x,y,16,16);
    if($('overlay').checked&&(b&3072)){ctx.fillStyle='#f4566266';ctx.fillRect(x,y,16,16);}
  }
  for(const npc of state.npcImages||[]){ctx.drawImage(npc.decoded,npc.x*16,npc.y*16+16-npc.height,npc.width,npc.height);}
  for(const [kind,color] of [['warps','#6bdfed'],['objects','#ffc77e'],['coord_events','#9bda9b'],['bg_events','#c9a7f4']])for(const e of state.map.events[kind]||[]){ctx.strokeStyle=color;ctx.lineWidth=1;ctx.strokeRect(e.x*16+.5,e.y*16+.5,15,15);}
  if($('grid-map').checked){ctx.strokeStyle='#192b3a88';ctx.lineWidth=.5;ctx.beginPath();for(let x=0;x<=width;x++){ctx.moveTo(x*16,0);ctx.lineTo(x*16,height*16);}for(let y=0;y<=height;y++){ctx.moveTo(0,y*16);ctx.lineTo(width*16,y*16);}ctx.stroke();}
  if(state.dragBox){const [a,b]=state.dragBox;ctx.strokeStyle='#fff';ctx.lineWidth=1;ctx.strokeRect(Math.min(a[0],b[0])*16+.5,Math.min(a[1],b[1])*16+.5,(Math.abs(a[0]-b[0])+1)*16-1,(Math.abs(a[1]-b[1])+1)*16-1);}
  else if(state.hover){const [x,y]=state.hover,p=brushPattern();if($('cursor-outline').checked){ctx.strokeStyle='white';ctx.lineWidth=1;const smart=smartEnabled({shiftKey:state.hoverShift});ctx.strokeRect(x*16+.5,y*16+.5,(smart?2:p.width)*16-1,(smart?2:p.height)*16-1);}if($('player-view').checked){ctx.strokeStyle='#ffd487';ctx.strokeRect(x*16+8-120,y*16+8-80,240,160);}}
}
function render(){if(state.map){paintMap();drawAtlas();renderSelection();}else renderForm();dirty();}
function populateList(){
 const q=$('search').value.toLowerCase();const filtered=state.entries.filter(e=>(e.label+' '+e.id).toLowerCase().includes(q)&& (state.activity!=='trainers'||$('show-reserved').checked||e.referenced||Boolean(q)));
 $('records').replaceChildren();for(const entry of filtered.slice(0,250)){
 const button=document.createElement('button');button.textContent=(entry.label||entry.id)+(entry.placeholder?' · 占位队伍':'');button.classList.toggle('selected',entry.id===state.selected);button.onclick=()=>load(entry).catch(e=>message(e.message));$('records').append(button);}
 if(filtered.length>250){const p=document.createElement('p');p.textContent=`显示前 250 / ${filtered.length} 项，请搜索缩小范围`;$('records').append(p);}
}
async function load(entry){
 const generation=++state.generation;message('载入中…');
 const data=await api(state.activity==='maps'?'map?id='+encodeURIComponent(entry.id):'record?table='+state.activity+'&id='+encodeURIComponent(entry.id));
 if(generation!==state.generation)return;
 state.related=data.related;state.usage=data.usage;state.resources=data.resources||{cards:[]};state.npcImages=[];state.selected=entry.id;state.choices=data.choices||{};state.map=state.activity==='maps'?data:null;document.body.classList.toggle('map-mode',Boolean(state.map));state.value=clone(state.map?{width:data.width,height:data.height,blocks:data.blocks,extra:data.extra||[],border_fill:data.border_fill??null,custom_tilesets:data.custom_tilesets||[],...(data.authoring?{source_document:data.authoring.document}:{})}:data.value);state.baseline=clone(state.value);state.revision=data.revision;state.undo=[];state.redo=[];
 let recovered=false,conflict=false;
 try{const draft=JSON.parse(localStorage.getItem(draftKey())||'null');if(draft){if(draft.revision===state.revision){state.value=state.map&&Array.isArray(draft.value)?{width:data.width,height:data.height,blocks:draft.value,extra:[]}:draft.value;recovered=true;}else{conflict=true;message('源文件已改变，旧草稿未覆盖新数据。可在重新载入前导出旧草稿。');}}}catch{}
 // Do not delete a conflicting stored draft while showing the server version.
 if(conflict){const old=localStorage.getItem(draftKey());localStorage.setItem(draftKey()+'.conflict',old);}
 if(data.authoring&&!state.value.source_document){state.value=clone(state.baseline);message('旧图块草稿已保留；洞穴现在使用源图层笔刷');}
 if(data.authoring&&!recovered){try{const old=JSON.parse(localStorage.getItem('johto.map-editor.draft.v1.'+data.authoring.document.id)||'null');if(old&&old.revision===data.authoring.revision){state.value.source_document=old.document;recovered=true;}}catch{}}
 $('export-conflict').hidden=!localStorage.getItem(draftKey()+'.conflict');
 $('empty').hidden=true;$('content').hidden=false;$('title').textContent=entry.label||entry.id;$('source').textContent=state.map?`${data.width} × ${data.height} · ${data.generated?'城都地图':'火红地图'}`:data.source;
 $('map-tools').hidden=!state.map;$('map-area').hidden=!state.map;$('form').hidden=Boolean(state.map);
 $('notice').textContent=state.map?(data.readonly?'这张城都地图由生成器管理；请在地图工坊编辑已接入的源项目。此处可查看图块、NPC 和出口。':'选择元瓦片绘制地形；碰撞与高度分别编辑。NPC 显示初始精灵，方框表示事件脚下位置；包含剧情隐藏对象，未解析的动态外观保留方框。事件格碰撞受保护。'):(state.activity==='scripts'?'脚本参数编辑：保留指令、标签与指令数量。参数修改后需构建并在游戏中验证剧情。':'表单直接对应游戏数据。标识、字段和列表长度保持固定；保存后构建试玩生效。');
 if(state.usage)$('notice').textContent+=(state.usage.note?' '+state.usage.note:'')+(state.usage.referenced?' 已被剧情脚本引用。':' 未找到直接脚本引用；可能为保留记录或由特殊战斗入口使用。');
 if(state.map){
  const image=new Image();image.src=data.atlas;await image.decode();if(generation!==state.generation)return;state.baseImage=image;state.image=image;state.baseValid=[...data.valid];state.atlasExtraKey=null;state.mountCache=new Map([[JSON.stringify(data.custom_tilesets||[]),{image,valid:data.valid.filter(id=>id<data.extra_start||id>=data.custom_start),custom_start:data.custom_start,custom_packs:data.custom_packs}]]);state.mountPending=null;
  const foreground=new Image();foreground.src=data.foreground_atlas||data.atlas;await foreground.decode();if(generation!==state.generation)return;state.foregroundImage=foreground;
  const npcs=await Promise.all((data.npcs||[]).filter(n=>!n.missing).map(async npc=>{const decoded=new Image();decoded.src=npc.image;await decoded.decode();return {...npc,decoded};}));
  if(generation!==state.generation)return;state.npcImages=npcs.sort((a,b)=>a.y-b.y);
  state.pattern=null;state.tile=1;state.hover=null;state.dragBox=null;state.atlasBox=null;syncLayout();setupTerrain();await cave?.setup(data.authoring);setupMaterialGroups();drawAtlas();renderSelection();renderPrefabs();
  for(const el of [$('collision'),$('elevation')])el.disabled=data.readonly;
  $('events').replaceChildren();
  if(!data.readonly){const b=document.createElement('button');b.textContent='编辑本地图的 NPC 与出口';b.onclick=async()=>{try{const id=data.id;await activate('events');await load(state.entries.find(e=>e.id===id));}catch(e){message(e.message);}};$('events').append(b);}
  if(data.building_project){const b=document.createElement('button');b.textContent='编辑建筑组件像素';b.onclick=()=>{$('component-frame').src='/editor/?embedded=1&components=1&project='+encodeURIComponent(data.building_project);$('component-dialog').showModal();};$('events').append(b);}
  for(const [kind,items] of Object.entries(data.events))if(Array.isArray(items)&&['objects','warps'].includes(kind))for(const e of items){const b=document.createElement('button');b.textContent=`${kind==='warps'?'出口':'NPC'} (${e.x}, ${e.y}) · ${e.dest_map_name||e.local_id||e.graphics_id||''}`;
  b.onclick=()=>{if(kind==='warps'&&state.entries.some(r=>r.id===e.dest_map_name))load(state.entries.find(r=>r.id===e.dest_map_name)).catch(err=>message(err.message));else openMapContext(kind,items.indexOf(e));};$('events').append(b);}
 }
 render();populateList();message(conflict?'源文件已变化；旧草稿保留为冲突备份，导出草稿可取回。':recovered?'已恢复未保存草稿':'内容已载入');
}
async function activate(id,project=null){
 if(state.map)pixelMapTarget=state.selected;pixels?.stop();$('pixel-editor').hidden=id!=='assets';
 $('region-editor').hidden=id!=='regions';document.body.classList.toggle('region-mode',id==='regions');
 document.body.classList.remove('map-mode');document.body.classList.toggle('pixel-mode',id==='assets');
 ++state.generation;state.activity=id;$('show-reserved-label').hidden=id!=='trainers';$('context-panel').hidden=true;state.stroke=null;state.hover=null;state.selected=null;state.map=null;state.value=null;state.baseline=null;state.undo=[];state.redo=[];state.dirty=false;
 for(const b of $('activities').children)b.classList.toggle('active',b.dataset.id===id);
 $('new-map').hidden=id!=='maps';$('browser').hidden=false;$('content').hidden=true;$('empty').hidden=false;$('save').disabled=true;$('undo').disabled=true;$('redo').disabled=true;$('dirty').textContent='';
 if(id==='regions'){$('browser').hidden=true;$('empty').hidden=true;await regions.open();return;}
 if(id==='assets'){$('browser').hidden=true;$('empty').hidden=true;await pixels?.open();return;}
 $('browser-title').textContent=id==='maps'?'全地图':state.catalog.tables.find(t=>t.id===id).label;$('search').value='';
 const generation=state.generation;
 const entries=id==='maps'?state.catalog.maps.map(m=>({...m,label:m.id})):await api('records?table='+id);
 if(generation!==state.generation)return;state.entries=entries;populateList();message(`${entries.length} 项内容`);
}
$('search').oninput=populateList;
$('show-reserved').onchange=populateList;
$('close-components').onclick=()=>$('component-dialog').close();
$('close-context').onclick=()=>$('context-panel').hidden=true;
async function openMapContext(group,index){
 const generation=state.generation,id=state.selected;message('载入事件关联…');
 try{const data=await api(`context?id=${encodeURIComponent(id)}&group=${group}&index=${index}`);if(generation!==state.generation)return;
 $('context-panel').hidden=false;$('context-records').replaceChildren();
 for(const record of data.records)$('context-records').append(relatedEditor(record,api,async (saved,previousRevision)=>{
  for(const sibling of data.records)if(sibling.table===saved.table&&sibling.revision===previousRevision)sibling.revision=saved.revision;
  if(saved.table==='events'&&state.selected===id){const fresh=await api('map?id='+encodeURIComponent(id));state.map.events=fresh.events;state.npcImages=await Promise.all((fresh.npcs||[]).filter(n=>!n.missing).map(async npc=>{const decoded=new Image();decoded.src=npc.image;await decoded.decode();return {...npc,decoded};}));state.revision=fresh.revision;dirty();paintMap();}
 }));message('在右侧编辑事件及其关联脚本、对话；地图草稿保留');
 }catch(e){message(e.message);}
}

$('undo').onclick=()=>{if(state.activity==='regions')return regions.undo();if(!state.undo.length)return;state.redo.push(clone(state.value));state.value=state.undo.pop();render();};
$('redo').onclick=()=>{if(state.activity==='regions')return regions.redo();if(!state.redo.length)return;state.undo.push(clone(state.value));state.value=state.redo.pop();render();};
$('save').onclick=async()=>{
 if(state.activity==='regions')return regions.save();
 const activity=state.activity,selected=state.selected,generation=state.generation,value=clone(state.value),expected=state.revision;
 try{const result=await api(state.map?'save-map':'save-record',state.map?{id:selected,...value,revision:expected}:{table:activity,id:selected,value,revision:expected});
 if(generation===state.generation){state.revision=result.revision;state.baseline=value;if(value.source_document)localStorage.removeItem('johto.map-editor.draft.v1.'+value.source_document.id);dirty();}message('已保存；构建试玩后游戏使用新内容');}catch(e){message(e.message);}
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
 if(state.map){if(!data.value||!Number.isInteger(data.value.width)||!Number.isInteger(data.value.height)||!Array.isArray(data.value.blocks)||data.value.blocks.length!==data.value.width*data.value.height)throw Error('地图草稿尺寸错误');}else if(!sameShape(state.baseline,data.value))throw Error('草稿格式错误');
 beginChange();state.value=data.value;render();message('草稿已导入，保存时会校验字段、引用及文件版本');
 }catch(error){message(error.message);}finally{e.target.value='';}};

function syncLayout(){
 if(!state.map)return false;if(!syncMounts())return false;$('source').textContent=`${state.value.width} × ${state.value.height} · ${state.map.generated?'城都地图':'火红地图'}`;state.map.width=state.value.width;state.map.height=state.value.height;
 state.protected=new Set(['objects','warps','coord_events','bg_events'].flatMap(k=>(state.map.events[k]||[]).map(e=>e.y*state.value.width+e.x)));
 $('map-width').value=state.value.width;$('map-height').value=state.value.height;
 // Expand the atlas with exact 8px quadrants; source hardware tile indices and
 // animation remain unchanged in the saved metatile definitions.
 const key=JSON.stringify(state.value.extra);if(state.atlasExtraKey===key)return true;
 state.atlasExtraKey=key;const canvas=document.createElement('canvas');canvas.width=256;canvas.height=1024;
 const ctx=canvas.getContext('2d');ctx.imageSmoothingEnabled=false;ctx.drawImage(state.baseImage||state.image,0,0);
 (state.value.extra||[]).forEach((item,j)=>{const brush=state.map.terrain.find(p=>p.id===item.terrain),pieces=brush.variants[item.mask].pieces,id=state.map.extra_start+j;
 for(let q=0;q<4;q++){const source=pieces[q],x=id%16*16+q%2*8,y=Math.floor(id/16)*16+Math.floor(q/2)*8;if(source.base_id!==undefined)ctx.drawImage(state.baseImage,source.base_id%16*16+source.base_q%2*8,Math.floor(source.base_id/16)*16+Math.floor(source.base_q/2)*8,8,8,x,y,8,8);ctx.save();ctx.translate(x,y+(source.flip_y?8:0));if(source.flip_y)ctx.scale(1,-1);ctx.drawImage(source.base_id!==undefined?state.foregroundImage:state.baseImage,source.id%16*16+source.q%2*8,Math.floor(source.id/16)*16+Math.floor(source.q/2)*8,8,8,0,0,8,8);ctx.restore();}});
 state.image=canvas;state.map.valid=[...state.baseValid,...(state.value.extra||[]).map((_,i)=>state.map.extra_start+i)];return true;
}
function setupTerrain(){
 const select=$('terrain-brush');select.replaceChildren();const plain=document.createElement('option');plain.value='';plain.textContent='手动图块 / 3×3 Smart Paths';select.append(plain);
 for(const p of state.map.terrain||[]){const option=document.createElement('option');option.value=p.id;option.textContent=p.label;select.append(option);}
 if(state.map.authoring){select.replaceChildren();for(const m of [{value:'~',label:'水域 · 自动岸线'},{value:'erase-upper',label:'擦除上层岩台'},{value:'prop:-',label:'擦除岩石道具'},...state.map.authoring.materials]){const o=document.createElement('option');o.value='cave:'+m.value;o.textContent=m.label;select.append(o);}select.value='cave:.';$('terrain-hint').textContent='洞穴源图层：基层 / 水域 16px，上层 8px；共享撤销、草稿与保存。当前井下源地图固定 20×18，保留出口及 NPC。';return;}
 select.value='';$('terrain-hint').textContent=(state.map.terrain||[]).length?'选笔刷后拖动，或使用矩形 / 桶填；草坪笔刷可擦除池塘和森林并重接边。':'此素材集使用手动图块或 3×3 Smart Paths：选取九宫格边框后开启智能路径。';
}
function activeTerrain(){return state.map&&$('layer').value==='tiles'?(state.map.terrain||[]).find(p=>p.id===$('terrain-brush').value):null;}
function applyTerrain(points){try{state.value=StudioTerrain.paint(state.value,state.map,activeTerrain(),points,state.protected,$('terrain-collision').checked);syncLayout();}catch(e){message(e.message);}}
$('terrain-brush').onchange=()=>{$('layer').value='tiles';$('tool').value='paint';$('smart-path').checked=false;paintMap();};
$('resize-map').onclick=()=>{try{const next=StudioTerrain.resize(state.value,Number($('map-width').value),Number($('map-height').value),(Number($('elevation').value)<<12)|(Number($('collision').value)<<10)|(state.tile&1023),state.map.events);beginChange();state.value=next;state.hover=null;render();message('尺寸已修改，左上角及事件坐标保持原位；新增区域和图外边界使用当前图块、碰撞与高度；相邻地图衔接需在试玩中检查。');}catch(e){message(e.message);}};
function currentPattern(){return state.pattern||{width:1,height:1,cells:[state.tile],sourceCells:[state.tile]};}
function brushPattern(){if(activeTerrain())return {width:1,height:1,cells:[state.tile]};const layer=$('layer').value;return layer==='tiles'?currentPattern():{width:1,height:1,cells:[Number($(layer).value)]};}
function paintOptions(){return {layer:$('layer').value,copyAttributes:$('copy-attributes').checked&&Boolean(currentPattern().fromMap),protected:state.protected};}
function setPattern(pattern){$('terrain-brush').value='';state.pattern=clone(pattern);state.pattern.sourceCells ||= [...pattern.cells];state.tile=pattern.cells.find(v=>v!==null)&1023;state.atlasBox=null;renderSelection();drawAtlas();paintMap();}
function renderSelection(){
 if(!state.image)return;const p=currentPattern(),c=$('selection');c.width=p.width*16;c.height=p.height*16;c.style.width=`${Math.min(p.width*32,256,144*p.width/p.height)}px`;
 const ctx=c.getContext('2d');ctx.clearRect(0,0,c.width,c.height);
 for(let i=0;i<p.cells.length;i++){const value=p.sourceCells?.[i]??p.cells[i];if(value===null)continue;const id=value&1023,x=i%p.width*16,y=Math.floor(i/p.width)*16;ctx.drawImage(state.image,id%16*16,Math.floor(id/16)*16,16,16,x,y,16,16);if(p.cells[i]===null){ctx.fillStyle='#172029cc';ctx.fillRect(x,y,16,16);}}
 $('tile-info').textContent=`选区 ${p.width} × ${p.height} · ${p.cells.filter(v=>v!==null).length} 格`;
 $('smart-path').title='仅画笔或桶填，且选区必须是完整 3×3；Shift 临时切换';
 $('smart-path').disabled=p.width!==3||p.height!==3||p.cells.some(v=>v===null)||$('layer').value!=='tiles';
 $('smart-help').textContent=$('smart-path').disabled?'Smart Paths：先左拖选择完整 3×3 边框图块，或右拖从地图取样。':'Smart Paths 已就绪：勾选智能路径后用画笔 / 桶填，Shift 临时切换。';
}
function setupMaterialGroups(){
 const select=$('atlas-category');select.replaceChildren();
 for(const g of [{id:'all',label:'全部素材'},...(state.map.material_groups||[]),{id:'automatic',label:'自动接边生成素材'},{id:'custom',label:'自制素材'}]){const o=document.createElement('option');o.value=g.id;o.textContent=g.label;select.append(o);}select.value='all';
 $('atlas-tabs').replaceChildren();for(const o of select.options){const b=document.createElement('button');b.textContent=o.textContent;b.dataset.category=o.value;b.setAttribute('role','tab');b.onclick=()=>{select.value=o.value;state.atlasBox=null;drawAtlas();$('atlas-tabs').parentElement.scrollTop=0;};$('atlas-tabs').append(b);}
}
function drawAtlas(){
 if(!state.image)return;const c=$('atlas'),ctx=c.getContext('2d'),category=$('atlas-category').value||'all';
 let ids=state.map.valid;if(category==='automatic')ids=(state.value.extra||[]).map((_,i)=>state.map.extra_start+i);else if(category==='custom')ids=(state.map.custom_packs||[]).flatMap(p=>Object.values(p.metatiles));else if(category!=='all')ids=state.map.material_groups?.find(g=>g.id===category)?.tiles||[];
 for(const b of $('atlas-tabs').children){const active=b.dataset.category===category;b.setAttribute('aria-selected',String(active));b.tabIndex=active?0:-1;}
 const included=new Set(ids),rows=category==='all'?Array.from({length:state.image.height/16},(_,i)=>i):[...new Set(ids.map(i=>Math.floor(i/16)))].sort((a,b)=>a-b);
 state.atlasCells=(rows.length?rows:[-1]).flatMap(r=>Array.from({length:16},(_,x)=>included.has(r*16+x)?r*16+x:null));
 c.width=256;c.height=state.atlasCells.length;c.style.width=`${c.width*Number($('atlas-zoom').value)}px`;ctx.fillStyle='#263139';ctx.fillRect(0,0,c.width,c.height);
 state.atlasCells.forEach((id,i)=>{if(id!==null)ctx.drawImage(state.image,id%16*16,Math.floor(id/16)*16,16,16,i%16*16,Math.floor(i/16)*16,16,16);});
 $('atlas-category-info').textContent=`${ids.length} 个图块`;
 if(state.atlasBox){const [a,b]=state.atlasBox;ctx.strokeStyle='white';ctx.lineWidth=1;ctx.strokeRect(Math.min(a[0],b[0])*16+.5,Math.min(a[1],b[1])*16+.5,(Math.abs(a[0]-b[0])+1)*16-1,(Math.abs(a[1]-b[1])+1)*16-1);}
}
$('atlas-category').onchange=()=>{state.atlasBox=null;drawAtlas();};
function renderPrefabs(){const select=$('prefabs');select.replaceChildren();const empty=document.createElement('option');empty.value='';empty.textContent='选择兼容预制件…';select.append(empty);for(const [i,p]of(state.map.prefabs?.items||[]).entries()){const o=document.createElement('option');o.value=i;o.textContent=p.name;select.append(o);}}
$('prefabs').onchange=()=>{const item=state.map?.prefabs?.items[$('prefabs').value];if(item)setPattern(item.pattern);};
$('save-prefab').onclick=async()=>{const map=state.map;if(!map)return;try{const result=await api('save-prefab',{id:map.id,name:$('prefab-name').value,pattern:currentPattern(),revision:map.prefabs.revision});if(state.map===map){map.prefabs=result;renderPrefabs();}message('预制件已保存到项目素材库');}catch(e){message(e.message);}};
$('selection').onclick=e=>{const p=currentPattern(),r=e.currentTarget.getBoundingClientRect(),x=Math.floor((e.clientX-r.left)/r.width*p.width),y=Math.floor((e.clientY-r.top)/r.height*p.height),i=y*p.width+x;if(i>=0&&i<p.cells.length){p.cells[i]=p.cells[i]===null?p.sourceCells[i]:null;renderSelection();paintMap();}};
function atlasPoint(e){const c=$('atlas'),r=c.getBoundingClientRect();return [Math.max(0,Math.min(15,Math.floor((e.clientX-r.left)/r.width*16))),Math.max(0,Math.min(c.height/16-1,Math.floor((e.clientY-r.top)/r.height*c.height/16)))];}
let atlasStart=null;
$('atlas').onpointerdown=e=>{if(e.button!==0)return;e.preventDefault();atlasStart=atlasPoint(e);e.currentTarget.setPointerCapture(e.pointerId);state.atlasBox=[atlasStart,atlasStart];drawAtlas();};
$('atlas').onpointermove=e=>{if(atlasStart){state.atlasBox=[atlasStart,atlasPoint(e)];drawAtlas();}};
$('atlas').onpointerup=e=>{if(!atlasStart)return;const end=atlasPoint(e),start=atlasStart;atlasStart=null;const values=state.atlasCells;const pattern=MT.selection(values,16,values.length/16,start,end);if(pattern.cells.every(v=>v===null))return;setPattern(pattern);state.atlasBox=[start,end];drawAtlas();};
$('atlas').onpointercancel=()=>{atlasStart=null;};$('atlas-zoom').onchange=drawAtlas;
for(const id of ['zoom','overlay','grid-map','cursor-outline','player-view'])$(id).onchange=paintMap;
$('layer').onchange=()=>{renderSelection();paintMap();};
function point(e){const r=$('map').getBoundingClientRect();return [Math.floor((e.clientX-r.left)/r.width*state.map.width),Math.floor((e.clientY-r.top)/r.height*state.map.height)];}
function line(a,b,fn){const steps=Math.max(Math.abs(b[0]-a[0]),Math.abs(b[1]-a[1]));if(!steps){fn(...b);return;}for(let n=0;n<=steps;n++)fn(Math.round(a[0]+(b[0]-a[0])*n/steps),Math.round(a[1]+(b[1]-a[1])*n/steps));}
function smartEnabled(event){if(activeTerrain())return false;const p=currentPattern();return $('layer').value==='tiles'&&p.width===3&&p.height===3&&!p.cells.some(v=>v===null)&&Boolean($('smart-path').checked)!==Boolean(event.shiftKey);}
function applyCell(x,y,event={}){
 if(!state.map||state.map.readonly)return;
 if(activeTerrain()){applyTerrain([[x,y]]);return;}
 const p=brushPattern(),options=paintOptions();
 if(options.layer!=='tiles'&&(!Number.isInteger(p.cells[0])||p.cells[0]<0||p.cells[0]>(options.layer==='collision'?3:15)))return;
 if(smartEnabled(event))MT.smart(state.value.blocks,state.map,p,[[x,y]],options);else MT.stamp(state.value.blocks,state.map,p,x,y,options);
}
function snappedPoint(position,stroke,event){
 let p=[...position];
 if(event.ctrlKey||event.metaKey){if(!stroke.axis&& (p[0]!==stroke.last[0]||p[1]!==stroke.last[1])){stroke.anchor=[...stroke.last];stroke.axis=Math.abs(p[0]-stroke.last[0])>=Math.abs(p[1]-stroke.last[1])?'x':'y';}if(stroke.axis==='x')p[1]=stroke.anchor[1];if(stroke.axis==='y')p[0]=stroke.anchor[0];}
 else stroke.axis=null;
 const pattern=brushPattern();if(!smartEnabled(event))p=[stroke.start[0]+Math.round((p[0]-stroke.start[0])/pattern.width)*pattern.width,stroke.start[1]+Math.round((p[1]-stroke.start[1])/pattern.height)*pattern.height];
 return p;
}
function completeGesture(){const stroke=state.stroke;if(!stroke)return;
 if(stroke.before&&JSON.stringify(stroke.before)!==JSON.stringify(state.value)){state.undo.push(stroke.before);if(state.undo.length>60)state.undo.shift();state.redo=[];}
 state.stroke=null;state.dragBox=null;paintMap();dirty();}
$('map').oncontextmenu=e=>e.preventDefault();
$('map').onpointerdown=e=>{if(!syncMounts())return;
 if(!state.map||![0,1,2].includes(e.button))return;e.preventDefault();$('map').focus();$('map').setPointerCapture(e.pointerId);
 const p=point(e),tool=$('tool').value,scroll=$('map').parentElement;
 if(e.button===1||tool==='pan'){state.stroke={pan:true,origin:[e.clientX,e.clientY],scroll:[scroll.scrollLeft,scroll.scrollTop]};return;}
 if(e.button===2||tool==='picker'){state.stroke={pick:true,start:p,last:p};state.dragBox=[p,p];paintMap();return;}
 if(tool==='inspect'){const hits=[];for(const group of ['objects','warps','coord_events','bg_events'])for(const [i,event]of (state.map.events[group]||[]).entries())if(event.x===p[0]&&(event.y===p[1]||(group==='objects'&&event.y===p[1]+1)))hits.push([group,i]);if(hits.length)openMapContext(...hits[0]);return;}if(state.map.readonly)return;
 state.stroke={start:p,last:p,before:clone(state.value),axis:null,anchor:p};
 if(tool==='fill'){
  if(activeTerrain())applyTerrain(StudioTerrain.region(state.value,p,Boolean(e.ctrlKey||e.metaKey)));
  else if(smartEnabled(e))MT.smartFlood(state.value.blocks,state.map,currentPattern(),p,paintOptions(),Boolean(e.ctrlKey||e.metaKey));
  else MT.flood(state.value.blocks,state.map,brushPattern(),p,paintOptions(),Boolean(e.ctrlKey||e.metaKey));
  completeGesture();return;
 }
 if(['rect','maze','building'].includes(tool)){state.dragBox=[p,p];paintMap();return;}
 applyCell(...p,e);paintMap();
};
$('map').onpointermove=e=>{
 if(!state.map)return;const target=point(e);state.hover=target;state.hoverShift=e.shiftKey;
 const [x,y]=target;if(x>=0&&y>=0&&x<state.map.width&&y<state.map.height){const b=state.value.blocks[y*state.map.width+x];$('cell-info').textContent=`(${x}, ${y}) · #${b&1023} · 碰撞 ${(b>>10)&3} · 高度 ${b>>12}`;}
 const stroke=state.stroke;if(!stroke){paintMap();return;}
 if(stroke.pan){const scroll=$('map').parentElement;scroll.scrollLeft=stroke.scroll[0]-(e.clientX-stroke.origin[0]);scroll.scrollTop=stroke.scroll[1]-(e.clientY-stroke.origin[1]);return;}
 if(stroke.pick||['rect','maze','building'].includes($('tool').value)){stroke.last=target;state.dragBox=[stroke.start,target];paintMap();return;}
 const end=snappedPoint(target,stroke,e),pattern=brushPattern();
 if(smartEnabled(e))line(stroke.last,end,(px,py)=>applyCell(px,py,e));
 else {const grid=p=>[(p[0]-stroke.start[0])/pattern.width,(p[1]-stroke.start[1])/pattern.height];line(grid(stroke.last),grid(end),(px,py)=>applyCell(stroke.start[0]+px*pattern.width,stroke.start[1]+py*pattern.height,e));}
 stroke.last=end;paintMap();
};
$('map').onpointerup=e=>{const stroke=state.stroke;if(!stroke)return;
 if(stroke.pick){const pattern=MT.selection(state.value.blocks,state.map.width,state.map.height,stroke.start,point(e));pattern.fromMap=true;setPattern(pattern);}
 else if(!stroke.pan&&$('tool').value==='building'){try{MT.building(state.value.blocks,state.map,currentPattern(),stroke.start,point(e),paintOptions());}catch(error){message(error.message);}}
 else if(!stroke.pan&&$('tool').value==='maze'){
  try{const end=point(e),left=Math.max(0,Math.min(stroke.start[0],end[0])),top=Math.max(0,Math.min(stroke.start[1],end[1])),w=Math.floor((Math.abs(end[0]-stroke.start[0])+1)/2),h=Math.floor((Math.abs(end[1]-stroke.start[1])+1)/2);
   if(left+w*2>state.map.width||top+h*2>state.map.height)throw Error('迷宫区域超出地图');
   const wall=activeTerrain(),pattern=currentPattern();if(!wall&&!(pattern.width===3&&pattern.height===3))throw Error('先选择森林笔刷，或选取 3×3 墙体图块');
   for(let y=top;y<top+h*2;y++)for(let x=left;x<left+w*2;x++)if(state.protected.has(y*state.map.width+x))throw Error('迷宫区域包含事件，请先移动事件');
   const mask=StudioTerrain.maze(w,h,Number($('maze-seed').value)||1),points=[];
   const original=state.value;let next=clone(original);const floor=wall?0x3001:(Number($('maze-floor').value)&1023)|0x3000;
   for(let y=0;y<h*2;y++)for(let x=0;x<w*2;x++)next.blocks[(top+y)*next.width+left+x]=floor;
   for(let y=0;y<h;y++)for(let x=0;x<w;x++)if(mask[y*w+x])points.push([left+x*2,top+y*2]);
   if(wall){if(wall.kind!=='forest')throw Error('迷宫区域请选择森林笔刷，或使用 3×3 墙体选区');next=StudioTerrain.paint(next,state.map,wall,points,state.protected,true);}
   else MT.smart(next.blocks,state.map,{...pattern,cells:pattern.cells.map(v=>(v&1023)|0x3c00)},points,{layer:'tiles',copyAttributes:true,protected:state.protected});
   state.value=next;syncLayout();
  }catch(error){message(error.message);}
 }
 else if(!stroke.pan&&$('tool').value==='rect'){if(activeTerrain()){const end=point(e),points=[];for(let y=Math.min(stroke.start[1],end[1]);y<=Math.max(stroke.start[1],end[1]);y++)for(let x=Math.min(stroke.start[0],end[0]);x<=Math.max(stroke.start[0],end[0]);x++)points.push([x,y]);applyTerrain(points);}else MT.rectangle(state.value.blocks,state.map,brushPattern(),stroke.start,point(e),paintOptions());}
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
window.addEventListener('beforeunload',e=>{if(state.dirty||regions.dirty()){e.preventDefault();e.returnValue='';}});
(async()=>{try{state.catalog=await api('catalog');for(const [id,label] of [['maps','地图制作'],['regions','区域编辑'],['assets','像素素材'],...state.catalog.tables.filter(t=>t.id!=='dex').map(t=>[t.id,t.label])]){const button=document.createElement('button');button.textContent=label;button.dataset.id=id;button.onclick=()=>activate(id).catch(e=>message(e.message));$('activities').append(button);}await activate('maps');}catch(e){message(e.message);}})();

async function mountPixelAsset(bundle,kind,item){
 if(!pixelMapTarget)throw Error('请先在地图制作中选择一张地图，再将素材用于该地图');
 await activate('maps');const target=state.entries.find(e=>e.id===pixelMapTarget);if(!target)throw Error('目标地图不存在');await load(target);
 const generation=state.generation,data=await api('mount-asset',{id:state.selected,value:state.value,asset:bundle.id});
 const image=new Image();image.src=data.atlas;await image.decode();if(generation!==state.generation)return;
 beginChange();state.value=data.value;state.mountCache.set(JSON.stringify(data.value.custom_tilesets||[]),{image,valid:data.valid.filter(id=>id<state.map.extra_start||id>=data.custom_start),custom_start:data.custom_start,custom_packs:data.custom_packs});state.map.custom_packs=data.custom_packs;state.map.custom_start=data.custom_start;state.baseImage=image;state.image=image;state.baseValid=data.valid;state.atlasExtraKey=null;syncLayout();
 const pack=data.custom_packs.find(p=>p.id===bundle.id),metas=new Map(bundle.metatiles.map(m=>[m.id,m]));
 const block=id=>id===null?null:pack.metatiles[id]|((metas.get(id).collision||0)<<10)|((metas.get(id).elevation||0)<<12);
 const pattern=kind==='metatiles'?{width:1,height:1,cells:[block(item.id)],fromMap:true}:{width:item.width,height:item.height,cells:item.cells.map(block),fromMap:true};
 setPattern(pattern);$('copy-attributes').checked=true;$('tool').value='paint';$('atlas-category').value='custom';drawAtlas();dirty();
 message('素材已装入地图草稿，点击画布放置；保存地图后构建试玩。'+(pack.remapped?'当前地图无空闲调色板，已将新素材匹配到现有颜色，请检查预览。':''));
}

for(const [id,className,key]of [['toggle-nav','nav-collapsed','firered.studio.nav-collapsed'],['toggle-browser','browser-collapsed','firered.studio.browser-collapsed']]){
 try{document.body.classList.toggle(className,localStorage.getItem(key)==='1');}catch{}
 $(id).setAttribute('aria-expanded',String(!document.body.classList.contains(className)));
 $(id).onclick=()=>{const collapsed=document.body.classList.toggle(className);$(id).setAttribute('aria-expanded',String(!collapsed));try{localStorage.setItem(key,collapsed?'1':'0');}catch{}};
}

$('atlas-tabs').onkeydown=e=>{const tabs=Array.from($('atlas-tabs').children),index=tabs.indexOf(document.activeElement);if(index<0)return;let next;if(e.key==='ArrowRight')next=(index+1)%tabs.length;else if(e.key==='ArrowLeft')next=(index+tabs.length-1)%tabs.length;else if(e.key==='Home')next=0;else if(e.key==='End')next=tabs.length-1;else return;e.preventDefault();tabs[next].click();tabs[next].focus();};

function syncMounts(){
 const key=JSON.stringify(state.value.custom_tilesets||[]),cached=state.mountCache?.get(key);
 if(cached){if(state.baseImage!==cached.image){state.baseImage=cached.image;state.baseValid=cached.valid;state.map.custom_start=cached.custom_start;state.map.custom_packs=cached.custom_packs;state.atlasExtraKey=null;}return true;}
 if(state.mountPending!==key){const generation=state.generation;state.mountPending=key;api('preview-mounts',{id:state.selected,value:state.value}).then(async d=>{const image=new Image();image.src=d.atlas;await image.decode();if(generation!==state.generation)return;state.mountCache.set(key,{...d,image});state.mountPending=null;render();drawAtlas();renderSelection();}).catch(e=>{if(generation===state.generation){state.mountPending=null;message(e.message);}});}return false;
}
function contentKey(d){return d.table==='assets'?`firered.studio.pixel.v1.${d.id}`:`firered.studio.draft.v1.${d.table}.${d.id}`;}
async function contentContext(){
 const drafts=[];for(let i=0;i<localStorage.length;i++){const key=localStorage.key(i);try{if(key.startsWith('firered.studio.draft.v1.')&&!key.endsWith('.conflict')){const rest=key.slice('firered.studio.draft.v1.'.length),dot=rest.indexOf('.');if(dot>0)drafts.push({table:rest.slice(0,dot),id:rest.slice(dot+1),...JSON.parse(localStorage.getItem(key))});}else if(key.startsWith('firered.studio.pixel.v1.'))drafts.push({table:'assets',id:key.slice('firered.studio.pixel.v1.'.length),...JSON.parse(localStorage.getItem(key))});}catch{}}
 const p=state.activity==='assets'?pixels?.context():null;
 return {...(p?{...p,table:'assets'}:state.selected?{table:state.activity,id:state.selected,value:clone(state.value),revision:state.revision,selection:state.map?currentPattern():null}:{}),drafts};
}
async function currentContent(d){if(state.activity===d.table&&state.selected===d.id)return {value:clone(state.value),revision:state.revision};const p=pixels?.context();if(state.activity==='assets'&&d.table==='assets'&&p?.id===d.id)return {value:p.value,revision:p.revision};const local=localStorage.getItem(contentKey(d));if(local)return JSON.parse(local);return api('content?table='+encodeURIComponent(d.table)+'&id='+encodeURIComponent(d.id));}
async function refreshContent(){if(state.activity==='assets'){await pixels?.reload();return;}if(state.selected){const e=state.entries.find(e=>e.id===state.selected);if(e)await load(e);}}
async function applyContent(drafts){
 const receipt=[];for(const d of drafts){const current=await currentContent(d);if(current.revision!==d.revision||JSON.stringify(current.value)!==JSON.stringify(d.before))throw Error(d.id+' 的草稿已变化，请重新生成方案');receipt.push({d:clone(d),previous:localStorage.getItem(contentKey(d))});}
 try{for(const {d}of receipt)localStorage.setItem(contentKey(d),JSON.stringify({value:d.value,revision:d.revision}));}catch(e){for(const {d,previous}of receipt){if(previous===null)localStorage.removeItem(contentKey(d));else localStorage.setItem(contentKey(d),previous);}throw Error('浏览器草稿空间不足，整组未应用');}
 if(state.activity!=='assets')for(const {d}of receipt)if(d.table==='assets')pixels.invalidate(d.id);await refreshContent();return receipt;
}
async function undoContent(receipt){for(const {d}of receipt){const current=await currentContent(d);if(current.revision!==d.revision||JSON.stringify(current.value)!==JSON.stringify(d.value))throw Error(d.id+' 在应用后已有编辑或保存，请使用内容自身的撤销，避免覆盖手工修改');}for(const {d,previous}of receipt){if(previous===null)localStorage.removeItem(contentKey(d));else localStorage.setItem(contentKey(d),previous);}if(state.activity!=='assets')for(const {d}of receipt)if(d.table==='assets')pixels.invalidate(d.id);await refreshContent();}
async function saveContent(drafts){const values=[];for(const d of drafts)values.push({table:d.table,id:d.id,...await currentContent(d)});const result=await api('content-save',{drafts:values});for(const d of result.saved){const key=contentKey(d),local=localStorage.getItem(key),sent=values.find(v=>v.table===d.table&&v.id===d.id);if(local&&JSON.stringify(JSON.parse(local).value)===JSON.stringify(sent.value))localStorage.removeItem(key);}if(state.activity!=='assets')for(const d of drafts)if(d.table==='assets')pixels.invalidate(d.id);await refreshContent();}
async function openContent(d){await activate(d.table);if(d.table==='assets'){await pixels.load(d.id);return;}const entry=state.entries.find(e=>e.id===d.id);if(!entry)throw Error('未找到内容');await load(entry);}
const assistant=createAssistant({api,context:contentContext,apply:applyContent,undo:undoContent,save:saveContent,openTarget:openContent,importImage:async d=>{await activate('assets');await pixels.importDraft(d);},message});
$('assistant-open').onclick=assistant.toggle;

function newMapDialog(){
 const templates=state.catalog.maps.filter(m=>!m.custom);$('map-templates').replaceChildren(...templates.map(m=>{const o=document.createElement('option');o.value=m.id;return o;}));
 $('new-map-template').value=templates.some(m=>m.id===state.selected)?state.selected:'PalletTown';$('new-map-id').value='';$('new-map-error').textContent='';$('new-map-dialog').showModal();$('new-map-id').focus();
}
$('new-map').onclick=newMapDialog;$('close-new-map').onclick=()=>$('new-map-dialog').close();
$('new-map-form').onsubmit=async e=>{e.preventDefault();$('confirm-new-map').disabled=true;try{
 const d=await api('create-map',{id:$('new-map-id').value.trim(),template:$('new-map-template').value.trim(),width:Number($('new-map-width').value),height:Number($('new-map-height').value),fill:Number($('new-map-fill').value)|(Number($('new-map-elevation').value)<<12)|($('new-map-blocked').checked?3072:0)});
 state.catalog=await api('catalog');$('new-map-dialog').close();await activate('maps');await load(state.entries.find(m=>m.id===d.id));message('新地图已创建；可绘制地形，并从区域总览连接到其他地图。');
 }catch(e){$('new-map-error').textContent=e.message;}finally{$('confirm-new-map').disabled=false;}};
