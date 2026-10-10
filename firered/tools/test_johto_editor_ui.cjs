// Exercises actual editing/history code without substituting a browser for visual QA.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const path = require('node:path');
const elements = new Map();
function element(id){
  if (!elements.has(id)) elements.set(id,{value:'',disabled:false,hidden:false,style:{},dataset:{},
    getContext:()=>({clearRect(){},fillRect(){}}),addEventListener(){},replaceChildren(){},
    classList:{add(){},remove(){},toggle(){}},setAttribute(){}});
  return elements.get(id);
}
const store=new Map();
const context=vm.createContext({assert,console,Option:function(){},
  document:{getElementById:element,querySelectorAll:()=>[],addEventListener(){},createElement:()=>element(Math.random())},
  localStorage:{setItem:(k,v)=>store.set(k,v),getItem:k=>store.get(k),removeItem:k=>store.delete(k)},
  setTimeout:()=>0,clearTimeout(){}});
const script=fs.readFileSync(path.join(__dirname,'../crates/firered-web/web/editor/editor.js'),'utf8');
vm.runInContext(script.slice(0,script.indexOf('try{const {materials}')),context);
vm.runInContext(`
doc={id:'slowpoke-well',kind:'cave',corner_mode:'native',terrain:Array(18).fill('#'.repeat(20)),upper:Array(36).fill('1'.repeat(40))};
saved=JSON.stringify(doc);revision='revision';
transact(d=>setCell(d,10,8,'.'));
assert.equal(doc.terrain[8][10],'.');
for(const y of [16,17])for(const x of [20,21])assert.equal(doc.upper[y][x],'0','clearing rock must clear its unsupported upper layer');
assert.equal(history.length,1);
undo();assert.equal(doc.terrain[8][10],'#');assert.equal(doc.upper[16][20],'1');
redo();assert.equal(doc.terrain[8][10],'.');
assert.equal(JSON.parse(localStorage.getItem(draftKey())).document.terrain[8][10],'.');
transact(d=>setCell(d,2,8,'.'));assert.equal(future.length,0);
const before=JSON.stringify(doc);
for(const [x,y] of [[17,15],[7,11],[7,4],[6,2],[16,14]])setCell(doc,x,y,'~');
assert.equal(JSON.stringify(doc),before,'critical entry and NPC cells must remain intact');
setCell(doc,20,16,'upper');assert.equal(doc.upper[16][20],'0','upper rock requires support');
const points=[];line({x:0,y:0},{x:5,y:2},(x,y)=>points.push([x,y]));
assert.equal(points.length,6);assert.equal(JSON.stringify(points.at(-1)),'[5,2]');
setCell(doc,10,8,';');setCell(doc,10,8,'prop:c');
assert.equal(doc.terrain[8][10],';');assert.equal(doc.props[8][10],'c');
setCell(doc,10,8,'prop:-');assert.equal(doc.terrain[8][10],';');
setCell(doc,10,8,'prop:c');setCell(doc,10,8,'#');assert.equal(doc.props[8][10],'-');
doc.upper=Array(36).fill('0'.repeat(40));$('smart-upper').checked=true;paintCell(doc,8,8,'upper');
assert.equal(doc.upper.join('').split('1').length-1,24);
for(let y=7;y<=10;y++)for(let x=5;x<=10;x++)assert.equal(doc.upper[y][x],'1');
console.log('Editor behavior passed: stroke continuity, protected cells, upper support, undo/redo, draft persistence.');
`,context);
