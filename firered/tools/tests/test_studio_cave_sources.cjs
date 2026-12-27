const assert=require('node:assert/strict'),C=require('../../crates/firered-web/web/studio/cave-tools.js');
const doc=C.newDocument('Studio_Cave',9,7),events={objects:[{x:7,y:5}]};
C.setCell(doc,4,3,'#');C.setCell(doc,8,6,'upper');C.setCell(doc,2,2,'prop:c');C.setCell(doc,1,1,'L');
const original=structuredClone(doc),value={width:9,height:7,blocks:Array(63).fill(0),source_document:doc};
const grown=C.resize(value,12,10,events);assert.deepEqual(doc,original);assert.equal(grown.source_document.terrain[3][4],'#');assert.equal(grown.source_document.upper[6][8],'1');assert.equal(grown.source_document.props[2][2],'c');assert.equal(grown.source_document.terrain[1][1],'L');assert.equal(grown.source_document.terrain[9],'.'.repeat(12));assert.equal(grown.source_document.upper.length,20);assert.equal(grown.source_document.upper[0].length,24);
assert.throws(()=>C.resize(value,5,5,events),/裁掉/);const small=C.resize(grown,6,4,{objects:[]});assert.equal(small.source_document.upper[6][8],'1');assert.equal(small.source_document.props[2][2],'c');assert.equal(small.blocks.length,24);
C.setCell(small.source_document,4,3,'.');assert.equal(small.source_document.upper[6][8],'0');assert.throws(()=>C.resize(value,0,4,events));assert.throws(()=>C.newDocument('Studio_Cave',200,200));
assert.throws(()=>C.resize({...value,source_document:{...doc,id:'slowpoke-well'}},12,10,events),/原尺寸/);
console.log('Cave sources: resize preserves terrain/upper/props/ladders, expansion fills, crop protects events, paint removes unsupported upper cells, legacy map locked.');
