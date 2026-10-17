// Pure metatile operations shared by pointer tools and behavior tests.
// A pattern contains full u16 map blocks; null cells are transparent stamps.
(function(root){
 const mod=(n,d)=>((n%d)+d)%d;
 function inside(map,x,y){return x>=0&&y>=0&&x<map.width&&y<map.height;}
 function sample(block,layer){return layer==='collision'?(block>>10)&3:layer==='elevation'?block>>12:block&1023;}
 function merge(old,value,layer,copyAttributes=false){
  if(layer==='collision')return (old&~3072)|((value&3)<<10);
  if(layer==='elevation')return (old&4095)|((value&15)<<12);
  return copyAttributes?value:(old&~1023)|(value&1023);
 }
 function selection(blocks,width,height,a,b){
  const x0=Math.max(0,Math.min(a[0],b[0])),y0=Math.max(0,Math.min(a[1],b[1]));
  const x1=Math.min(width-1,Math.max(a[0],b[0])),y1=Math.min(height-1,Math.max(a[1],b[1]));
  const cells=[];for(let y=y0;y<=y1;y++)for(let x=x0;x<=x1;x++)cells.push(blocks[y*width+x]);
  return {width:x1-x0+1,height:y1-y0+1,cells};
 }
 function valueAt(pattern,x,y,anchor){return pattern.cells[mod(y-anchor[1],pattern.height)*pattern.width+mod(x-anchor[0],pattern.width)];}
 function apply(blocks,map,x,y,value,options){
  if(value===null||!inside(map,x,y))return;
  const i=y*map.width+x,next=merge(blocks[i],value,options.layer,options.copyAttributes);
  if(options.protected?.has(i)&&(next&3072)!==(blocks[i]&3072))return;
  blocks[i]=next;
 }
 function stamp(blocks,map,pattern,x,y,options){
  for(let py=0;py<pattern.height;py++)for(let px=0;px<pattern.width;px++)
   apply(blocks,map,x+px,y+py,pattern.cells[py*pattern.width+px],options);
 }
 function rectangle(blocks,map,pattern,a,b,options){
  const left=Math.max(0,Math.min(a[0],b[0])),right=Math.min(map.width-1,Math.max(a[0],b[0]));
  const top=Math.max(0,Math.min(a[1],b[1])),bottom=Math.min(map.height-1,Math.max(a[1],b[1]));
  for(let y=top;y<=bottom;y++)for(let x=left;x<=right;x++)apply(blocks,map,x,y,valueAt(pattern,x,y,[left,top]),options);
 }
 function flood(blocks,map,pattern,start,options,global=false){
  const [sx,sy]=start;if(!inside(map,sx,sy))return;
  const target=sample(blocks[sy*map.width+sx],options.layer),region=[];
  if(global){for(let i=0;i<blocks.length;i++)if(sample(blocks[i],options.layer)===target)region.push(i);}
  else{
   const seen=new Uint8Array(blocks.length),queue=[sy*map.width+sx];seen[queue[0]]=1;
   for(let n=0;n<queue.length;n++){
    const i=queue[n];if(sample(blocks[i],options.layer)!==target)continue;region.push(i);
    const x=i%map.width,y=Math.floor(i/map.width);
    for(const [nx,ny]of [[x-1,y],[x+1,y],[x,y-1],[x,y+1]])if(inside(map,nx,ny)){
     const next=ny*map.width+nx;if(!seen[next]){seen[next]=1;queue.push(next);}
    }
   }
  }
  // Find the region before changing blocks so patterns cannot leak or truncate it.
  for(const i of region){const x=i%map.width,y=Math.floor(i/map.width);apply(blocks,map,x,y,valueAt(pattern,x,y,start),options);}
  return region;
 }
 function smart(blocks,map,pattern,points,options){
  if(pattern.width!==3||pattern.height!==3||pattern.cells.some(x=>x===null)||options.layer!=='tiles')return false;
  const family=new Set(pattern.cells.map(x=>x&1023)),affected=new Set();
  for(const [x,y]of points){
   if(!inside(map,x,y))continue;
   // Porymap uses a 2x2 core at the cursor and repairs its adjacent edge.
   for(let dy=0;dy<2;dy++)for(let dx=0;dx<2;dx++)apply(blocks,map,x+dx,y+dy,pattern.cells[4],options);
   for(let dy=-1;dy<=2;dy++)for(let dx=-1;dx<=2;dx++){
    if((dx===-1||dx===2)&&(dy===-1||dy===2))continue;
    if(inside(map,x+dx,y+dy))affected.add((y+dy)*map.width+x+dx);
   }
  }
  smartRetile(blocks,map,pattern,affected,options,family);return true;
 }
 function smartFlood(blocks,map,pattern,start,options,global=false){
  const region=flood(blocks,map,{width:1,height:1,cells:[pattern.cells[4]]},start,options,global)||[];
  const family=new Set(pattern.cells.map(v=>v&1023)),seen=new Set(region),queue=[...region];
  for(let n=0;n<queue.length;n++){const i=queue[n],x=i%map.width,y=Math.floor(i/map.width);
   for(const [nx,ny]of [[x-1,y],[x+1,y],[x,y-1],[x,y+1]])if(inside(map,nx,ny)){
    const j=ny*map.width+nx;if(!seen.has(j)&&family.has(blocks[j]&1023)){seen.add(j);queue.push(j);}
   }
  }
  smartRetile(blocks,map,pattern,seen,options,family);
 }
 function smartRetile(blocks,map,pattern,indices,options,family=new Set(pattern.cells.map(x=>x&1023))){
  const connected=(x,y)=>inside(map,x,y)&&family.has(blocks[y*map.width+x]&1023);
  // Cardinal-neighbor mapping to the selected 3x3 outline. No inner-corner tiles.
  const indexByMask=[4,4,4,6,4,4,0,3,4,8,4,7,2,5,1,4];
  const pending=[];
  for(const i of indices){if(!family.has(blocks[i]&1023))continue;const x=i%map.width,y=Math.floor(i/map.width);
   const mask=(connected(x,y-1)?1:0)|(connected(x+1,y)?2:0)|(connected(x,y+1)?4:0)|(connected(x-1,y)?8:0);
   pending.push([x,y,pattern.cells[indexByMask[mask]]]);
  }
  for(const [x,y,value] of pending)apply(blocks,map,x,y,value,options);
 }
 function building(blocks,map,pattern,a,b,options){
  if(!pattern.fromMap)throw Error('先从地图右拖复制完整建筑，或选择建筑预制件；这样才能保留门口与碰撞');
  if(pattern.width<4||pattern.height<5||pattern.cells.some(v=>v===null))throw Error('建筑拉伸需要至少 4×5 的完整建筑，包含屋顶中段、下檐和两行立面；其他结构请普通盖章');
  const doorIds=new Set(map.door_tiles||[]),doors=[];
  for(const bundle of map.custom_tilesets||[]){const pack=(map.custom_packs||[]).find(p=>p.id===bundle.id);if(pack)for(const meta of bundle.metatiles)if((meta.behavior&511)===0x69&&Number.isInteger(pack.metatiles[meta.id]))doorIds.add(pack.metatiles[meta.id]);}
  for(let x=1;x<pattern.width-1;x++)if(doorIds.has(pattern.cells[(pattern.height-1)*pattern.width+x]&1023))doors.push(x);
  if(doors.length!==1)throw Error('建筑选区底行需要一个真实门口；复杂建筑请普通盖章');
  const left=Math.max(0,Math.min(a[0],b[0])),top=Math.max(0,Math.min(a[1],b[1]));
  const width=Math.max(pattern.width,Math.abs(a[0]-b[0])+1),height=Math.max(pattern.height,Math.abs(a[1]-b[1])+1);
  if(left+width>map.width||top+height>map.height)throw Error('完整建筑超出地图，请扩大地图或缩小区域');
  for(let y=0;y<height;y++)for(let x=0;x<width;x++)if(options.protected?.has((top+y)*map.width+left+x))throw Error('建筑区域包含事件，请先移动事件或更换区域');
  const doorColumn=doors[0],door=width===pattern.width?doorColumn:Math.floor(width/2);
  const bays=Array.from({length:pattern.width-2},(_,i)=>i+1).filter(x=>x!==doorColumn);
  for(let y=0;y<height;y++)for(let x=0;x<width;x++){
   const sy=y===0?0:y>=height-3?pattern.height-(height-y):Math.max(1,pattern.height-4);
   let sx=width===pattern.width?x:x===0?0:x===width-1?pattern.width-1:y>=height-2?(x===door?doorColumn:bays[(x<door?x-1:x-door-1)%bays.length]):Math.floor(pattern.width/2);
   apply(blocks,map,left+x,top+y,pattern.cells[sy*pattern.width+sx],{...options,copyAttributes:true});
  }
 }

 root.StudioMapTools={sample,merge,selection,valueAt,stamp,rectangle,flood,smart,smartFlood,smartRetile,building};
 if(typeof module!=='undefined')module.exports=root.StudioMapTools;
})(globalThis);
