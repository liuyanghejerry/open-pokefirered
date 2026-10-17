(function(root){
 const neighbors=[[0,-1],[1,0],[0,1],[-1,0],[-1,-1],[1,-1],[1,1],[-1,1]];
 const inside=(d,x,y)=>x>=0&&y>=0&&x<d.width&&y<d.height;
 const normalize=m=>(m&15)|((m&9)===9?m&16:0)|((m&3)===3?m&32:0)|((m&6)===6?m&64:0)|((m&12)===12?m&128:0);
 function resize(d,width,height,fill,events){
  if(!Number.isInteger(width)||!Number.isInteger(height)||width<1||height<1||width>255||height>255)throw Error('地图宽高应为 1–255 格');
  if(width*height>16384)throw Error('地图最多 16384 格');
  if(width<d.width||height<d.height)for(const group of ['objects','warps','coord_events','bg_events'])for(const e of events[group]||[])if(e.x>=width||e.y>=height)throw Error(`缩小会裁掉 ${group} (${e.x},${e.y})，请先移动事件`);
  const blocks=Array(width*height).fill(fill);
  for(let y=0;y<Math.min(height,d.height);y++)for(let x=0;x<Math.min(width,d.width);x++)blocks[y*width+x]=d.blocks[y*d.width+x];
  return {...d,width,height,blocks,border_fill:fill};
 }
 function region(d,start,global=false){
  const [x,y]=start;if(!inside(d,x,y))return [];const target=d.blocks[y*d.width+x]&1023;
  if(global)return d.blocks.flatMap((b,i)=>(b&1023)===target?[[i%d.width,Math.floor(i/d.width)]]:[]);
  const queue=[[x,y]],seen=new Set([y*d.width+x]),result=[];
  for(let i=0;i<queue.length;i++){const [px,py]=queue[i];if((d.blocks[py*d.width+px]&1023)!==target)continue;result.push([px,py]);for(const [dx,dy]of neighbors.slice(0,4)){const nx=px+dx,ny=py+dy,j=ny*d.width+nx;if(inside(d,nx,ny)&&!seen.has(j)){seen.add(j);queue.push([nx,ny]);}}}return result;
 }
 function paint(d,map,brush,points,protectedCells=new Set(),autoCollision=true){
  const result=structuredClone(d),blocks=result.blocks;result.extra||=[];
  const hit=new Set(points.filter(([x,y])=>inside(d,x,y)).map(([x,y])=>y*d.width+x));
  const forest=(map.terrain||[]).find(p=>p.kind==='forest'),cells=new Map(),oldCells=[];
  const near=(x,y)=>points.some(([px,py])=>Math.abs(px-x)<=3&&Math.abs(py-y)<=3);
  if(forest){
   for(let y=1;y<d.height-1;y++)for(let x=0;x<d.width-1;x++)if([28,30].includes(blocks[y*d.width+x]&1023)&&[29,31].includes(blocks[y*d.width+x+1]&1023))cells.set(`${x},${y}`,[x,y]);
   oldCells.push(...cells.values());
   for(const [key,[x,y]]of cells){const footprint=[];for(let dy=-1;dy<2;dy++)for(let dx=0;dx<2;dx++)footprint.push((y+dy)*d.width+x+dx);
    if(footprint.some(i=>hit.has(i))&&!footprint.some(i=>protectedCells.has(i))){cells.delete(key);for(const i of footprint)blocks[i]=0x3001;}
   }
  }
  if(brush.kind==='forest'){
   for(const [px,py]of points){const x=Math.floor(px/2)*2,y=Math.floor(py/2)*2+1;if(!inside(d,x,y-1)||!inside(d,x+1,y+1))continue;
    let safe=true;for(let dy=-1;dy<2;dy++)for(let dx=0;dx<2;dx++)if(protectedCells.has((y+dy)*d.width+x+dx))safe=false;
    if(safe)cells.set(`${x},${y}`,[x,y]);
   }
  }else for(const i of hit){if(protectedCells.has(i))continue;
   const tile=brush.kind==='ground'?brush.tiles[(i%d.width*13+Math.floor(i/d.width)*7)%brush.tiles.length]:brush.center;
   blocks[i]=(autoCollision?(brush.id==='pond'?0x1000:0x3000):blocks[i]&~1023)|tile;
  }
  // Whole 2x3 tree footprints share canopy cells and terminate at clearings.
  if(forest){const ids=new Set(forest.tiles);for(const [x,y]of oldCells)if(near(x,y))for(let dy=-1;dy<2;dy++)for(let dx=0;dx<2;dx++){const i=(y+dy)*d.width+x+dx;if(ids.has(blocks[i]&1023)&&!protectedCells.has(i))blocks[i]=0x3001;}
   const put=(x,y,id,bits)=>{const i=y*d.width+x;if(inside(d,x,y)&&!protectedCells.has(i))blocks[i]=(autoCollision?bits:blocks[i]&~1023)|id;};
   for(const [x,y]of cells.values()){if(!near(x,y))continue;
    const left=!cells.has(`${x-2},${y}`),right=!cells.has(`${x+2},${y}`),below=cells.has(`${x},${y+2}`);
    put(x,y,left?30:28,0x400);put(x+1,y,right?31:29,0x400);
    put(x,y+1,below?(left?22:20):(left?38:36),0x400);put(x+1,y+1,below?(right?23:21):(right?39:37),0x400);
    if(!cells.has(`${x},${y-2}`)){put(x,y-1,14,0x3000);put(x+1,y-1,15,0x3000);}
   }
  }
  for(const preset of (map.terrain||[]).filter(p=>p.kind==='blob')){
   const family=new Set(preset.family);result.extra.forEach((e,i)=>{if(e.terrain===preset.id)family.add(map.extra_start+i);});
   // Reconnect only terrain actually added/removed by this stroke. Merely
   // drawing beside a native sea must not reinterpret its rocks or banks.
   const affected=new Set();for(let i=0;i<blocks.length;i++)if((blocks[i]!==d.blocks[i]&&(family.has(blocks[i]&1023)||family.has(d.blocks[i]&1023)))||(brush.id===preset.id&&hit.has(i))){const x=i%d.width,y=Math.floor(i/d.width);affected.add(i);for(const [dx,dy]of neighbors)if(inside(d,x+dx,y+dy))affected.add((y+dy)*d.width+x+dx);}
   const area=new Set(blocks.flatMap((v,i)=>family.has(v&1023)?[i]:[]));
   for(const i of area){if(protectedCells.has(i)||!affected.has(i))continue;const x=i%d.width,y=Math.floor(i/d.width);
    const mask=normalize(neighbors.reduce((m,[dx,dy],n)=>m|(inside(d,x+dx,y+dy)&&area.has((y+dy)*d.width+x+dx)?1<<n:0),0));
    let id=preset.variants[mask].id;
    if(id===null){let j=result.extra.findIndex(e=>e.terrain===preset.id&&e.mask===mask);if(j<0){j=result.extra.length;if(map.extra_start+j>=(map.custom_start||1024))throw Error('当前素材集的自动接边图块已满；本次笔画未应用');result.extra.push({terrain:preset.id,mask});}id=map.extra_start+j;}
    blocks[i]=(blocks[i]&~1023)|id;
   }
  }
  return result;
 }
 // Resolve connected edges from a snapshot, using each map's own tile family.
 // Callers supply the complete selected neighborhood; no tile IDs cross tilesets.
 function reconnect(maps,brushId='path'){
  const output=structuredClone(maps),family=(entry)=>{
   const p=entry.info.terrain.find(p=>p.id===brushId&&p.kind==='blob');
   if(!p)return null;const ids=new Set(p.family);
   (entry.value.extra||[]).forEach((e,i)=>{if(e.terrain===brushId)ids.add(entry.info.extra_start+i);});
   return {preset:p,ids};
  },families=Object.fromEntries(Object.entries(maps).map(([k,v])=>[k,family(v)]));
  const contains=(name,x,y)=>{const e=maps[name],f=families[name];return !!(e&&f&&inside(e.value,x,y)&&f.ids.has(e.value.blocks[y*e.value.width+x]&1023));};
  for(const [name,entry]of Object.entries(maps)){
   const f=families[name];if(!f)continue;
   const d=entry.value,out=output[name].value,links=entry.connections||[],protectedCells=new Set(entry.protected||[]);
   const sample=(x,y)=>{
    if(inside(d,x,y))return contains(name,x,y);
    for(const c of links){const other=maps[c.map_name];if(!other)continue;const t=other.value;let tx=x,ty=y;
     if(c.direction==='right'&&x>=d.width){tx=x-d.width;ty=y-c.offset;}
     else if(c.direction==='left'&&x<0){tx=x+t.width;ty=y-c.offset;}
     else if(c.direction==='down'&&y>=d.height){tx=x-c.offset;ty=y-d.height;}
     else if(c.direction==='up'&&y<0){tx=x-c.offset;ty=y+t.height;}
     else continue;
     if(inside(t,tx,ty))return contains(c.map_name,tx,ty);
    }return false;
   };
   for(let y=0;y<d.height;y++)for(let x=0;x<d.width;x++){
    if(x!==0&&y!==0&&x!==d.width-1&&y!==d.height-1)continue;
    // Do not reinterpret unrelated native banks or unconnected map edges.
    if(!links.some(c=>{const t=maps[c.map_name]?.value;if(!t)return false;return c.direction==='right'?x===d.width-1&&y>=c.offset&&y<c.offset+t.height:c.direction==='left'?x===0&&y>=c.offset&&y<c.offset+t.height:c.direction==='down'?y===d.height-1&&x>=c.offset&&x<c.offset+t.width:c.direction==='up'?y===0&&x>=c.offset&&x<c.offset+t.width:false;}))continue;
    const i=y*d.width+x;if(protectedCells.has(i)||!contains(name,x,y))continue;
    const mask=normalize(neighbors.reduce((m,[dx,dy],n)=>m|(sample(x+dx,y+dy)?1<<n:0),0));
    let id=f.preset.variants[mask].id;out.extra||=[];
    if(id===null){let j=out.extra.findIndex(e=>e.terrain===brushId&&e.mask===mask);if(j<0){j=out.extra.length;if(entry.info.extra_start+j>=(entry.info.custom_start||1024))throw Error('当前素材集的自动接边图块已满；接边未应用');out.extra.push({terrain:brushId,mask});}id=entry.info.extra_start+j;}
    out.blocks[i]=(out.blocks[i]&~1023)|id;
   }
  }return output;
 }
 // Shared UI/AI operation. Rect is inclusive; forest roots occupy one extra row.
 function buildMaze(d,map,{rect,seed=1,brush,pattern,floor},protectedCells=new Set(),smart){
  if(!Array.isArray(rect)||rect.length!==4||!rect.every(Number.isInteger))throw Error('迷宫 rect 需要四个整数');
  const [left,top,right,bottom]=rect,w=right-left+1,h=bottom-top+1;
  if(left<0||top<0||right>=d.width||bottom>=d.height||w<10||h<10||w%2||h%2)throw Error('迷宫区域需在地图内，宽高为至少10格的偶数');
  if(!Number.isInteger(seed)||seed<0||seed>4294967295)throw Error('迷宫种子需要 uint32 整数');
  const wall=brush===undefined?null:(map.terrain||[]).find(b=>b.id===brush);
  if(brush!==undefined&&wall?.kind!=='forest')throw Error('迷宫需要森林笔刷');
  if(wall&&(left%2||top%2||bottom+1>=d.height))throw Error('森林迷宫起点需偶数坐标，底部需额外一行树根空间');
  if(!wall&&(!pattern||pattern.width!==3||pattern.height!==3||pattern.cells?.length!==9||pattern.cells.some(v=>!Number.isInteger(v)||v<0||v>65535)||!smart))throw Error('迷宫需要完整3×3墙体图块');
  if(!wall&&(!Number.isInteger(floor)||floor<0||floor>1023))throw Error('迷宫地面需要有效元瓦片编号');
  const lastY=bottom+(wall?1:0),guard=new Set(protectedCells);
  // Forest sprites span 2x3 cells; protecting only outside pixels would leave
  // detached canopies/roots when the floor replacement bisects an old tree.
  if((map.terrain||[]).some(b=>b.kind==='forest'))for(let y=1;y<d.height-1;y++)for(let x=0;x<d.width-1;x++){
   if(![28,30].includes(d.blocks[y*d.width+x]&1023)||![29,31].includes(d.blocks[y*d.width+x+1]&1023))continue;
   let covered=0;
   for(let dy=-1;dy<=1;dy++)for(let dx=0;dx<2;dx++)if(x+dx>=left&&x+dx<=right&&y+dy>=top&&y+dy<=lastY)covered++;
   if(covered>0&&covered<6)throw Error('迷宫边界切过完整树木，请调整区域或先用地面笔刷移除整棵树');
  }
  for(let y=top;y<=lastY;y++)for(let x=left;x<=right;x++)if(guard.has(y*d.width+x))throw Error('迷宫区域包含事件，请先移动事件');
  for(let y=0;y<d.height;y++)for(let x=0;x<d.width;x++)if(x<left||x>right||y<top||y>lastY)guard.add(y*d.width+x);
  let next=structuredClone(d);const mask=maze(w/2,h/2,seed),points=[];
  for(let y=top;y<=lastY;y++)for(let x=left;x<=right;x++)next.blocks[y*d.width+x]=wall?0x3001:floor|0x3000;
  for(let y=0;y<h/2;y++)for(let x=0;x<w/2;x++)if(mask[y*w/2+x])points.push([left+x*2,top+y*2]);
  if(wall)next=paint(next,map,wall,points,guard,true);
  else smart(next.blocks,{...map,width:d.width,height:d.height},{...pattern,cells:pattern.cells.map(v=>(v&1023)|0x3c00)},points,{layer:'tiles',copyAttributes:true,protected:guard});
  return next;
 }
 // Seeded perfect maze: odd-cell corridors, with a continuous one-cell rim.
 function maze(width,height,seed=1){const cells=Array(width*height).fill(true);let rng=seed>>>0;const rand=n=>{rng=(Math.imul(rng,1664525)+1013904223)>>>0;return rng%n;};if(width<5||height<5)throw Error('迷宫区域至少 5×5 格');const stack=[[1,1]];cells[width+1]=false;while(stack.length){const [x,y]=stack.at(-1),options=[[2,0],[-2,0],[0,2],[0,-2]].filter(([dx,dy])=>x+dx>0&&y+dy>0&&x+dx<width-1&&y+dy<height-1&&cells[(y+dy)*width+x+dx]);if(!options.length){stack.pop();continue;}const [dx,dy]=options[rand(options.length)];cells[(y+dy/2)*width+x+dx/2]=false;cells[(y+dy)*width+x+dx]=false;stack.push([x+dx,y+dy]);}cells[width]=false;const exitY=height%2?height-2:height-3;cells[exitY*width+width-1]=false;if(width%2===0)cells[exitY*width+width-2]=false;return cells;}
 function mazeRegion(d,map,rect,options,protectedCells=new Set(),mapTools){
  const [left,top,right,bottom]=rect,width=right-left+1,height=bottom-top+1;
  if(!rect.every(Number.isInteger)||left<0||top<0||right>=d.width||bottom>=d.height||width<1||height<1)throw Error('迷宫区域超出地图');
  const forest=options.brush==='forest',brush=forest?(map.terrain||[]).find(b=>b.kind==='forest'):null;
  if(forest&&!brush)throw Error('当前地图没有森林素材');
  if(!forest&&(!options.pattern||options.pattern.width!==3||options.pattern.height!==3||options.pattern.cells.some(v=>v===null)))throw Error('墙体迷宫需要完整 3×3 图块');
  const w=Math.floor(width/2),h=Math.floor((height-(forest?1:0))/2);
  if(w<5||h<5)throw Error(forest?'森林迷宫至少 10×11 格（包含树根）':'墙体迷宫至少 10×10 格');
  for(let y=top;y<=bottom;y++)for(let x=left;x<=right;x++)if(protectedCells.has(y*d.width+x))throw Error('迷宫区域包含事件，请先移动事件');
  const mask=maze(w,h,options.seed),points=[];
  let local={...structuredClone(d),width,height,blocks:Array(width*height).fill(options.floor)};
  const localMap={...map,width,height};
  for(let y=0;y<h;y++)for(let x=0;x<w;x++)if(mask[y*w+x])points.push([x*2,y*2]);
  if(forest)local=paint(local,localMap,brush,points,new Set(),true);
  else mapTools.smart(local.blocks,localMap,{...options.pattern,cells:options.pattern.cells.map(v=>(v&1023)|0x3c00)},points,{layer:'tiles',copyAttributes:true});
  const result=structuredClone(d);result.extra=local.extra;
  for(let y=0;y<height;y++)for(let x=0;x<width;x++)result.blocks[(top+y)*d.width+left+x]=local.blocks[y*width+x];
  return result;
 }
 root.StudioTerrain={paint,resize,region,maze,mazeRegion,buildMaze,normalize,reconnect};if(typeof module!=='undefined')module.exports=root.StudioTerrain;
})(globalThis);
