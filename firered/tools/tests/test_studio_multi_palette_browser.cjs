const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict'),{execFileSync}=require('node:child_process');
const fixture=JSON.parse(execFileSync('python3',['-c',`import sys,json
sys.path.insert(0,'firered/tools')
import firered_studio as s,studio_metatile_copy as c
from PIL import Image
m=s.read_map('PalletTown');p=next(p['pattern'] for p in m['prefabs']['items'] if p['name']=='真新镇住宅')
b=c.pattern(s,'house_multi',dict(map='PalletTown',width=p['width'],height=p['height'],blocks=p['cells']))
a,_=s.atlas(s.map_info('PalletTown'));image=Image.new('RGBA',(p['width']*16,p['height']*16))
for i,v in enumerate(p['cells']):
 if v is not None:
  n=v&1023;image.paste(a.crop((n%16*16,n//16*16,n%16*16+16,n//16*16+16)),(i%p['width']*16,i//p['width']*16))
print(json.dumps(dict(bundle=b,expected=s.png(image))))`],{maxBuffer:8*1024*1024}).toString());
(async()=>{const browser=await chromium.launch(),page=await browser.newPage(),errors=[];page.on('pageerror',e=>errors.push(e.message));
try{
 await page.route('**/api/studio/assets',r=>r.fulfill({json:{tilesets:[{id:fixture.bundle.id,name:fixture.bundle.name}]}}));
 await page.route('**/api/studio/asset?*',r=>r.fulfill({json:{value:fixture.bundle,revision:'fixture'}}));
 await page.goto((process.env.STUDIO_URL||'http://127.0.0.1:8081')+'/studio/');await page.getByRole('button',{name:'像素素材',exact:true}).click();await page.waitForFunction(()=>document.querySelector('#px-info')?.textContent.includes('tile_'));
 await page.locator('#px-kind').selectOption('prefabs');
 const equal=await page.evaluate(async expected=>{const im=new Image();im.src=expected;await im.decode();const a=document.querySelector('#px-canvas'),b=document.createElement('canvas');b.width=im.width;b.height=im.height;b.getContext('2d').drawImage(im,0,0);const x=a.getContext('2d').getImageData(0,0,a.width,a.height).data,y=b.getContext('2d').getImageData(0,0,b.width,b.height).data;return a.width===b.width&&a.height===b.height&&x.every((v,i)=>v===y[i]);},fixture.expected);assert(equal,'complete house canvas must match native pixels exactly');await page.locator('#px-zoom').selectOption('4');await page.locator('#px-canvas').screenshot({path:'firered/target/studio-multi-palette-house.png'});
 await page.locator('#px-kind').selectOption('tiles');await page.locator('#px-palette-bank').selectOption('1');await page.locator('#px-palette button').nth(1).click();await page.locator('#px-color').evaluate(e=>{e.value='#123456';e.dispatchEvent(new Event('change',{bubbles:true}));});
 const draft=await page.evaluate(()=>JSON.parse(localStorage['firered.studio.pixel.v1.house_multi']).value);assert.deepEqual(draft.palette,fixture.bundle.palette);assert.equal(draft.extra_palettes[0][1],'#123456');await page.locator('#px-undo').click();const restored=await page.evaluate(()=>JSON.parse(localStorage['firered.studio.pixel.v1.house_multi']).value);assert.deepEqual(restored.extra_palettes,fixture.bundle.extra_palettes);
 assert.deepEqual(errors,[]);console.log('Multi-palette browser: entire native house exact pixels, per-tile palette selection, isolated bank edit and undo; no project writes.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
