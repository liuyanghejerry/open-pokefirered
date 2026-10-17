/* Semantic cave brushes share the validated source compiler with game export. */
(function(root){
 const copy=v=>structuredClone(v),floors='.,:;sp';
 function newDocument(id,width,height){
  if(!Number.isInteger(width)||!Number.isInteger(height)||width<1||height<1||width>255||height>255||width*height>16384)throw Error('洞穴宽高需要 1–255，总格数最多 16384');
  return {version:1,id,kind:'cave',width,height,terrain:Array(height).fill('.'.repeat(width)),upper:Array(height*2).fill('0'.repeat(width*2)),props:Array(height).fill('-'.repeat(width)),corner_mode:'native'};
 }
 function resize(value,width,height,events){
  const old=value.source_document;if(old.id==='slowpoke-well')throw Error('井下剧情地图仍保持原尺寸');
  const doc=newDocument(old.id,width,height);
  for(const e of [...events.objects||[],...events.warps||[],...events.coord_events||[],...events.bg_events||[]])if(e.x>=width||e.y>=height)throw Error('缩图会裁掉地图事件，请先移动事件');
  for(const [key,scale] of [['terrain',1],['props',1],['upper',2]])for(let y=0;y<Math.min(height,old.height)*scale;y++){
   const row=old[key]?.[y];if(row)doc[key][y]=row.slice(0,width*scale)+doc[key][y].slice(Math.min(width,old.width)*scale);
  }
  doc.corner_mode=old.corner_mode;
  return {...copy(value),width,height,blocks:Array(width*height).fill(0),source_document:doc};
 }
 const anchors=doc=>/^cave:Custom_[A-Za-z0-9_]+$/.test(doc.id)?[]:[[17,15],[7,11],[7,4],[6,2],[16,14]];
 function setCell(doc,x,y,value,protectedCells=new Set()){
  if(value==='clear-custom'){if(!protectedCells.has(y*doc.width+x))doc.custom_cells=(doc.custom_cells||[]).filter(c=>c.x!==x||c.y!==y);return;}
  const upper=value.includes('upper'),prop=value.startsWith('prop:'),scale=upper?2:1,w=doc.width*scale,h=doc.height*scale;
  if(x<0||y<0||x>=w||y>=h||protectedCells.has(Math.floor(y/scale)*doc.width+Math.floor(x/scale)))return;
  if(value==='upper'&&doc.terrain[Math.floor(y/2)][Math.floor(x/2)]!=='#')return;
  if(prop&&!floors.includes(doc.terrain[y][x]))return;
  const key=upper?'upper':prop?'props':'terrain',c=upper?(value==='upper'?'1':'0'):prop?value.slice(5):value;
  if(prop)doc.props||=Array(doc.height).fill('-'.repeat(doc.width));
  doc[key][y]=doc[key][y].slice(0,x)+c+doc[key][y].slice(x+1);
  if(!upper&&!prop){if(c!=='#')for(let dy=0;dy<2;dy++)for(let dx=0;dx<2;dx++)setCell(doc,x*2+dx,y*2+dy,'erase-upper',protectedCells);
   if(!floors.includes(c)&&doc.props)doc.props[y]=doc.props[y].slice(0,x)+'-'+doc.props[y].slice(x+1);}
 }
 function paintCustom(doc,pattern,mode,args,protectedCells=new Set()){
  const integer=n=>Number.isInteger(n),pair=p=>Array.isArray(p)&&p.length===2&&p.every(integer),w=doc.width,h=doc.height;
  if(!pattern||!integer(pattern.width)||!integer(pattern.height)||pattern.width<1||pattern.height<1||pattern.width>32||pattern.height>32||!Array.isArray(pattern.cells)||pattern.cells.length!==pattern.width*pattern.height||!pattern.cells.some(c=>c!==null))throw Error('无效自制图案');
  const known=new Set((doc.custom_tilesets||[]).flatMap(b=>(b.metatiles||[]).map(m=>b.id+':'+m.id)));
  if(pattern.cells.some(c=>c!==null&&(!c||typeof c.asset!=='string'||typeof c.metatile!=='string'||!known.has(c.asset+':'+c.metatile))))throw Error('自制图案引用未知元瓦片');
  const protectedSet=new Set(protectedCells);for(const[x,y]of anchors(doc))protectedSet.add(y*w+x);
  const eligible=(x,y)=>x>=0&&y>=0&&x<w&&y<h&&!protectedSet.has(y*w+x)&&floors.includes(doc.terrain[y][x])&&(!doc.props||doc.props[y][x]==='-');
  const current=new Map((doc.custom_cells||[]).map(c=>[c.y*w+c.x,c]));let changed=0;
  const put=(x,y,c)=>{if(c===null||!eligible(x,y))return;const at=y*w+x,old=current.get(at);if(old?.asset===c.asset&&old?.metatile===c.metatile)return;current.set(at,{x,y,asset:c.asset,metatile:c.metatile});changed++;};
  if(mode==='points'){
   if(!Array.isArray(args.points)||!args.points.length||args.points.length>16384||!args.points.every(pair))throw Error('自制画笔需要整数坐标列表');
   for(const [x,y]of args.points){if(pattern.cells.some((c,i)=>c!==null&&!eligible(x+i%pattern.width,y+Math.floor(i/pattern.width))))continue;pattern.cells.forEach((c,i)=>put(x+i%pattern.width,y+Math.floor(i/pattern.width),c));}
  }else if(mode==='rect'){
   const r=args.rect;if(!Array.isArray(r)||r.length!==4||!r.every(integer)||r[0]>r[2]||r[1]>r[3])throw Error('自制矩形需要顺序有效的整数边界');
   for(let y=Math.max(0,r[1]);y<=Math.min(h-1,r[3]);y++)for(let x=Math.max(0,r[0]);x<=Math.min(w-1,r[2]);x++)put(x,y,pattern.cells[((y-r[1])%pattern.height)*pattern.width+(x-r[0])%pattern.width]);
  }else if(mode==='fill'){
   if(!pair(args.start)||args.global!==undefined&&typeof args.global!=='boolean')throw Error('自制桶填需要 start 和可选 global');const[sx,sy]=args.start;
   if(!eligible(sx,sy))return 0;
   const tag=(x,y)=>{const c=current.get(y*w+x);return doc.terrain[y][x]+':'+(c?c.asset+':'+c.metatile:'');},target=tag(sx,sy),region=[];
   if(args.global){for(let y=0;y<h;y++)for(let x=0;x<w;x++)if(eligible(x,y)&&tag(x,y)===target)region.push([x,y]);}
   else{const seen=new Set(),queue=[[sx,sy]];for(let n=0;n<queue.length;n++){const[x,y]=queue[n],at=y*w+x;if(!eligible(x,y)||seen.has(at))continue;seen.add(at);if(tag(x,y)!==target)continue;region.push([x,y]);queue.push([x-1,y],[x+1,y],[x,y-1],[x,y+1]);}}
   const mod=(n,k)=>(n%k+k)%k;for(const[x,y]of region)put(x,y,pattern.cells[mod(y-sy,pattern.height)*pattern.width+mod(x-sx,pattern.width)]);
  }else throw Error('未知自制绘制方式');
  if(changed)doc.custom_cells=[...current.values()];return changed;
 }
 function create({state,$,message,render,dirty,beginChange}){
  let image=null,foregroundImage=null,lastKey='',requested='',timer,sequence=0,stroke=null,valid=false;
  const active=()=>Boolean(state.value?.source_document),doc=()=>state.value.source_document;
  const material=()=>$('terrain-brush').value.replace(/^cave:/,''),step=()=>material().includes('upper')?8:16;
  const api=async(path,body)=>{const r=await fetch('/api/editor/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)}),d=await r.json();if(!r.ok)throw Error(d.error||r.statusText);return d;};
  const protectedCells=()=>new Set([...state.protected||[],...(doc().id==='slowpoke-well'?[15*20+17,11*20+7,4*20+7,2*20+6,14*20+16]:[])]);
  function issues(data){$('cave-issues').textContent=[...(data.errors||[]),...(data.warnings||[])].join('；')||'洞穴检查通过';$('cave-issues').classList.toggle('error',Boolean(data.errors?.length));}
  async function setup(authoring){++sequence;clearTimeout(timer);stroke=null;image=null;foregroundImage=null;valid=false;requested=lastKey='';$('cave-controls').hidden=!authoring;$('cave-materials').hidden=!authoring;
   for(const id of ['resize-map','map-width','map-height'])$(id).disabled=authoring?.document.id==='slowpoke-well';$('layer').disabled=Boolean(authoring);
   for(const o of $('tool').options)if(['maze','building'].includes(o.value))o.disabled=Boolean(authoring);
   if(!authoring)return;
   const ticket=sequence;const im=new Image();im.src=authoring.preview.image;await im.decode();let fg=null;if(authoring.preview.foreground_image){fg=new Image();fg.src=authoring.preview.foreground_image;await fg.decode();}if(ticket!==sequence)return;image=im;foregroundImage=fg;
   valid=true;lastKey=JSON.stringify(authoring.document);issues(authoring.preview);$('cave-corners').value=doc().corner_mode;
   $('cave-materials').replaceChildren();for(const m of authoring.materials){const b=document.createElement('button'),img=new Image();img.src=m.image;img.alt='';b.append(img,document.createTextNode(m.label));b.onclick=()=>{$('terrain-brush').value='cave:'+m.value;$('tool').value='paint';};$('cave-materials').append(b);}
  }
  function schedule(){if(!active())return;const key=JSON.stringify(doc());if(key===lastKey||key===requested)return;valid=false;requested=key;const ticket=++sequence,map=state.selected;clearTimeout(timer);
   $('cave-issues').textContent='正在重算岩层与水岸…';timer=setTimeout(async()=>{try{const data=await api('preview',{document:JSON.parse(key)}),im=new Image();im.src=data.image;await im.decode();let fg=null;if(data.foreground_image){fg=new Image();fg.src=data.foreground_image;await fg.decode();}if(ticket!==sequence||map!==state.selected)return;image=im;foregroundImage=fg;valid=true;lastKey=key;requested='';issues(data);render();}catch(e){if(ticket===sequence){lastKey=key;requested='';$('cave-issues').textContent=e.message;message('洞穴预览未通过；草稿保留，可撤销或继续修正');}}},120);
  }
  function draw(ctx){if(!active())return false;schedule();if(image)ctx.drawImage(image,0,0);const d=doc();if($('overlay').checked)for(let y=0;y<d.height;y++)for(let x=0;x<d.width;x++)if('#~'.includes(d.terrain[y][x])||d.props?.[y]?.[x]&&d.props[y][x]!=='-'){ctx.fillStyle='#f4566266';ctx.fillRect(x*16,y*16,16,16);}
   if($('cave-upper-overlay').checked){ctx.fillStyle='#e9bf6e55';d.upper.forEach((row,y)=>[...row].forEach((v,x)=>{if(v==='1')ctx.fillRect(x*8,y*8,8,8);}));}
   if(stroke){ctx.strokeStyle='#fff1b3';ctx.strokeRect(Math.min(stroke.start[0],stroke.last[0])*stroke.step+.5,Math.min(stroke.start[1],stroke.last[1])*stroke.step+.5,(Math.abs(stroke.start[0]-stroke.last[0])+1)*stroke.step-1,(Math.abs(stroke.start[1]-stroke.last[1])+1)*stroke.step-1);}
   return true;
  }
  const point=(e,s)=>{const r=$('map').getBoundingClientRect();return [Math.floor((e.clientX-r.left)/r.width*$('map').width/s),Math.floor((e.clientY-r.top)/r.height*$('map').height/s)];};
  function paint(x,y,value,smart=true){if(value==='upper'&&smart&&$('cave-smart-upper').checked){const l=Math.floor((x-3)/2)*2+1,t=Math.floor((y-2)/2)*2+1;for(let dy=0;dy<4;dy++)for(let dx=0;dx<6;dx++)setCell(doc(),l+dx,t+dy,value,protectedCells());}else setCell(doc(),x,y,value,protectedCells());}
  function finish(){if(!stroke)return;const s=stroke;stroke=null;if(s.custom){if(s.tool==='rect')s.changed+=paintCustom(doc(),s.custom,'rect',{rect:[Math.min(s.start[0],s.last[0]),Math.min(s.start[1],s.last[1]),Math.max(s.start[0],s.last[0]),Math.max(s.start[1],s.last[1])]},protectedCells());if(JSON.stringify(s.before)!==JSON.stringify(state.value)){state.undo.push(s.before);state.redo=[];}else if(!s.changed)message('没有可放置的普通地面；岩壁、水域、道具和事件格保持原样');render();return;}if(s.tool==='rect')for(let y=Math.min(s.start[1],s.last[1]);y<=Math.max(s.start[1],s.last[1]);y++)for(let x=Math.min(s.start[0],s.last[0]);x<=Math.max(s.start[0],s.last[0]);x++)paint(x,y,s.value,false);
   if(JSON.stringify(s.before)!==JSON.stringify(state.value)){state.undo.push(s.before);state.redo=[];}render();}
  const canvas=$('map');
  function customPattern(){
   const p=state.pattern,lookup=new Map();for(const pack of state.map.custom_packs||[])for(const[id,number]of Object.entries(pack.metatiles))lookup.set(number,{asset:pack.id,metatile:id});
   if(!p?.cells?.some(v=>v!==null)||p.cells.some(v=>v!==null&&!lookup.has(v&1023)))return null;
   return {width:p.width,height:p.height,cells:p.cells.map(v=>v===null?null:lookup.get(v&1023))};
  }
  canvas.addEventListener('pointerdown',e=>{if(!active()||e.button===1||['inspect','pan'].includes($('tool').value))return;e.stopImmediatePropagation();e.preventDefault();canvas.focus();
   if(!$('terrain-brush').value.startsWith('cave:')){
    const pattern=customPattern(),p=point(e,16),tool=$('tool').value;if(e.button!==0||tool==='picker'||!pattern){message('请选择洞穴地形笔刷或已挂载的自制素材');return;}
    stroke={before:copy(state.value),start:p,last:p,step:16,tool,custom:pattern,changed:0};canvas.setPointerCapture(e.pointerId);
    if(tool==='fill'){stroke.changed=paintCustom(doc(),pattern,'fill',{start:p,global:Boolean(e.ctrlKey||e.metaKey)},protectedCells());finish();return;}
    if(tool==='paint')stroke.changed+=paintCustom(doc(),pattern,'points',{points:[p]},protectedCells());render();return;
   }
   const s=step(),p=point(e,s),value=material(),tool=$('tool').value,key=s===8?'upper':value.startsWith('prop:')?'props':'terrain';
   if(e.button===2||tool==='picker'){const c=doc()[key]?.[p[1]]?.[p[0]];if(c!==undefined)$('terrain-brush').value='cave:'+(s===8?(c==='1'?'upper':'erase-upper'):key==='props'?'prop:'+c:c==='L'&&doc().id==='slowpoke-well'?'.':c);return;}
   stroke={before:copy(state.value),start:p,last:p,step:s,value,tool};canvas.setPointerCapture(e.pointerId);
   if(tool==='fill'){const rows=doc()[key]||Array(doc().height).fill('-'.repeat(doc().width)),target=rows[p[1]]?.[p[0]],queue=[p],seen=new Set();for(let n=0;n<queue.length;n++){const [x,y]=queue[n],k=x+','+y;if(seen.has(k)||rows[y]?.[x]!==target||target===undefined)continue;seen.add(k);paint(x,y,value,false);queue.push([x-1,y],[x+1,y],[x,y-1],[x,y+1]);}finish();return;}
   if(tool==='paint')paint(...p,value);render();},true);
  canvas.addEventListener('pointermove',e=>{if(!stroke)return;e.stopImmediatePropagation();const p=point(e,stroke.step),last=stroke.last;stroke.last=p;if(stroke.custom){if(stroke.tool==='paint'){const pattern=stroke.custom,grid=q=>[Math.round((q[0]-stroke.start[0])/pattern.width),Math.round((q[1]-stroke.start[1])/pattern.height)],a=grid(last),b=grid(p),n=Math.max(Math.abs(b[0]-a[0]),Math.abs(b[1]-a[1])),points=[];for(let i=0;i<=n;i++)points.push([stroke.start[0]+Math.round(a[0]+(b[0]-a[0])*i/(n||1))*pattern.width,stroke.start[1]+Math.round(a[1]+(b[1]-a[1])*i/(n||1))*pattern.height]);stroke.changed+=paintCustom(doc(),pattern,'points',{points},protectedCells());}render();return;}if(stroke.tool==='paint'){const n=Math.max(Math.abs(p[0]-last[0]),Math.abs(p[1]-last[1]));for(let i=0;i<=n;i++)paint(Math.round(last[0]+(p[0]-last[0])*i/(n||1)),Math.round(last[1]+(p[1]-last[1])*i/(n||1)),stroke.value);}render();},true);
  for(const name of ['pointerup','pointercancel'])canvas.addEventListener(name,e=>{if(stroke){e.stopImmediatePropagation();finish();}},true);
  $('cave-upper-overlay').onchange=render;$('cave-corners').onchange=()=>{beginChange();doc().corner_mode=$('cave-corners').value;render();};
  for(const [id,path]of [['cave-repair','repair-upper'],['cave-generate','terraces']])$(id).onclick=async()=>{if(!active())return;const before=JSON.stringify(doc()),map=state.selected;try{const data=await api(path,{document:copy(doc())});if(map!==state.selected||before!==JSON.stringify(doc()))throw Error('草稿已改变，请重试');beginChange();state.value.source_document=data.document;render();}catch(e){message(e.message);}};
  $('cave-lab').onclick=async()=>{if(!active())return;try{const data=await api('lab',{document:copy(doc()),shape:$('cave-lab-shape').value});$('cave-lab-image').src=data.image;$('cave-lab-dialog').showModal();}catch(e){message(e.message);}};
  $('close-cave-lab').onclick=()=>$('cave-lab-dialog').close();
  return {active,setup,draw,schedule,drawForeground:ctx=>{if(foregroundImage)ctx.drawImage(foregroundImage,0,0);},ready:()=>valid&&!stroke&&lastKey===JSON.stringify(doc())&&!requested};
 }
 root.StudioCave={anchors,setCell,paintCustom,create,newDocument,resize};if(typeof module!=='undefined')module.exports=root.StudioCave;
})(globalThis);
