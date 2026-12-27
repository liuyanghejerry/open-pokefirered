const assert=require('node:assert/strict'),{fill}=require('../../crates/firered-web/web/studio/pixel-tools.js');
const pixels=Array(64).fill(1),selection={x:2,y:2,w:3,h:3};fill(pixels,8,8,3,3,4,selection);
for(let y=0;y<8;y++)for(let x=0;x<8;x++)assert.equal(pixels[y*8+x],x>=2&&x<5&&y>=2&&y<5?4:1,'fill must respect the selected rectangle');
const before=[...pixels];fill(pixels,8,8,0,0,5,selection);assert.deepEqual(pixels,before,'click outside selection is a no-op');
const islands=[1,2,1,1,2,1,1,2,1];fill(islands,3,3,0,0,3,{x:0,y:0,w:3,h:2});assert.deepEqual(islands,[3,2,1,3,2,1,1,2,1]);
fill(islands,3,3,2,2,4);assert.deepEqual(islands,[3,2,4,3,2,4,1,2,4]);
const border=[1,1,1,1];fill(border,2,2,-1,1,2);assert.deepEqual(border,[1,1,1,1]);
console.log('Pixel fill checks passed: selection boundary, outside click, connected region and unrestricted legacy fill.');
