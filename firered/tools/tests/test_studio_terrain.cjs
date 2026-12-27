const assert=require('node:assert/strict'),{execFileSync}=require('node:child_process'),path=require('node:path');
const T=require('../../crates/firered-web/web/studio/terrain-tools.js'),MT=require('../../crates/firered-web/web/studio/map-tools.js');
const map=JSON.parse(execFileSync('python3',['-c',`import sys,json;sys.path.insert(0,'firered/tools');import firered_studio as s;d=s.read_map('PalletTown');print(json.dumps({k:d[k] for k in ('terrain','extra_start')}))`],{cwd:path.resolve(require('node:path').dirname(__dirname),'../..'),encoding:'utf8'}));
const empty=(w,h)=>({width:w,height:h,blocks:Array(w*h).fill(0x3001),extra:[]});
const rect=(l,t,r,b)=>Array.from({length:(r-l+1)*(b-t+1)},(_,i)=>[l+i%(r-l+1),t+Math.floor(i/(r-l+1))]);
const brush=id=>map.terrain.find(p=>p.id===id);
// Repeated road strokes must converge to the same topology as one rectangle,
// including native aliases returned for transitional one-cell corners.
let road=empty(16,16);for(const p of rect(3,3,10,10))road=T.paint(road,map,brush('path'),[p]);
const roadBatch=T.paint(empty(16,16),map,brush('path'),rect(3,3,10,10));
const topology=d=>d.blocks.map(b=>{const id=b&1023;return id<map.extra_start?id:d.extra[id-map.extra_start];});
assert.deepEqual(topology(road),topology(roadBatch),'continuous road must not leave spurious inner corners');
for(const p of map.terrain.filter(p=>p.kind==='blob'))for(const v of p.variants)if(v.id!==null)assert(p.family.includes(v.id),'emitted native aliases stay in terrain family');
// A native coastline with rocks must remain byte-for-byte unchanged when a
// road is drawn alongside it, even where it differs from the pond preset.
const coast=empty(16,16);for(let y=0;y<16;y++){coast.blocks[y*16+8]=0x1000|298;coast.blocks[y*16+9]=0x1000|(y%2?280:299);}
const beside=T.paint(coast,map,brush('path'),rect(5,2,7,13));
for(let y=0;y<16;y++)for(let x=8;x<16;x++)assert.equal(beside.blocks[y*16+x],coast.blocks[y*16+x],'neighboring sea is outside the road edit');
let d=empty(12,12);d=T.paint(d,map,brush('pond'),rect(3,3,8,8));
const family=new Set([...brush('pond').family,...d.extra.map((_,i)=>map.extra_start+i)]);
assert(family.has(d.blocks[5*12+5]&1023));assert.equal(d.blocks[0],0x3001);
d=T.paint(d,map,brush('grass'),[[3,3],[3,4],[4,3],[4,4]]);
assert(!family.has(d.blocks[3*12+3]&1023));assert.equal(d.blocks[5*12+5]&1023,305,'cutout must select the native northwest inner corner');
let trees=T.paint(empty(16,16),map,brush('forest'),rect(4,4,9,9));
assert.equal(trees.blocks[4*16+4]&1023,14);assert.equal(trees.blocks[4*16+5]&1023,15);
trees=T.paint(empty(16,16),map,brush('forest'),[[4,4]]);trees=T.paint(trees,map,brush('grass'),[[4,5]]);assert.equal(trees.blocks[4*16+4]&1023,1,'erase whole canopy');assert.equal(trees.blocks[6*16+5]&1023,1,'erase whole root');
const protectedCell=new Set([6*16+6]);const original=empty(16,16);const safe=T.paint(original,map,brush('forest'),rect(4,4,9,9),protectedCell);assert.equal(safe.blocks[6*16+6],original.blocks[6*16+6]);
const resized=T.resize({width:2,height:2,blocks:[1,2,3,4],extra:[]},3,3,7,{});assert.deepEqual(resized.blocks,[1,2,7,3,4,7,7,7,7]);assert.throws(()=>T.resize(resized,1,1,0,{warps:[{x:2,y:2}]}),/裁掉/);
const maze=T.maze(9,9,42);assert.deepEqual(maze,T.maze(9,9,42));assert.notDeepEqual(maze,T.maze(9,9,43));
const visited=new Set([9]),queue=[9];for(let n=0;n<queue.length;n++){const i=queue[n],x=i%9,y=Math.floor(i/9);for(const [dx,dy]of [[1,0],[-1,0],[0,1],[0,-1]]){const nx=x+dx,ny=y+dy,j=ny*9+nx;if(nx>=0&&ny>=0&&nx<9&&ny<9&&!maze[j]&&!visited.has(j)){visited.add(j);queue.push(j);}}}assert.equal(visited.size,maze.filter(v=>!v).length,'all corridors reachable');
const b=Array(12*12).fill(0),house={width:5,height:5,cells:Array.from({length:25},(_,i)=>i+1),fromMap:true};house.cells[21]=99;
MT.building(b,{width:12,height:12,door_tiles:[99]},house,[1,1],[9,7],{layer:'tiles',protected:new Set()});assert.equal(b[7*12+5],99,'door stays centered');assert.equal(b.filter(v=>v===99).length,1,'door must not repeat');assert.equal(b[3*12+2],8,'repeat roof middle, never eave');assert.equal(b[7*12+9],25);

