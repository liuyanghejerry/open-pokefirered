// Controlled thumbnail latency/failure in a real canvas; no content writes.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),fs=require('node:fs'),assert=require('node:assert/strict');
(async()=>{const b=await chromium.launch(),p=await b.newPage({viewport:{width:1300,height:1000}}),out=process.env.STUDIO_FOCUS_OUTPUT,errors=[];p.on('pageerror',e=>errors.push(e.message));try{
 await p.goto((process.env.STUDIO_URL||'http://127.0.0.1:8081')+'/studio/');
 await p.evaluate(async()=>{
  const {createRegionEditor}=await import('/studio/region-editor.js');document.body.replaceChildren();localStorage.clear();
  const container=document.createElement('div');container.style.cssText='width:1200px;height:900px';document.body.append(container);
  const c=document.createElement('canvas');c.width=c.height=160;const ctx=c.getContext('2d');ctx.fillStyle='#ff00ff';ctx.fillRect(0,0,160,160);const image=c.toDataURL();let revision=0;window.delayThumbnail=true;window.failThumbnail=false;
  const api=async route=>{
   if(route==='regions')return {revision:'r'+(++revision),value:{regions:[{id:'kanto',name:'Test',positions:{Test:{x:0,y:0}}}],links:[]},nodes:[{id:'Test',width:10,height:10,outdoors:true,connections:[],warps:[]}]};
   if(route==='world-maps')return {revision:'w1',palette:['#224488','#44aa66','#eeddaa','#667744','#eeeeff'],value:{regions:[{id:'kanto',name:'World',width:20,height:15,cells:Array(300).fill(1),locations:[{id:'CITY',name:'City',kind:'city',x:3,y:4,width:2,height:1,maps:['Test']}]}]}};
   if(route.startsWith('map-thumbnail')){if(window.delayThumbnail)await new Promise(r=>window.releaseThumbnail=r);return {image:window.failThumbnail?'bad-png':image};}
   throw Error(route);
  };
  const header=Object.fromEntries(['save','undo','redo','dirty'].map(k=>[k,document.createElement('button')]));window.editor=createRegionEditor({container,api,message:()=>{},openMap:()=>{},newMap:()=>{},header});await window.editor.open();
 });
 await p.waitForFunction(()=>typeof window.releaseThumbnail==='function');await p.evaluate(()=>{window.captureDone=false;window.capture=window.editor.assistantVisual().then(v=>{window.picture=v;window.captureDone=true;});});
 await p.waitForTimeout(100);assert.equal(await p.evaluate(()=>window.captureDone),false,'must not capture placeholder while thumbnail is pending');
 await p.evaluate(()=>window.releaseThumbnail());await p.waitForFunction(()=>window.captureDone);let picture=await p.evaluate(()=>window.picture);assert.equal(picture.kind,'region');assert.equal(picture.maps.length,1);
 const magenta=await p.evaluate(async()=>{const im=new Image();im.src=window.picture.image;await im.decode();const c=document.createElement('canvas');c.width=im.width;c.height=im.height;c.getContext('2d').drawImage(im,0,0);const d=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let count=0;for(let i=0;i<d.length;i+=4)if(d[i]===255&&d[i+1]===0&&d[i+2]===255)count++;return count;});assert(magenta>100);
 await p.evaluate(async()=>{await window.editor.reload();window.stale=window.editor.assistantVisual().then(()=>({accepted:true}),e=>({error:e.message}));});await p.locator('#region-canvas').dispatchEvent('wheel',{deltaY:-100});await p.evaluate(()=>window.releaseThumbnail());const stale=await p.evaluate(()=>window.stale);assert(stale.error.includes('已变化'));
 await p.evaluate(async()=>{await window.editor.reload();window.changed=window.editor.assistantVisual().then(()=>({accepted:true}),e=>({error:e.message}));localStorage.setItem('firered.studio.draft.v1.events.Test',JSON.stringify({value:{objects:[],warps:[],connections:[]},revision:'test'}));window.releaseThumbnail();});const changed=await p.evaluate(()=>window.changed);assert(changed.error.includes('已变化'));await p.evaluate(()=>localStorage.clear());
 await p.evaluate(async()=>{window.delayThumbnail=false;window.failThumbnail=true;await window.editor.reload();});const failure=await p.evaluate(()=>window.editor.assistantVisual().then(()=>({accepted:true}),e=>({error:e.message})));assert(failure.error.includes('未能加载'));
 await p.getByRole('tab',{name:'玩家地区大地图',exact:true}).click();const world=await p.evaluate(()=>window.editor.assistantVisual());assert.equal(world.kind,'world');assert.equal(world.region_id,'kanto');assert.equal(world.selected,null);
 const bounds=await p.locator('#region-canvas').boundingBox();await p.mouse.click(bounds.x+world.viewport.x+3.5*world.viewport.z,bounds.y+world.viewport.y+4.5*world.viewport.z);const selected=await p.evaluate(()=>window.editor.assistantVisual());assert.equal(selected.selected,'CITY');assert.notEqual(selected.image,world.image);
 if(out){fs.writeFileSync(out+'/guard-region.png',Buffer.from(picture.image.split(',')[1],'base64'));fs.writeFileSync(out+'/guard-world.png',Buffer.from(selected.image.split(',')[1],'base64'));fs.writeFileSync(out+'/guards.json',JSON.stringify({complete:true,waits_for_thumbnails:true,exact_diagnostic_pixels:magenta,viewport_change_rejected:true,linked_event_change_rejected:true,failed_thumbnail_rejected:true,world_selected_location:true,errors},null,2));}
 assert.deepEqual(errors,[]);
 }finally{await b.close();}})().catch(e=>{console.error(e);process.exitCode=1});
