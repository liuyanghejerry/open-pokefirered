const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
(async()=>{
 assert(process.env.STUDIO_MUSIC_WEB_URL,'Run through check_studio_music_web.py');
 const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1200,height:900}});const errors=[];
 page.on('pageerror',e=>errors.push(e.message));try{
  await page.addInitScript(()=>{window.sources=[];window.gains=[];window.contexts=[];const Native=AudioContext;window.AudioContext=class extends Native{constructor(...args){super(...args);contexts.push(this);}createBufferSource(){const s=super.createBufferSource();sources.push(s);return s;}createGain(){const g=super.createGain();gains.push(g);return g;}};});
  await page.goto(process.env.STUDIO_MUSIC_WEB_URL);await page.getByRole('button',{name:'启用声音'}).click({timeout:60000});
  await page.waitForFunction(()=>sources.some(s=>s.loop&&s.buffer?.sampleRate===8000),null,{timeout:30000});
  const data=await page.evaluate(()=>{const s=sources.find(s=>s.loop&&s.buffer?.sampleRate===8000);window.probe=contexts[0].createAnalyser();const split=contexts[0].createChannelSplitter(2);gains[0].connect(split);split.connect(probe,0);return {channels:s.buffer.numberOfChannels,frames:s.buffer.length,duration:s.buffer.duration,start:s.loopStart,left:s.buffer.getChannelData(0)[1],right:s.buffer.getChannelData(1)[1]};});
  assert.equal(data.channels,2);assert.equal(data.frames,12000);assert.equal(data.duration,1.5);assert.equal(data.start,.5);assert(data.left>0);assert.equal(data.left,-data.right);
  await page.waitForFunction(()=>{const wave=new Float32Array(probe.fftSize);probe.getFloatTimeDomainData(wave);return wave.some(v=>Math.abs(v)>.001);});
  // Remain audible past the entire source duration: the map's BGM loops.
  await page.waitForTimeout(1800);assert.equal(await page.evaluate(()=>sources.filter(s=>s.loop&&s.buffer?.sampleRate===8000).length),1);
  await page.waitForFunction(()=>{const wave=new Float32Array(probe.fftSize);probe.getFloatTimeDomainData(wave);return wave.some(v=>Math.abs(v)>.001);});
  await page.screenshot({path:'/tmp/studio-custom-music-game.png'});assert.deepEqual(errors,[]);console.log(JSON.stringify({passed:true,customMapMusic:data,nonzeroOutput:true}));
 }catch(e){await page.screenshot({path:'/tmp/studio-custom-music-game-failure.png'});throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
