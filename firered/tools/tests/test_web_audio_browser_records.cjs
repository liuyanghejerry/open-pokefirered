// Real WASM + Web Audio output; isolated browser storage, no game saves touched.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch({args:['--mute-audio'],executablePath:process.env.CHROMIUM_EXECUTABLE});
 let page;try{
  page=await browser.newPage();const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(()=>{
   window.__audio={contexts:[],gains:[],analysers:[],blocks:0,peak:0,pair:[0,0]};
   const Native=window.AudioContext;
   window.AudioContext=class extends Native {
    constructor(...args){super(...args);window.__audio.contexts.push(this);}
    createGain(){const g=super.createGain(),connect=g.connect.bind(g),a=this.createAnalyser();a.fftSize=1024;g.connect=target=>{connect(a);a.connect(target);return target;};window.__audio.gains.push(g);window.__audio.analysers.push(a);return g;}
    createBufferSource(){const s=super.createBufferSource(),start=s.start.bind(s);s.start=(...args)=>{window.__audio.blocks++;window.__audio.pair=[s.buffer.getChannelData(0)[0],s.buffer.getChannelData(1)[0]];for(let c=0;c<s.buffer.numberOfChannels;c++)for(const v of s.buffer.getChannelData(c))window.__audio.peak=Math.max(window.__audio.peak,Math.abs(v));return start(...args);};return s;}
   };
  });
  await page.goto(process.env.STUDIO_GAME_URL||'http://127.0.0.1:8081/');
  await page.waitForFunction(()=>document.querySelector('#loading')?.classList.contains('hidden'),{},{timeout:60000});
  assert.equal(await page.evaluate(()=>window.__audio.contexts.length),0,'no device before user gesture');
  await page.keyboard.press('ArrowLeft');
  await page.waitForFunction(()=>window.__audio.contexts[0]?.state==='running'&&window.__audio.peak>0,{},{timeout:30000});
  await page.waitForFunction(()=>{const a=window.__audio.analysers[0],v=new Float32Array(1024);a.getFloatTimeDomainData(v);return v.some(n=>Math.abs(n)>.00001);},{},{timeout:30000});
  if(process.env.STUDIO_EXPECT_IMPORTED)await page.waitForFunction(()=>{const [l,r]=window.__audio.pair;return l>0&&r<0&&Math.abs(l/r+1.5)<.0001;},{},{timeout:30000});
  assert.equal(await page.evaluate(()=>window.__audio.contexts.length),1);
  await page.getByRole('button',{name:'游戏声音',exact:true}).click();
  await page.waitForFunction(()=>window.__audio.gains[0].gain.value===0);
  const blocks=await page.evaluate(()=>window.__audio.blocks);
  await page.waitForFunction(n=>window.__audio.blocks>n+8,blocks);
  assert.equal(await page.evaluate(()=>{const a=window.__audio.analysers[0],v=new Float32Array(1024);a.getFloatTimeDomainData(v);return v.every(n=>n===0);}),true,'muted destination is silent while mixer advances');
  await page.reload();await page.waitForFunction(()=>document.querySelector('#loading')?.classList.contains('hidden'),{},{timeout:60000});
  assert.equal(await page.getByRole('button',{name:'游戏声音',exact:true}).getAttribute('aria-pressed'),'false');
  assert.equal(await page.evaluate(()=>window.__audio.contexts.length),0);
  await page.getByRole('button',{name:'游戏声音',exact:true}).click();await page.waitForFunction(()=>window.__audio.contexts[0]?.state==='running');
  // Deterministically exercise the visibility event, without relying on headless tab policy.
  await page.evaluate(()=>{Object.defineProperty(document,'hidden',{configurable:true,value:true});document.dispatchEvent(new Event('visibilitychange'));});
  await page.waitForFunction(()=>window.__audio.contexts[0].state==='suspended');
  await page.evaluate(()=>{Object.defineProperty(document,'hidden',{configurable:true,value:false});document.dispatchEvent(new Event('visibilitychange'));});
  await page.waitForFunction(()=>window.__audio.contexts[0].state==='running');
  await page.evaluate(()=>window.dispatchEvent(new PageTransitionEvent('pagehide')));await page.waitForFunction(()=>window.__audio.contexts[0].state==='suspended');
  await page.evaluate(()=>window.dispatchEvent(new PageTransitionEvent('pageshow')));await page.waitForFunction(()=>window.__audio.contexts[0].state==='running');
  if(!process.env.STUDIO_EXPECT_IMPORTED){
   await page.goto(new URL('/studio/',page.url()).href);await page.locator('#play').click();
   const frame=page.frameLocator('#game');await frame.locator('#loading.hidden').waitFor({state:'attached',timeout:60000});
   await frame.locator('#game-canvas').click();
   await page.waitForFunction(()=>document.querySelector('#game').contentWindow.__audio.contexts[0]?.state==='running');
   await page.locator('#close-play').click();await page.waitForFunction(()=>document.querySelector('#game').contentWindow.__audio.contexts[0]?.state==='suspended');
   await page.locator('#play').click();await page.waitForFunction(()=>document.querySelector('#game').contentWindow.__audio.contexts[0]?.state==='running');
   assert.equal(await page.evaluate(()=>document.querySelector('#game').contentWindow.__audio.contexts.length),1);
  }
  assert.deepEqual(errors,[]);console.log('Actual WASM music reaches Web Audio analyser; gesture unlock, single device, mute/persistent preference, visibility and page lifecycle passed.');
 }catch(error){if(page)console.error(await page.evaluate(()=>({audio:{blocks:window.__audio?.blocks,peak:window.__audio?.peak,pair:window.__audio?.pair,states:window.__audio?.contexts.map(c=>[c.state,c.currentTime]),gains:window.__audio?.gains.map(g=>g.gain.value)},title:document.title})).catch(()=>null));throw error;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1});
