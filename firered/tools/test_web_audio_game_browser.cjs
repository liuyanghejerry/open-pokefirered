const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1200,height:850}});const errors=[];
 page.on('pageerror',e=>errors.push(e.message));
 try {
  await page.addInitScript(()=>{
   window.audioSources=[];window.audioGains=[];window.audioContexts=[];
   const Native=window.AudioContext;
   window.AudioContext=class extends Native{
    constructor(...args){super(...args);audioContexts.push(this);}
    createBufferSource(){const s=super.createBufferSource();audioSources.push(s);return s;}
    createGain(){const g=super.createGain();audioGains.push(g);return g;}
   };
  });
  await page.goto('http://127.0.0.1:8080/');
  await page.getByRole('button',{name:'启用声音'}).waitFor({timeout:60000});
  await page.getByRole('button',{name:'启用声音'}).click();
  await page.locator('canvas').click();
  await page.keyboard.press('Enter');
  await page.waitForTimeout(1000);
  await page.keyboard.press('z');
  await page.waitForFunction(()=>audioSources.some(s=>s.buffer&&s.loop),null,{timeout:30000});
  await page.evaluate(()=>{window.probe=audioContexts[0].createAnalyser();audioGains[0].connect(probe);});
  await page.waitForFunction(()=>{const data=new Float32Array(probe.fftSize);probe.getFloatTimeDomainData(data);return data.some(v=>Math.abs(v)>.0001);},null,{timeout:10000});
  const evidence=await page.evaluate(()=>audioSources.map(s=>({rate:s.buffer?.sampleRate,channels:s.buffer?.numberOfChannels,loop:s.loop,loopStart:s.loopStart,duration:s.buffer?.duration})));
  await page.screenshot({path:'/tmp/studio-web-audio-game.png'});
  await page.getByRole('button',{name:'声音：开启',exact:true}).click();
  assert.equal(await page.evaluate(()=>audioGains[0].gain.value),0);
  await page.reload();await page.getByRole('button',{name:'声音：关闭',exact:true}).waitFor({timeout:60000});
  await page.locator('canvas').focus();
  await page.keyboard.press('ArrowDown');
  await page.waitForFunction(()=>audioContexts[0]?.state==='running');
  assert.equal(await page.evaluate(()=>audioGains[0].gain.value),0,'muted preference survives refresh and keyboard unlock');
  assert.deepEqual(errors,[]);console.log(JSON.stringify({passed:true,evidence}));
 }catch(e){await page.screenshot({path:'/tmp/studio-web-audio-game-failure.png'});console.error(errors);throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
