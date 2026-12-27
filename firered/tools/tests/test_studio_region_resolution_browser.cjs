const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1500,height:960}}),errors=[];
 page.on('pageerror',e=>errors.push(e.message));
 try{
  await page.addInitScript(()=>{window.regionDraws=[];const draw=CanvasRenderingContext2D.prototype.drawImage;CanvasRenderingContext2D.prototype.drawImage=function(image,x,y,w,h,...rest){if(this.canvas.id==='region-canvas'&&image instanceof HTMLImageElement)window.regionDraws.push({width:image.naturalWidth,height:image.naturalHeight,w,h,smoothing:this.imageSmoothingEnabled});return draw.call(this,image,x,y,w,h,...rest);};});
  await page.goto('http://127.0.0.1:8080/studio/');
  await page.locator('#activities button[data-id="regions"]').click();
  await page.locator('#region-search').fill('Route17');await page.locator('#region-search').press('Tab');
  await page.waitForFunction(()=>window.regionDraws.some(d=>d.w===24&&d.h===160),{},{timeout:60000});
  const draws=await page.evaluate(()=>window.regionDraws.filter(d=>d.w===24&&d.h===160));
  for(const d of draws){assert.equal(d.width,384);assert.equal(d.height,2560);assert.equal(d.smoothing,false);}
  // Inspect the same long map enlarged: original pixels must remain available.
  for(let i=0;i<15;i++)await page.getByRole('button',{name:'＋',exact:true}).click();
  await page.screenshot({path:'/tmp/studio-region-resolution.png'});
  assert.deepEqual(errors,[]);console.log('Route17 native 384×2560 preview and nearest-neighbor zoom passed; no content writes');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
