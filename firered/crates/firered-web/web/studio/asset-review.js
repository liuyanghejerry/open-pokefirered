// Review indexed raster changes without modifying either proposal snapshot.
function raster(bundle,kind,item,frame){
 const v=bundle?.[kind]?.find(v=>v.id===item);if(!v)return null;
 if(kind==='sprites'&&!v.frames[frame])return null;
 return {...globalThis.StudioPixels.raster(bundle,kind,v,frame),palette:bundle.palette};
}
function color(r,x,y){if(!r||x>=r.width||y>=r.height)return null;const ink=r.pixels[y*r.width+x];return ink?r.palette[ink].toLowerCase():null;}
export function pixelDifference(a,b){
 const width=Math.max(a?.width||0,b?.width||0),height=Math.max(a?.height||0,b?.height||0),pixels=[];
 for(let y=0;y<height;y++)for(let x=0;x<width;x++)if(color(a,x,y)!==color(b,x,y))pixels.push([x,y]);
 return {width,height,pixels};
}
export function assetFrameChanges(before,after){
 const out=[];
 for(const kind of ['tiles','metatiles','prefabs','sprites']){
  const ids=new Set([...(before?.[kind]||[]),...(after?.[kind]||[])].map(v=>v.id));
  for(const id of ids){const old=before?.[kind]?.find(v=>v.id===id),next=after?.[kind]?.find(v=>v.id===id),count=kind!=='sprites'?1:Math.max(old?.frames.length||0,next?.frames.length||0);
   for(let frame=0;frame<count;frame++){
    const a=raster(before,kind,id,frame),b=raster(after,kind,id,frame),diff=pixelDifference(a,b);
    if(!a||!b||a.width!==b.width||a.height!==b.height||diff.pixels.length)out.push({kind,id,frame,before:a,after:b,changed:diff.pixels.length});
   }
  }
 }
 return out;
}
export function renderAssetReview(container,draft){
 if(draft.table==='project'){
  if(draft.world_review)renderWorldReview(container,draft.world_review);
  if(draft.asset_review_warning){const warning=document.createElement('p');warning.textContent=draft.asset_review_warning;container.append(warning);}
  for(const asset of draft.asset_reviews||[]){const section=document.createElement('section');const title=document.createElement('p');title.textContent='素材 · '+asset.id;section.append(title);renderAssetReview(section,asset);container.append(section);}return;
 }
 if(draft.table!=='assets')return;
 const changes=assetFrameChanges(draft.before,draft.value);if(!changes.length)return;
 const box=document.createElement('div');box.className='ai-asset-review';
 const title=document.createElement('p');title.textContent=`像素预览 · ${changes.length} 个素材 / 精灵帧有变化`;box.append(title);
 const select=document.createElement('select');select.setAttribute('aria-label','查看变化帧');changes.forEach((c,i)=>select.add(new Option(`${({tiles:'Tile',metatiles:'元瓦片',prefabs:'预制件',sprites:'精灵'})[c.kind]} ${c.id}${c.kind==='sprites'?' · 帧 '+(c.frame+1):''}`,String(i))));box.append(select);
 const count=document.createElement('p'),grid=document.createElement('div');grid.className='ai-asset-frames';box.append(count,grid);container.append(box);
 function draw(){
  const c=changes[Number(select.value)],diff=pixelDifference(c.before,c.after);count.textContent=`${c.changed} 个可见像素变化；帧号从 1 开始。差异图中红色标出变化位置。`;grid.replaceChildren();
  for(const [label,r,mask] of [['修改前',c.before,false],['修改后',c.after,false],['差异',null,true]]){
   const figure=document.createElement('figure'),caption=document.createElement('figcaption'),canvas=document.createElement('canvas');caption.textContent=label+(!r&&!mask?'（无此帧）':'');canvas.width=diff.width;canvas.height=diff.height;canvas.style.width=diff.width*3+'px';canvas.style.height=diff.height*3+'px';canvas.setAttribute('aria-label',`${c.id} 帧 ${c.frame+1} ${label}`);const ctx=canvas.getContext('2d');
   if(mask){ctx.fillStyle='#ff5364';for(const [x,y]of diff.pixels)ctx.fillRect(x,y,1,1);}else if(r){for(let y=0;y<r.height;y++)for(let x=0;x<r.width;x++){const fill=color(r,x,y);if(fill){ctx.fillStyle=fill;ctx.fillRect(x,y,1,1);}}}
   figure.append(caption,canvas);grid.append(figure);
  }
 }
 select.onchange=draw;draw();
}