console.log('Terrain passed: concave banks, whole-tree erase, event protection, resize stride, connected seeded maze, building doorway');
// A connected pair must match a single painted map at the seam, including
// diagonal corners, nonzero offsets and independent extra-tile allocations.
const tileAt=(d,x,y)=>{const id=d.blocks[y*d.width+x]&1023;return id<map.extra_start?id:d.extra[id-map.extra_start];};
for(const vertical of [false,true])for(const offset of [-2,0,2]){
 const a=T.paint(empty(8,8),map,brush('path'),rect(vertical?2:0,vertical?0:2,vertical?5:7,vertical?7:5));
 const b=T.paint(empty(8,8),map,brush('path'),rect(vertical?2-offset:0,vertical?0:2-offset,vertical?5-offset:7,vertical?7:5-offset));
 const entries={a:{value:a,info:map,connections:[{direction:vertical?'down':'right',offset,map_name:'b'}]},b:{value:b,info:map,connections:[{direction:vertical?'up':'left',offset:-offset,map_name:'a'}]}};
 const before=JSON.stringify(entries),joined=T.reconnect(entries);
 assert.equal(JSON.stringify(entries),before,'reconnection must not mutate input');
 const whole=T.paint(empty(vertical?12:16,vertical?16:12),map,brush('path'),rect(vertical?4:0,vertical?0:4,vertical?7:15,vertical?15:7));
 for(let n=2;n<=5;n++){
  assert.deepEqual(tileAt(joined.a.value,vertical?n:7,vertical?7:n),tileAt(whole,vertical?n+2:7,vertical?7:n+2));
  assert.deepEqual(tileAt(joined.b.value,vertical?n-offset:0,vertical?0:n-offset),tileAt(whole,vertical?n+2:8,vertical?8:n+2));
 }
 assert.deepEqual(T.reconnect(joined),joined,'reconnecting twice must be stable');
 const protectedIndex=vertical?7*8+3:3*8+7;entries.a.protected=[protectedIndex];
 assert.equal(T.reconnect(entries).a.value.blocks[protectedIndex],a.blocks[protectedIndex]);
 entries.a.connections=[];assert.deepEqual(T.reconnect(entries).a.value,a,'unconnected native edges must remain unchanged');
}
console.log('Connected terrain: four directions, offset signs, diagonals, snapshot purity, protected cells and repeat stability passed.');
// UI/AI shared maze operation: deterministic, atomic, protected and connected.
for(const brush of ['forest',undefined]){
 const src=empty(26,26),options={rect:[2,2,19,19],seed:42,...(brush?{brush}:{pattern:{width:3,height:3,cells:Array(9).fill(2)},floor:1})};
 const result=T.buildMaze(src,map,options,new Set(),MT.smart);
 assert.deepEqual(src,empty(26,26),'source unchanged');
 assert.deepEqual(result,T.buildMaze(src,map,options,new Set(),MT.smart));
 for(let y=0;y<26;y++)for(let x=0;x<26;x++)if(x<2||x>19||y<2||y>(brush?20:19))assert.equal(result.blocks[y*26+x],src.blocks[y*26+x]);
 assert.throws(()=>T.buildMaze(src,map,options,new Set([3*26+3]),MT.smart),/事件/);
 if(brush)assert.throws(()=>T.buildMaze(src,map,options,new Set([20*26+3]),MT.smart),/事件/);
 const pass=i=>(result.blocks[i]&0xc00)===0,seen=new Set(),q=[(brush?5:4)*26+2];seen.add(q[0]);
 for(let n=0;n<q.length;n++){const i=q[n],x=i%26,y=Math.floor(i/26);for(const [dx,dy] of [[1,0],[-1,0],[0,1],[0,-1]]){const nx=x+dx,ny=y+dy,j=ny*26+nx;if(nx>=2&&nx<=19&&ny>=2&&ny<=19&&pass(j)&&!seen.has(j)){seen.add(j);q.push(j);}}}
 assert(seen.has((brush?17:16)*26+19),'maze entrance connects to exit using actual collision');
 for(const seed of [true,-1,1.5,4294967296])assert.throws(()=>T.buildMaze(src,map,{...options,seed},new Set(),MT.smart),/种子/);
}
assert.throws(()=>T.buildMaze(empty(20,20),map,{rect:[1,0,18,17],seed:0,brush:'forest'}),/偶数/);
console.log('Shared maze passed: actual collision route, event footprint, deterministic generation, outside preservation');
// A maze must not cut a previously placed tree in half at the selection rim.
const crossingTree=T.paint(empty(26,26),map,brush('forest'),[[2,0]]);
assert.throws(()=>T.buildMaze(crossingTree,map,{rect:[2,2,19,19],seed:1,brush:'forest'}),/完整树木/);
assert.deepEqual(crossingTree,T.paint(empty(26,26),map,brush('forest'),[[2,0]]));

