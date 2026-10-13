const $ = id => document.getElementById(id);
const names = {roof:'屋顶瓦片',ridge:'屋脊',plaster:'灰泥墙面',cladding:'木护墙',foundation:'石墙基',window:'窗框与玻璃',door:'木门与门框',chimney:'烟囱'};
const clone = v => JSON.parse(JSON.stringify(v));
let doc, revision, saved='', history=[], future=[], brush='brush', ink=1, part='roof', lab=false, busy=false;
let previewImage, previewData, previewValid=false, sequence=0, timer, stroke, pixelStroke;
const canvas=$('map'),ctx=canvas.getContext('2d'),pc=$('part-canvas'),px=pc.getContext('2d');

async function api(path,body){
  const response=await fetch('/api/editor/'+path,body===undefined?{}:{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
  const data=await response.json();if(!response.ok)throw new Error(data.error||`请求失败 ${response.status}`);return data;
}
function status(text){$('status').textContent=text;}
function issueList(errors){$('issues').replaceChildren(...(errors.length?errors:['当前检查通过']).map(text=>{const li=document.createElement('li');li.textContent=text;if(errors.length)li.className='error';return li;}));}
function draftKey(){return 'johto.map-editor.draft.v1.'+doc.id;}
function updateControls(){
  const dirty=JSON.stringify(doc)!==saved;
  $('dirty').textContent=dirty?'未保存草稿':'源文件已保存';
  $('undo').disabled=busy||!history.length;$('redo').disabled=busy||!future.length;
  $('save').disabled=$('build').disabled=busy||!previewValid;
  for(const id of ['house-style','roof-course','corner-mode','part'])$(id).disabled=busy;
  $('project').disabled=busy;$('reload').disabled=busy;$('generate-upper').disabled=$('repair-upper').disabled=busy;
}
function changed(){
  ++sequence;previewValid=false;updateControls();
  try{localStorage.setItem(draftKey(),JSON.stringify({document:doc,revision}));}catch{status('浏览器草稿空间不足，请导出 JSON 保存');}
  draw();drawPart();clearTimeout(timer);timer=setTimeout(refresh,180);
}
function transact(edit){if(busy)return;const before=clone(doc);edit(doc);if(JSON.stringify(before)===JSON.stringify(doc))return;history.push(before);if(history.length>100)history.shift();future=[];changed();}
function undo(){if(busy||!history.length)return;future.push(clone(doc));doc=history.pop();syncFields();changed();}
function redo(){if(busy||!future.length)return;history.push(clone(doc));doc=future.pop();syncFields();changed();}
function syncFields(){
  const cave=doc.kind==='cave';$('cave-tools').hidden=!cave;$('building-tools').hidden=cave;$('part-section').hidden=cave;$('lab-tab').hidden=!cave;
  if(cave)$('corner-mode').value=doc.corner_mode;
  else{$('house-style').value=doc.style;$('roof-course').value=doc.roof_course;}
  $('reference').src=$('reference-link').href='/api/editor/reference?id='+(cave?'cave':'house');
  $('reference-caption').textContent=cave?'原生月见山 · 岩壁层次参考，非井下布局':'之前生成的房屋参考稿 · 与实际地图预览对照';
  drawPart();
}
async function loadProject(id){
  if(busy)return;busy=true;$('project').disabled=true;clearTimeout(timer);++sequence;previewValid=false;previewImage=null;previewData=null;lab=false;$('lab-shape').hidden=true;
  try{
    const data=await api('document?id='+encodeURIComponent(id));doc=data.document;revision=data.revision;saved=JSON.stringify(doc);history=[];future=[];
    let restored=false;try{const draft=JSON.parse(localStorage.getItem(draftKey()));if(draft&&draft.document.id===id&&draft.document.kind===doc.kind){await api('preview',{document:draft.document});doc=draft.document;revision=draft.revision;restored=JSON.stringify(doc)!==saved;}}catch{}
    $('map-tab').classList.add('selected');$('lab-tab').classList.remove('selected');syncFields();updateControls();await refresh();
    if(restored)status('已恢复本浏览器草稿；源文件变化时保存会提示冲突');
  }catch(e){status(e.message);issueList([e.message]);}finally{busy=false;updateControls();}
}
async function refresh(){
  if(!doc)return;const ticket=++sequence,snapshot=clone(doc),isLab=lab;previewValid=false;updateControls();status('正在预览…');
  try{
    const data=await api(isLab?'lab':'preview',{document:snapshot,shape:$('lab-shape').value});
    const img=new Image();img.src=data.image;await img.decode();
    if(ticket!==sequence)return;previewImage=img;previewData=data;previewValid=!data.errors?.length;
    issueList(data.errors||[]);for(const text of data.warnings||[]){const li=document.createElement('li');li.textContent=text;li.className='warning';$('issues').append(li);}$('budget').textContent=data.tiles?`${data.tiles}/1024 瓦片 · ${data.metatiles}/384 元瓦片`:'16 色 · 8 个可编辑组件';
    status(previewValid?'预览已更新 · 与地图导出共用生成规则':'当前草稿存在问题，修复后可保存');draw();updateControls();
  }catch(e){if(ticket!==sequence)return;previewValid=false;issueList([e.message]);status('预览失败，显示上次可渲染画面');updateControls();}
}
function draw(){
  if(!previewImage)return;canvas.width=previewImage.width;canvas.height=previewImage.height;const z=Number($('zoom').value);canvas.style.width=canvas.width*z+'px';canvas.style.height=canvas.height*z+'px';ctx.imageSmoothingEnabled=false;ctx.drawImage(previewImage,0,0);
  if(doc.kind==='cave'&&!lab){
    if($('collision').checked){for(let y=0;y<18;y++)for(let x=0;x<20;x++){ctx.fillStyle=doc.terrain[y][x]==='#'||doc.terrain[y][x]==='~'||(doc.props?.[y]?.[x]||'-')!=='-'?'#df685849':'#81d48b30';ctx.fillRect(x*16,y*16,16,16);}}
    if($('upper-overlay').checked){ctx.fillStyle='#ebbd624b';for(let y=0;y<36;y++)for(let x=0;x<40;x++)if(doc.upper[y][x]==='1')ctx.fillRect(x*8,y*8,8,8);}
    ctx.fillStyle='#f174697d';for(const [x,y] of previewData.adjusted||[])ctx.fillRect(x*8,y*8,8,8);
    if($('grid').checked){const step=$('material').value.includes('upper')?8:16;ctx.strokeStyle='#14211b60';ctx.lineWidth=.5;ctx.beginPath();for(let x=0;x<=canvas.width;x+=step){ctx.moveTo(x+.25,0);ctx.lineTo(x+.25,canvas.height);}for(let y=0;y<=canvas.height;y+=step){ctx.moveTo(0,y+.25);ctx.lineTo(canvas.width,y+.25);}ctx.stroke();}
    for(const a of previewData.anchors||[]){ctx.fillStyle='#162d25df';ctx.fillRect(a.x*16+2,a.y*16+3,12,10);ctx.fillStyle='#efebc3';ctx.font='8px sans-serif';ctx.fillText(a.label==='出口'?'↗':a.label==='B2F'?'B':'●',a.x*16+4,a.y*16+11);}
    if(stroke&&brush==='brush'){const key=stroke.step===8?'upper':stroke.value.startsWith('prop:')?'props':'terrain';const rows=doc[key]||Array(18).fill('-'.repeat(20));ctx.fillStyle='#f0cc8580';for(let y=0;y<rows.length;y++)for(let x=0;x<rows[y].length;x++)if(rows[y][x]!==(stroke.before[key]?.[y]?.[x]||'-'))ctx.fillRect(x*stroke.step,y*stroke.step,stroke.step,stroke.step);}
    if(stroke&&brush==='rect'){ctx.strokeStyle='#fff5b6';ctx.lineWidth=1;const s=stroke.step,x=Math.min(stroke.start.x,stroke.end.x),y=Math.min(stroke.start.y,stroke.end.y);ctx.strokeRect(x*s+.5,y*s+.5,(Math.abs(stroke.start.x-stroke.end.x)+1)*s-1,(Math.abs(stroke.start.y-stroke.end.y)+1)*s-1);}
  }
}
function at(event,target,step=1){const r=target.getBoundingClientRect();return {x:Math.floor((event.clientX-r.left)*target.width/r.width/step),y:Math.floor((event.clientY-r.top)*target.height/r.height/step)};}
const floorCodes='.,:;sp';
function setCell(d,x,y,value){
  const upper=value.includes('upper'),prop=value.startsWith('prop:'),key=upper?'upper':prop?'props':'terrain',w=upper?40:20,h=upper?36:18;
  if(x<0||y<0||x>=w||y>=h)return;
  if(!upper&&[[17,15],[7,11],[7,4],[6,2],[16,14]].some(p=>p[0]===x&&p[1]===y))return;
  if(value==='upper'&&d.terrain[Math.floor(y/2)][Math.floor(x/2)]!=='#')return;
  if(prop){if(!floorCodes.includes(d.terrain[y][x]))return;d.props??=Array(18).fill('-'.repeat(20));}
  const c=upper?(value==='upper'?'1':'0'):prop?value.slice(5):value;
  d[key][y]=d[key][y].slice(0,x)+c+d[key][y].slice(x+1);
  if(!upper&&!prop){
    if(c!=='#')for(let dy=0;dy<2;dy++)for(let dx=0;dx<2;dx++)setCell(d,x*2+dx,y*2+dy,'erase-upper');
    if(!floorCodes.includes(c)&&d.props)d.props[y]=d.props[y].slice(0,x)+'-'+d.props[y].slice(x+1);
  }
}
function paintCell(d,x,y,value){
  if(value==='upper'&&$('smart-upper').checked){const left=Math.floor((x-3)/2)*2+1,top=Math.floor((y-2)/2)*2+1;for(let dy=0;dy<4;dy++)for(let dx=0;dx<6;dx++)setCell(d,left+dx,top+dy,value);}
  else setCell(d,x,y,value);
}
function line(a,b,paint){let x=a.x,y=a.y,dx=Math.abs(b.x-x),sx=x<b.x?1:-1,dy=-Math.abs(b.y-y),sy=y<b.y?1:-1,err=dx+dy;for(;;){paint(x,y);if(x===b.x&&y===b.y)break;let e=err*2;if(e>=dy){err+=dy;x+=sx;}if(e<=dx){err+=dx;y+=sy;}}}
canvas.addEventListener('pointerdown',e=>{
  if(busy||!doc||doc.kind!=='cave'||lab||!previewImage||e.button!==0)return;e.preventDefault();canvas.focus();
  const value=$('material').value,step=value.includes('upper')?8:16,p=at(e,canvas,step);
  if(brush==='picker'){const key=step===8?'upper':value.startsWith('prop:')?'props':'terrain',c=doc[key]?.[p.y]?.[p.x];if(c===undefined)return;$('material').value=step===8?(c==='1'?'upper':'erase-upper'):key==='props'?'prop:'+c:c==='L'?'.':c;draw();return;}
  if(brush==='fill'){transact(d=>{const key=step===8?'upper':value.startsWith('prop:')?'props':'terrain';if(key==='props')d.props??=Array(18).fill('-'.repeat(20));const original=d[key][p.y]?.[p.x],pending=[p],seen=new Set();if(original===undefined)return;while(pending.length){const q=pending.pop(),k=q.x+','+q.y;if(seen.has(k)||d[key][q.y]?.[q.x]!==original)continue;seen.add(k);setCell(d,q.x,q.y,value);pending.push({x:q.x-1,y:q.y},{x:q.x+1,y:q.y},{x:q.x,y:q.y-1},{x:q.x,y:q.y+1});}});return;}
  ++sequence;previewValid=false;updateControls();
  stroke={before:clone(doc),start:p,end:p,last:p,step,value};canvas.setPointerCapture(e.pointerId);if(brush==='brush'){paintCell(doc,p.x,p.y,value);draw();}
});
canvas.addEventListener('pointermove',e=>{if(!doc||doc.kind!=='cave'||lab)return;const step=stroke?.step||($('material').value.includes('upper')?8:16),p=at(e,canvas,step);$('coords').textContent=`${p.x}, ${p.y} · ${step}px`;if(!stroke)return;stroke.end=p;if(brush==='brush'){line(stroke.last,p,(x,y)=>paintCell(doc,x,y,stroke.value));stroke.last=p;}draw();});
function finishStroke(){if(!stroke)return;const s=stroke;stroke=null;if(brush==='rect')for(let y=Math.max(0,Math.min(s.start.y,s.end.y));y<=Math.min(canvas.height/s.step-1,Math.max(s.start.y,s.end.y));y++)for(let x=Math.max(0,Math.min(s.start.x,s.end.x));x<=Math.min(canvas.width/s.step-1,Math.max(s.start.x,s.end.x));x++)setCell(doc,x,y,s.value);if(JSON.stringify(doc)!==JSON.stringify(s.before)){history.push(s.before);if(history.length>100)history.shift();future=[];changed();}else refresh();}
canvas.addEventListener('pointerup',finishStroke);canvas.addEventListener('pointercancel',finishStroke);

function drawPart(){
  if(!doc||doc.kind!=='building')return;const rows=doc.parts[part];pc.width=rows[0].length;pc.height=rows.length;const scale=part==='door'?10:12;pc.style.width=pc.width*scale+'px';pc.style.height=pc.height*scale+'px';px.clearRect(0,0,pc.width,pc.height);
  for(let y=0;y<rows.length;y++)for(let x=0;x<rows[0].length;x++){const i=parseInt(rows[y][x],16);if(i){px.fillStyle=doc.palette[i];px.fillRect(x,y,1,1);}}
  $('color').value=doc.palette[ink];$('color').disabled=ink===0;
  $('palette').replaceChildren(...doc.palette.map((c,i)=>{const b=document.createElement('button');b.dataset.index=i;b.style.background=c;b.title=`索引 ${i.toString(16)} ${i===0?'透明':c}`;b.setAttribute('aria-label',b.title);if(i===ink)b.classList.add('selected');b.onclick=()=>{ink=i;drawPart();};return b;}));
}
function paintPixel(p,color){doc.style='components';$('house-style').value='components';const rows=doc.parts[part];if(p.x<0||p.y<0||p.y>=rows.length||p.x>=rows[0].length)return;rows[p.y]=rows[p.y].slice(0,p.x)+color.toString(16)+rows[p.y].slice(p.x+1);}
pc.addEventListener('contextmenu',e=>e.preventDefault());
pc.addEventListener('pointerdown',e=>{if(busy||!doc||doc.kind!=='building')return;e.preventDefault();pixelStroke={before:clone(doc),last:at(e,pc),ink:e.button===2?0:ink};pc.setPointerCapture(e.pointerId);paintPixel(pixelStroke.last,pixelStroke.ink);drawPart();});
pc.addEventListener('pointermove',e=>{if(!pixelStroke)return;const p=at(e,pc);line(pixelStroke.last,p,(x,y)=>paintPixel({x,y},pixelStroke.ink));pixelStroke.last=p;drawPart();});
function finishPixels(){if(!pixelStroke)return;const before=pixelStroke.before;pixelStroke=null;if(JSON.stringify(before)!==JSON.stringify(doc)){history.push(before);if(history.length>100)history.shift();future=[];changed();}}
pc.addEventListener('pointerup',finishPixels);pc.addEventListener('pointercancel',finishPixels);

async function save(build=false){
  if(busy||!previewValid)return;busy=true;updateControls();status('保存可编辑源文件…');
  try{const snapshot=clone(doc),data=await api('save',{document:snapshot,revision});revision=data.revision;saved=JSON.stringify(snapshot);localStorage.removeItem(draftKey());
    if(build){await api('build',{});for(;;){await new Promise(r=>setTimeout(r,800));const job=await api('job');status(job.phase);if(!job.running){if(job.error)throw new Error(job.error);break;}}status('试玩已更新。返回试玩并刷新，即可继续原地验收。');}
    else status('源文件已保存；更新试玩后游戏才会使用新版本');
  }catch(e){status(e.message);issueList([e.message]);}finally{busy=false;updateControls();}
}
$('undo').onclick=undo;$('redo').onclick=redo;$('save').onclick=()=>save();$('build').onclick=()=>save(true);
$('project').onchange=()=>loadProject($('project').value);
for(const el of document.querySelectorAll('[data-tool]'))el.onclick=()=>{brush=el.dataset.tool;for(const b of document.querySelectorAll('[data-tool]'))b.classList.toggle('selected',b===el);};
for(const id of ['grid','collision','upper-overlay','zoom','material'])$(id).onchange=draw;
$('corner-mode').onchange=()=>transact(d=>d.corner_mode=$('corner-mode').value);
$('house-style').onchange=()=>transact(d=>d.style=$('house-style').value);
$('roof-course').onchange=()=>transact(d=>{d.roof_course=Number($('roof-course').value);d.style='components';syncFields();});
$('part').replaceChildren(...Object.entries(names).map(([value,text])=>new Option(text,value)));$('part').onchange=()=>{part=$('part').value;drawPart();};
$('color').onchange=()=>transact(d=>{d.palette[ink]=$('color').value;d.style='components';syncFields();});
$('repair-upper').onclick=async()=>{if(busy)return;const before=clone(doc);busy=true;updateControls();try{const data=await api('repair-upper',{document:clone(doc)});doc=data.document;history.push(before);future=[];changed();}catch(e){status(e.message);}finally{busy=false;updateControls();}};
$('generate-upper').onclick=async()=>{if(busy)return;const before=clone(doc);busy=true;updateControls();try{const data=await api('terraces',{document:clone(doc)});doc=data.document;history.push(before);future=[];changed();}catch(e){status(e.message);}finally{busy=false;updateControls();}};
$('lab-shape').onchange=()=>refresh();
$('map-tab').onclick=()=>{lab=false;$('lab-shape').hidden=true;$('map-tab').classList.add('selected');$('lab-tab').classList.remove('selected');refresh();};
$('lab-tab').onclick=()=>{lab=true;$('lab-shape').hidden=false;$('lab-tab').classList.add('selected');$('map-tab').classList.remove('selected');refresh();};
$('export').onclick=()=>{if(!doc)return;const a=document.createElement('a'),url=URL.createObjectURL(new Blob([JSON.stringify(doc,null,2)+'\n'],{type:'application/json'}));a.href=url;a.download=doc.id+'.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);};
$('import').onclick=()=>{if(!busy)$('import-file').click();};
$('import-file').onchange=async e=>{const file=e.target.files[0];if(!file||busy)return;try{if(file.size>262144)throw new Error('文件超过 256KB');const incoming=JSON.parse(await file.text());if(incoming.id!==doc.id)throw new Error('请先切换到对应项目再导入');await api('preview',{document:incoming});transact(()=>{doc=incoming;syncFields();});}catch(error){status(error.message);}finally{e.target.value='';}};
$('reload').onclick=()=>{if(!busy&&confirm('放弃此项目未保存的草稿，重新载入源文件？')){localStorage.removeItem(draftKey());loadProject(doc.id);}};
document.addEventListener('keydown',e=>{if(['INPUT','SELECT','TEXTAREA'].includes(e.target.tagName))return;if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='z'){e.preventDefault();e.shiftKey?redo():undo();return;}if(e.ctrlKey||e.metaKey)return;const key={b:'brush',r:'rect',g:'fill',i:'picker'}[e.key.toLowerCase()];if(key){e.preventDefault();document.querySelector(`[data-tool="${key}"]`).click();}});
try{const {materials}=await api('materials');for(const m of materials){if(![...$('material').options].some(o=>o.value===m.value))$('material').add(new Option(m.label,m.value));const b=document.createElement('button');b.title=m.group+' · '+m.label;const img=document.createElement('img');img.src=m.image;img.alt='';b.append(img,document.createTextNode(m.label));b.onclick=()=>{$('material').value=m.value;draw();};$('materials').append(b);}$('material').add(new Option('擦除岩石道具','prop:-'));const {projects}=await api('projects');$('project').replaceChildren(...projects.map(p=>new Option(p.label,p.id)));const requested=new URLSearchParams(location.search).get('project');const initial=projects.find(p=>p.id===requested)?.id||projects[0].id;$('project').value=initial;await loadProject(initial);}catch(e){status('无法连接本地编辑服务：'+e.message);issueList(['请使用 make -C firered/crates/firered-web serve 启动本地 MVP']);}

if(new URLSearchParams(location.search).has('embedded'))document.body.classList.add('embedded');

if(new URLSearchParams(location.search).has('components')){$('project').hidden=true;}
