// Real browser canvas with delayed read-only thumbnail responses.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
(async()=>{const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1200,height:900}});try{
await page.goto((process.env.STUDIO_URL||'http://127.0.0.1:8081')+'/studio/');
await page.evaluate(async()=>{
 const {createRegionEditor}=await import('/studio/region-editor.js');
 document.body.replaceChildren();const container=document.createElement('div');container.style.cssText='width:1100px;height:800px';document.body.append(container);
 const png=color=>{const c=document.createElement('canvas');c.width=c.height=160;const ctx=c.getContext('2d');ctx.fillStyle=color;ctx.fillRect(0,0,160,160);return c.toDataURL();};
 const old=png('#ff0000'),fresh=png('#00ff00');let reads=0,calls=0;
 const api=async name=>{
  if(name==='regions'){reads++;return {revision:'r'+reads,value:{regions:[{id:'kanto',name:'Kanto',positions:{Test:{x:0,y:0}}}],links:[]},nodes:[{id:'Test',width:10,height:10,outdoors:true,region:'kanto',connections:[],warps:[]}]};}
  if(name.startsWith('map-thumbnail')){calls++;window.previewCalls=calls;if(calls===1)return new Promise(resolve=>window.releaseOld=()=>resolve({image:old}));return {image:fresh};}
  throw Error(name);
 };
 const header=Object.fromEntries(['save','undo','redo','dirty'].map(k=>[k,document.createElement('button')]));
 const editor=createRegionEditor({container,api,message:()=>{},openMap:()=>{},newMap:()=>{},header});
 window.previewEditor=editor;await editor.open();
});
await page.waitForFunction(()=>typeof window.releaseOld==='function');
await page.evaluate(async()=>{await window.previewEditor.reload();window.releaseOld();});
await page.waitForFunction(()=>Number(document.querySelector('#region-canvas').dataset.previewCount)>0);
await page.waitForTimeout(200);
const result=await page.evaluate(()=>{const c=document.querySelector('#region-canvas'),data=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let red=0,green=0;for(let i=0;i<data.length;i+=4){if(data[i]===255&&data[i+1]===0&&data[i+2]===0)red++;if(data[i]===0&&data[i+1]===255&&data[i+2]===0)green++;}return {red,green,calls:window.previewCalls};});
if(process.env.STUDIO_SCREENSHOT)await page.screenshot({path:process.env.STUDIO_SCREENSHOT});
console.log(JSON.stringify(result));assert.equal(result.red,0,'late old request must not replace current preview');assert(result.green>100,'current preview rendered');assert.equal(result.calls,2);
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
