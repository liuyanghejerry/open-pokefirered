// Behavioral tests for the actual workbench code; not browser visual acceptance.
const assert=require('node:assert/strict'),vm=require('node:vm'),fs=require('node:fs'),path=require('node:path');
const nodes=new Map(),storage=new Map();
function node(id){if(!nodes.has(id))nodes.set(id,{value:'',style:{},dataset:{},children:[],tagName:'DIV',
 querySelector(){return null;},querySelectorAll(){return [];},pause(){},setAttribute(k,v){this[k]=v;},listeners:{},addEventListener(k,fn){this.listeners[k]=fn;},append(...c){this.children.push(...c);},replaceChildren(...c){this.children=c;},
 parentElement:{after(){}},classList:{toggle(){},contains(){return false;}},getContext:()=>({fillRect(){},drawImage(){},strokeRect(){},clearRect(){},beginPath(){},moveTo(){},lineTo(){},stroke(){}}),click(){this.onclick?.();}});return nodes.get(id);}
const context=vm.createContext({assert,structuredClone,console,URL,Blob,setTimeout(){},
 createRegionEditor:()=>({}),createContentAuthoring:()=>({}),createScriptDebugger:()=>({}),createAssistant:()=>({refreshFocus(){}}),choiceEditor:()=>null,
 writeEditorDraft:(key,value)=>{if(value===null)storage.delete(key);else storage.set(key,JSON.stringify(value));return Promise.resolve();},
 document:{querySelectorAll:()=>[],body:node('body'),getElementById:node,createElement:tag=>Object.assign(node(Math.random()),{tagName:tag.toUpperCase()})},
 window:{addEventListener(){}},localStorage:{getItem:k=>storage.get(k),setItem:(k,v)=>storage.set(k,v),removeItem:k=>storage.delete(k)}});
vm.runInContext(fs.readFileSync(path.join(require('node:path').dirname(__dirname),'../crates/firered-web/web/studio/map-tools.js'),'utf8'),context);
vm.runInContext(fs.readFileSync(path.join(require('node:path').dirname(__dirname),'../crates/firered-web/web/studio/audio-tools.js'),'utf8').replace(/export /g,''),context);
vm.runInContext(fs.readFileSync(path.join(require('node:path').dirname(__dirname),'../crates/firered-web/web/studio/record-identity.js'),'utf8').replace(/export /g,''),context);
let code=fs.readFileSync(path.join(require('node:path').dirname(__dirname),'../crates/firered-web/web/studio/studio.js'),'utf8');
vm.runInContext(code.replace(/^import .*\n/gm, '').replace(/^(?:const studioReady=)?\(async\(\)=>.*\n/gm, ''),context);
vm.runInContext(`
state.activity='species';state.selected='1';state.revision='abc';state.value={base_hp:45,enabled:true};state.baseline=clone(state.value);
let field=buildFields(45,['base_hp']);let input=field.children[1];input.value='46';input.listeners.change();
assert.equal(state.value.base_hp,46);assert.equal(state.undo.length,1);assert.equal(state.dirty,true);
assert.equal(JSON.parse(localStorage.getItem(draftKey())).value.base_hp,46);
$('undo').onclick();assert.equal(state.value.base_hp,45);assert.equal(state.dirty,false);
$('redo').onclick();assert.equal(state.value.base_hp,46);
input.value='no';input.listeners.change();assert.equal(state.value.base_hp,46);
state.map={width:3,height:1,events:{},readonly:false};state.image={};state.activity='maps';state.selected='test';state.value={width:3,height:1,blocks:[0x3001,0x3402,0x3803],extra:[]};state.baseline=clone(state.value);state.tile=9;
$('zoom').value='2';$('tool').value='paint';$('layer').value='tiles';applyCell(1,0);assert.equal(state.value.blocks[1],0x3409,'painting must preserve collision and elevation');
$('layer').value='collision';$('collision').value='3';applyCell(1,0);assert.equal(state.value.blocks[1],0x3c09);
$('layer').value='elevation';$('elevation').value='4';applyCell(1,0);assert.equal(state.value.blocks[1],0x4c09);
state.map.readonly=true;state.tile=3;$('tool').value='paint';$('layer').value='tiles';applyCell(1,0);assert.equal(state.value.blocks[1],0x4c09,'generated maps cannot be painted');
assert.equal(sameShape({party:[{level:5}]},{party:[{level:'5'}]}),false);
assert.equal(sameShape([1,2],[1]),false);assert.equal(sameShape([1,2],[4,5]),true);
console.log('Studio UI: typed forms, undo/redo, persistent drafts, independent map bitfields, generated-map protection passed.');
`,context);
