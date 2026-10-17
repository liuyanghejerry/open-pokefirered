// Edit an outside-map repeating pattern without touching playable terrain.
export function borderEditor({value,image,brush,selection,native,apply}) {
 const dialog=document.createElement('dialog');dialog.id='border-dialog';
 let pattern=structuredClone(value||{width:1,height:1,blocks:[brush]});
 const title=document.createElement('h2');title.textContent='图外边界图案';
 const note=document.createElement('p');note.textContent='点击格子使用当前图块（含碰撞与高度）。图案从地图原点向图外重复；地图内的内容保持原样。';
 const grid=document.createElement('canvas'),preview=document.createElement('canvas');grid.setAttribute('aria-label','边界图案画布');preview.setAttribute('aria-label','边界重复预览');
 const field=(label,v)=>{const l=document.createElement('label'),i=document.createElement('input');l.textContent=label;i.type='number';i.min=1;i.max=255;i.value=v;i.setAttribute('aria-label',label);l.append(i);dialog.append(l);return i;};
 dialog.append(title,note);const width=field('边界宽度',pattern.width),height=field('边界高度',pattern.height);
 function draw(){
  for(const [c,repeat] of [[grid,1],[preview,3]]){
   const cols=repeat===1?pattern.width:Math.min(pattern.width*3,12),rows=repeat===1?pattern.height:Math.min(pattern.height*3,12);c.width=cols*32;c.height=rows*32;c.style.maxWidth='100%';c.style.imageRendering='pixelated';
   const ctx=c.getContext('2d');ctx.imageSmoothingEnabled=false;ctx.fillStyle='#263139';ctx.fillRect(0,0,c.width,c.height);
   for(let y=0;y<rows;y++)for(let x=0;x<cols;x++){
    const tile=pattern.blocks[y%pattern.height*pattern.width+x%pattern.width]&1023;
    ctx.drawImage(image,tile%16*16,Math.floor(tile/16)*16,16,16,x*32,y*32,32,32);
    if(repeat===1){ctx.strokeStyle='#ffffff70';ctx.strokeRect(x*32+.5,y*32+.5,31,31);}
   }
  }
 }
 function resize(){const w=Number(width.value),h=Number(height.value);if(!Number.isInteger(w)||!Number.isInteger(h)||w<1||w>255||h<1||h>255||w*h>16384){width.value=pattern.width;height.value=pattern.height;return;}pattern={width:w,height:h,blocks:Array.from({length:w*h},(_,i)=>i%w<pattern.width&&Math.floor(i/w)<pattern.height?pattern.blocks[Math.floor(i/w)*pattern.width+i%w]:brush)};draw();}
 width.onchange=height.onchange=resize;
 grid.onclick=e=>{const r=grid.getBoundingClientRect(),x=Math.floor((e.clientX-r.left)/r.width*pattern.width),y=Math.floor((e.clientY-r.top)/r.height*pattern.height);if(x>=0&&x<pattern.width&&y>=0&&y<pattern.height){pattern.blocks[y*pattern.width+x]=brush;draw();}};
 const button=(label,fn)=>{const b=document.createElement('button');b.textContent=label;b.type='button';b.onclick=fn;return b;};
 const stamp=button('使用当前选区',()=>{pattern={width:selection.width,height:selection.height,blocks:selection.cells.map(v=>selection.fromMap?v:((brush&0xfc00)|(v&1023)))};width.value=pattern.width;height.value=pattern.height;draw();});
 stamp.disabled=!selection||selection.width>255||selection.height>255||selection.width*selection.height>16384||selection.cells.some(v=>v===null);
 const caption=document.createElement('p');caption.textContent='重复预览（最多展示 12 × 12 格）';
 dialog.append(stamp,button('恢复模板边界',()=>{pattern=structuredClone(native);width.value=pattern.width;height.value=pattern.height;draw();}),grid,caption,preview,button('取消',()=>dialog.close()),button('应用边界图案',()=>{apply(structuredClone(pattern));dialog.close();}));
 dialog.onclose=()=>dialog.remove();document.body.append(dialog);draw();dialog.showModal();return dialog;
}

export function caveBorderEditor({source,apply}){
 const dialog=document.createElement('dialog');dialog.id='cave-border-dialog';let pattern=structuredClone(source.border||{width:1,height:1,terrain:['-']}),ticket=0;
 const title=document.createElement('h2');title.textContent='洞穴图外边界';const note=document.createElement('p');note.textContent='材质会随岩层重新生成，重复接缝参与自动接边。图外区域始终阻挡通行。';dialog.append(title,note);
 const field=(label,v)=>{const l=document.createElement('label'),i=document.createElement('input');l.textContent=label;i.type='number';i.min=1;i.max=8;i.value=v;i.setAttribute('aria-label',label);l.append(i);dialog.append(l);return i;};
 const width=field('洞穴边界宽度',pattern.width),height=field('洞穴边界高度',pattern.height),material=document.createElement('select');material.setAttribute('aria-label','边界材质');
 const names={'-':'暗色空白','#':'基层岩石',H:'上层岩台','~':'水面','.':'碎石 A',',':'碎石 B',':':'碎石 C',';':'弧纹地面',s:'斜纹地面',p:'碎石 D'};
 for(const [key,label] of Object.entries(names)){const o=document.createElement('option');o.value=key;o.textContent=label;material.append(o);}
 const grid=document.createElement('div');grid.style.display='grid';const preview=document.createElement('img');preview.alt='洞穴边界自动接边预览';preview.style.imageRendering='pixelated';preview.hidden=true;
 const button=(label,fn)=>{const b=document.createElement('button');b.type='button';b.textContent=label;b.onclick=fn;return b;};
 const commit=button('应用洞穴边界',()=>{apply(structuredClone(pattern));dialog.close();});commit.disabled=true;
 function draw(){ticket++;commit.disabled=true;preview.hidden=true;grid.style.gridTemplateColumns=`repeat(${pattern.width}, 48px)`;grid.replaceChildren();pattern.terrain.forEach((row,y)=>[...row].forEach((v,x)=>{const b=button(v,()=>{pattern.terrain[y]=pattern.terrain[y].slice(0,x)+material.value+pattern.terrain[y].slice(x+1);draw();});b.title=names[v];b.setAttribute('aria-label',`边界格 ${x},${y} ${names[v]}`);grid.append(b);}));}
 function resize(){const w=Number(width.value),h=Number(height.value);if(!Number.isInteger(w)||!Number.isInteger(h)||w<1||w>8||h<1||h>8){width.value=pattern.width;height.value=pattern.height;return;}pattern={width:w,height:h,terrain:Array.from({length:h},(_,y)=>Array.from({length:w},(_,x)=>pattern.terrain[y]?.[x]||'-').join(''))};draw();}
 width.onchange=height.onchange=resize;
 const check=button('预览自动接边',async()=>{const current=++ticket;check.disabled=true;try{const r=await fetch('/api/editor/preview',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({document:{...source,border:pattern}})}),data=await r.json();if(!r.ok)throw Error(data.error);if(current!==ticket)return;preview.src=data.border_image;preview.width=pattern.width*48;preview.height=pattern.height*48;preview.hidden=false;commit.disabled=Boolean(data.errors?.length);note.textContent=data.errors?.join('；')||'预览通过。保存并构建后生效。';}catch(e){if(current===ticket)note.textContent=e.message;}finally{check.disabled=false;}});
 dialog.append(material,grid,check,preview,button('取消',()=>dialog.close()),commit);dialog.onclose=()=>{ticket++;dialog.remove();};document.body.append(dialog);draw();dialog.showModal();return dialog;
}