export function worldChanges(before,after){
 const same=(a,b)=>JSON.stringify(a)===JSON.stringify(b),out=[];
 for(const id of new Set([...(before?.regions||[]),...(after?.regions||[])].map(r=>r.id))){
   const a=before?.regions.find(r=>r.id===id),b=after?.regions.find(r=>r.id===id);if(same(a,b))continue;
   const cells=Array.from({length:300},(_,i)=>i).filter(i=>a?.cells[i]!==b?.cells[i]);
   const locations=[];for(const key of new Set([...(a?.locations||[]),...(b?.locations||[])].map(l=>l.id))){
     const old=a?.locations.find(l=>l.id===key),next=b?.locations.find(l=>l.id===key);if(!same(old,next))locations.push({id:key,before:old,after:next});
   }out.push({id,before:a,after:b,cells,locations});
 }return out;
}
export function renderWorldReview(container,review){
 const changes=worldChanges(review.before,review.value);if(!changes.length)return;
 const el=(tag,text)=>{const e=document.createElement(tag);if(text!==undefined)e.textContent=text;return e;};
 const box=el('section');box.className='ai-world-review';box.append(el('h3','地区大地图修改预览'));
 for(const change of changes){
   const section=el('section');section.append(el('p',`${change.id} · ${change.cells.length} 格底图变化 · ${change.locations.length} 个地点变化`));
   if(change.before?.name!==change.after?.name)section.append(el('p',`地区名称：${change.before?.name??'（无）'} → ${change.after?.name??'（无）'}`));
   const frames=el('div');frames.className='ai-asset-frames';section.append(frames);
   for(const [title,region] of [['修改前',change.before],['修改后',change.after]]){
     const figure=el('figure'),canvas=el('canvas');canvas.width=160;canvas.height=120;canvas.style.width='240px';canvas.style.height='180px';canvas.setAttribute('aria-label',`${change.id} ${title}地区底图`);
     const ctx=canvas.getContext('2d');if(region){region.cells.forEach((v,i)=>{ctx.fillStyle=review.palette[v];ctx.fillRect(i%20*8,Math.floor(i/20)*8,8,8);});
       for(const l of region.locations){ctx.fillStyle=l.kind==='city'?'#d4664e':l.kind==='route'?'#e7ca72':'#536777';for(let y=0;y<l.height;y++)for(let x=0;x<l.width;x++)ctx.fillRect((l.x+x)*8+1,(l.y+y)*8+1,6,6);}
       ctx.strokeStyle='#ff5364';for(const i of change.cells)ctx.strokeRect(i%20*8+.5,Math.floor(i/20)*8+.5,7,7);
       ctx.strokeStyle='#ffe28a';for(const l of change.locations){const v=title==='修改前'?l.before:l.after;if(v)ctx.strokeRect(v.x*8+.5,v.y*8+.5,v.width*8-1,v.height*8-1);}
     }figure.append(el('figcaption',title+(region?'':'（无此地区）')),canvas);frames.append(figure);
   }
   section.append(el('p','红框为底图变化，黄框为地点变化；地点详情列在下方。'));
   const list=el('ul');for(const l of change.locations){const item=el('li',`${l.id} · ${!l.before?'新增':!l.after?'删除':'修改'}`);
     const labels={name:'名称',x:'横坐标',y:'纵坐标',width:'宽度',height:'高度',kind:'类型',maps:'地图绑定',fly:'飞行设置'};
     for(const key of Object.keys(labels)){const a=l.before?.[key],b=l.after?.[key];if(JSON.stringify(a)!==JSON.stringify(b))item.append(el('p',`${labels[key]}：${a===undefined?'（无）':JSON.stringify(a)} → ${b===undefined?'（无）':JSON.stringify(b)}`));}list.append(item);
   }section.append(list);box.append(section);
 }container.append(box);
}
