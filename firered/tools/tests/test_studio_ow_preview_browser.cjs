const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict'),path=require('node:path'),fs=require('node:fs');
const asset=JSON.parse(fs.readFileSync(path.resolve(require('node:path').dirname(__dirname),'../examples/spring-garden/art-drafts/gardener-indexed.json')));
(async()=>{
 const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:1100}}),errors=[];let saves=0;
 page.on('pageerror',e=>errors.push(e.message));await page.route('**/api/studio/save-asset',r=>{saves++;return r.abort();});
 const open=async()=>{await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.waitForFunction(()=>!document.querySelector('#pixel-editor').inert);};
 const read=()=>page.evaluate(async()=>{const s=await import('/studio/project-draft.js');return s.readPixelDraft(document.querySelector('#px-bundles').value);});
 const pixels=async(frame,flip)=>assert.equal(await page.evaluate(({asset,frame,flip})=>{
  const v=asset.sprites[0],c=document.querySelector('#px-preview-canvas'),raw=c.getContext('2d').getImageData(0,0,c.width,c.height).data;
  for(let y=0;y<v.height;y++)for(let x=0;x<v.width;x++){
   const ink=v.frames[frame][y*v.width+(flip?v.width-1-x:x)],hex=asset.palette[ink],i=(y*v.width+x)*4;
   const want=ink?[parseInt(hex.slice(1,3),16),parseInt(hex.slice(3,5),16),parseInt(hex.slice(5,7),16),255]:[0,0,0,0];
   for(let j=0;j<4;j++)if(raw[i+j]!==want[j])return false;
  }return true;
 },{asset,frame,flip}),true,`preview pixels frame ${frame}, flip ${flip}`);
 try{
  await page.goto('http://127.0.0.1:8080/studio/');await open();
  await page.locator('#px-json-file').setInputFiles({name:'gardener.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(asset))});
  await page.waitForFunction(()=>document.querySelector('#px-bundle-name').value==='Spring Gardener / nine poses');
  await page.locator('#px-kind').selectOption('sprites');await page.locator('#px-frame').selectOption('8');
  const before=await read();
  for(const [direction,sequence] of [['down',[0,3,0,4]],['up',[1,5,1,6]],['left',[2,7,2,8]],['right',[2,7,2,8]]]){
   await page.getByLabel('播放内容',{exact:true}).selectOption(direction);
   for(const n of sequence){await pixels(n,direction==='right');assert.equal(await page.locator('#px-frame').inputValue(),'8');await page.locator('#px-preview-step').click();}
  }
  await page.getByLabel('OW 预览动作',{exact:true}).selectOption('idle');await pixels(2,true);await page.locator('#px-preview-step').click();await pixels(2,true);
  await page.locator('#px-ow-preview').scrollIntoViewIfNeeded();await page.screenshot({path:'/tmp/studio-ow-preview.png'});
  let after=await read();assert.deepEqual(after.value,before.value);assert.deepEqual(after.history,before.history);
  await page.getByLabel('OW 预览动作',{exact:true}).selectOption('walk');await page.getByLabel('播放内容',{exact:true}).selectOption('up');await page.locator('#px-animate').click();
  await page.waitForFunction(()=>['5','6'].includes(document.querySelector('#px-preview-canvas').dataset.frame));
  await page.locator('#px-name').fill('Gardener edited');await page.locator('#px-name').press('Tab');assert.equal(await page.locator('#px-animate').getAttribute('aria-pressed'),'false');
  await page.locator('#px-undo').click();assert.deepEqual((await read()).value,before.value);
  await page.reload();await open();assert.equal(await page.getByLabel('播放内容',{exact:true}).inputValue(),'up');assert.equal(await page.locator('#px-animate').getAttribute('aria-pressed'),'false');assert.equal(await page.locator('#px-frame').inputValue(),'8');await pixels(1,false);
  // Unsupported sprite dimensions must return to ordinary frame playback.
  await page.locator('#px-width').fill('24');await page.locator('#px-resize').click();assert.equal(await page.getByLabel('播放内容',{exact:true}).inputValue(),'frames');assert.equal(await page.locator('#px-ow-preview').isVisible(),false);
  // Three-pose NPCs have no stepping artwork: every tick must remain idle.
  const idleAsset=structuredClone(asset);idleAsset.id+='-idle';idleAsset.name+=' / idle';idleAsset.sprites[0].frames=idleAsset.sprites[0].frames.slice(0,3);
  await page.locator('#px-json-file').setInputFiles({name:'idle.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(idleAsset))});
  await page.waitForFunction(name=>document.querySelector('#px-bundle-name').value===name,idleAsset.name);
  await page.locator('#px-kind').selectOption('sprites');
  await page.getByLabel('播放内容',{exact:true}).selectOption('down');
  await page.getByLabel('OW 预览动作',{exact:true}).selectOption('walk');
  for(const [direction,n] of [['down',0],['up',1],['left',2],['right',2]]){
   await page.getByLabel('播放内容',{exact:true}).selectOption(direction);
   for(let tick=0;tick<5;tick++){await pixels(n,direction==='right');await page.locator('#px-preview-step').click();}
  }
  assert.equal(saves,0);assert.deepEqual(errors,[]);console.log('OW preview passed: four exact-pixel directions, idle/walk stepping, east mirror, untouched source/history, edit stops playback, refresh, invalid-size fallback.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
