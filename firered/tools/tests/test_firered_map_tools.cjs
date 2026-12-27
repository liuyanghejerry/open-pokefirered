const assert=require('node:assert/strict');
const M=require('../../crates/firered-web/web/studio/map-tools.js');
const map={width:5,height:4},opts={layer:'tiles'};
// Different collision/elevation values must not split a metatile fill region.
let cells=[0x3001,0x3c01,2,1,1, 1,2,2,2,1, 2,2,1,2,1, 1,2,2,2,1];
M.flood(cells,map,{width:2,height:1,cells:[7,8]},[0,0],opts);
assert.deepEqual(cells.slice(0,5),[0x3007,0x3c08,2,1,1]);assert.equal(cells[5],7);assert.equal(cells[12],1,'diagonal islands must remain unchanged');
M.flood(cells,map,{width:1,height:1,cells:[9]},[3,0],opts,true);
assert.equal(cells[12],9);assert.equal(cells[15],9);assert.equal(cells[0],0x3007);
// Capture a multi-tile building, clip stamping at the boundary, keep metadata.
const pattern=M.selection([1,2,3,4,5,6],3,2,[1,0],[2,1]);assert.deepEqual(pattern,{width:2,height:2,cells:[2,3,5,6]});
cells=Array(20).fill(0x3c01);M.stamp(cells,map,pattern,4,3,opts);assert.equal(cells[19],0x3c02);assert.equal(cells.length,20);
const masked={width:2,height:1,cells:[8,null]};M.stamp(cells,map,masked,0,0,opts);assert.equal(cells[0],0x3c08);assert.equal(cells[1],0x3c01);
M.rectangle(cells,map,{width:2,height:1,cells:[6,7]},[3,2],[1,1],opts);assert.deepEqual(cells.slice(6,9).map(v=>v&1023),[6,7,6]);
// Metadata editing and full-attribute copies protect event collision cells.
M.stamp(cells,map,{width:1,height:1,cells:[0]},0,0,{layer:'collision',protected:new Set([0])});assert.equal(cells[0],0x3c08);
M.stamp(cells,map,{width:1,height:1,cells:[4]},1,0,{layer:'elevation'});assert.equal(cells[1],0x4c01);
M.stamp(cells,map,{width:1,height:1,cells:[0x1002]},0,0,{layer:'tiles',copyAttributes:true,protected:new Set([0])});assert.equal(cells[0],0x3c08);
// Smart paths repair connected outer seams and retain unrelated materials.
const smartMap={width:9,height:7},pathPattern={width:3,height:3,cells:[10,11,12,13,14,15,16,17,18]};
cells=Array(63).fill(1);M.smart(cells,smartMap,pathPattern,[[3,3]],opts);
assert.deepEqual(M.selection(cells,9,7,[3,3],[4,4]).cells,[10,12,16,18]);
M.smart(cells,smartMap,pathPattern,[[5,3]],opts);assert.equal(cells[3*9+4],11,'previous corner becomes a continuous top edge');assert.equal(cells[3*9+6],12);assert.equal(cells[0],1);
const before=[...cells];M.smartRetile(cells,smartMap,pathPattern,new Set(cells.map((_,i)=>i)),opts);assert.deepEqual(cells,before,'retiling must be stable');
assert.equal(M.smart(cells,smartMap,{width:2,height:1,cells:[1,2]},[[1,1]],opts),false);
console.log('Map tools: pattern selection, masked/clipped stamps, connected/global fill, metadata preservation, event protection and smart-path seams passed.');