// Newly mounted doors are recognized before saving/reloading the map.
const mountedBuilding=Array(12*12).fill(0),mountedMap={width:12,height:12,door_tiles:[],custom_packs:[{id:'pack',metatiles:{door:99}}],custom_tilesets:[{id:'pack',metatiles:[{id:'door',behavior:0x69}]}]};
MT.building(mountedBuilding,mountedMap,house,[1,1],[9,7],{layer:'tiles',protected:new Set()});
assert.equal(mountedBuilding.filter(v=>v===99).length,1);assert.equal(mountedBuilding[7*12+5],99);
// Whole maze generation must leave adjacent scenery untouched, including odd
// origins where global forest snapping previously crossed the selection edge.
const region=[3,3,16,14],seed=42,base=empty(22,20);base.blocks.fill(0x3008);
const options={brush:'forest',floor:0x3001,seed};
const forestMaze=T.mazeRegion(base,map,region,options,new Set(),MT);
assert.deepEqual(forestMaze,T.mazeRegion(base,map,region,options,new Set(),MT));
assert.notDeepEqual(forestMaze.blocks,T.mazeRegion(base,map,region,{...options,seed:43},new Set(),MT).blocks);
for(let y=0;y<20;y++)for(let x=0;x<22;x++)if(x<3||x>16||y<3||y>14)assert.equal(forestMaze.blocks[y*22+x],base.blocks[y*22+x]);
assert.throws(()=>T.mazeRegion(base,map,region,options,new Set([5*22+5]),MT),/事件/);
assert.throws(()=>T.mazeRegion(base,map,[3,3,12,12],options,new Set(),MT),/树根/);
// Trace the actual unblocked corridor cells, not only the abstract maze mask.
const open=new Set();for(let y=3;y<=14;y++)for(let x=3;x<=16;x++)if(!(forestMaze.blocks[y*22+x]&0xc00))open.add(y*22+x);
const queue2=[6*22+3],seen2=new Set(queue2);assert(open.has(queue2[0]));
for(let n=0;n<queue2.length;n++)for(const j of [queue2[n]-22,queue2[n]+22,queue2[n]-1,queue2[n]+1])if(open.has(j)&&!seen2.has(j)){seen2.add(j);queue2.push(j);}
assert(seen2.has(10*22+16),'forest entrance reaches exit through actual walkable cells');
console.log('Maze region: deterministic seed, actual corridor reachability, odd-origin bounds and protected events passed.');
