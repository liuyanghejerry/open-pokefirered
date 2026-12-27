const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
(async()=>{
 const browser=await chromium.launch({args:['--mute-audio'],executablePath:process.env.CHROMIUM_EXECUTABLE});
 const page=await browser.newPage(); const errors=[];
 page.on('pageerror',e=>errors.push(e.message));
 try {
  await page.route('http://audio.test/**',route=>route.fulfill({contentType:route.request().url().endsWith('.js')?'text/javascript':'text/html',body:route.request().url().endsWith('.js')?fs.readFileSync(path.join(require('node:path').dirname(__dirname),'../crates/firered-web/src/web_audio.js'),'utf8'):'<!doctype html><body>Audio backend verification</body>'}));
  await page.goto('http://audio.test/');
  await page.evaluate(async()=>{
   window.audioNodes=[];window.audioContexts=[];window.audioGains=[];window.audioPanners=[];
   const Native=window.AudioContext;
   window.AudioContext=class extends Native {
    constructor(...args){super(...args);audioContexts.push(this);}
    createGain(){const g=super.createGain();audioGains.push(g);return g;}
    createBufferSource(){const s=super.createBufferSource();audioNodes.push(s);return s;}
    createStereoPanner(){const p=super.createStereoPanner();audioPanners.push(p);return p;}
   };
   window.audio=await import('/audio.js'); audio.install();
   const data=Int16Array.from({length:32000},(_,i)=>Math.round(Math.sin(i*.1)*16000));
   audio.register('tone',data,1,32000);data.fill(0);
   audio.request('tone',JSON.stringify({id:1,group:'music',volume:127,loop:true,loopStart:.25}));
   audio.request('tone',JSON.stringify({id:2,group:'se',volume:127}));
  });
  assert.equal(await page.evaluate(()=>audioContexts.length),0,'no context before gesture');
  await page.getByRole('button',{name:'启用声音'}).click();
  await page.waitForFunction(()=>audioContexts[0]?.state==='running'&&audioNodes.length===1);
  const first=await page.evaluate(()=>({rate:audioNodes[0].buffer.sampleRate,loop:audioNodes[0].loop,start:audioNodes[0].loopStart,peak:Math.max(...audioNodes[0].buffer.getChannelData(0))}));
  assert.equal(first.rate,32000);assert.equal(first.loop,true);assert.equal(first.start,.25);assert(first.peak>.4,'wasm source copied before release');
  await page.evaluate(()=>{window.probe=audioContexts[0].createAnalyser();audioGains[0].connect(probe);});
  await page.waitForFunction(()=>{const data=new Float32Array(probe.fftSize);probe.getFloatTimeDomainData(data);return data.some(v=>Math.abs(v)>.01);});
  await page.evaluate(()=>audio.pause(true));
  await page.waitForTimeout(50);
  await page.evaluate(()=>audio.pause(false));
  assert.equal(await page.evaluate(()=>audioNodes.length),2,'music resumes from retained source');
  await page.evaluate(()=>{
   audio.request('tone',JSON.stringify({id:3,group:'cry',volume:120,pan:-64,pitch:.8,reverse:true,chorus:1.02,hold:.02,release:.02}));
  });
  assert.equal(await page.evaluate(()=>audioNodes.length),4,'cry and chorus');
  assert.equal(await page.evaluate(()=>audioNodes[2].playbackRate.value),Math.fround(.8));
  const reverse=await page.evaluate(()=>[audioNodes[2].buffer.getChannelData(0)[0],audioNodes[0].buffer.getChannelData(0)[31999]]);
  assert.equal(reverse[0],reverse[1]);
  const panSweep=await page.evaluate(()=>{
   for(const player of [1,2]){
    audio.request('tone',JSON.stringify({id:10+player,group:'se',player,pan:0,loop:true}));
   }
   const sourceCount=audioNodes.length;
   const before=audioPanners.map(p=>p.pan.value);
   audio.set_se_pan(-64);
   const left=audioPanners.map(p=>p.pan.value);
   audio.set_se_pan(63);
   const right=audioPanners.map(p=>p.pan.value);
   audio.stop(11);audio.stop(12);
   return {before,left,right,started:audioNodes.length-sourceCount};
  });
  assert.deepEqual(panSweep.before,[0,0,-1,-1,0,0]);
  assert.deepEqual(panSweep.left,[0,0,-1,-1,-1,-1]);
  assert.deepEqual(panSweep.right,[0,0,-1,-1,63/64,63/64]);
  assert.equal(panSweep.started,0,'panning should preserve the ongoing sources');
  await page.getByRole('button',{name:'声音：开启',exact:true}).click();
  assert.equal(await page.evaluate(()=>localStorage.getItem('firered.audio.muted')),'true');
  await page.getByRole('button',{name:'声音：关闭',exact:true}).click();
  await page.evaluate(()=>{audio.fade(1,false);audio.stop(1);audio.silence_music();});
  await page.evaluate(()=>{
    const a='preview-cry:scene-a:65534',b='preview-cry:scene-b:65534';
    audio.register(a,Int16Array.from({length:8000},()=>10000),1,8000);
    audio.register(b,Int16Array.from({length:8000},()=>-12000),1,8000);
    audio.retain_buffer(a);audio.retain_buffer(a);audio.retain_buffer(b);
    const before=audioNodes.length;
    audio.request(a,JSON.stringify({id:65534,group:'cry',volume:127,pan:25,pitch:1}));
    audio.request(b,JSON.stringify({id:65534,group:'cry',volume:127,pan:-25,pitch:1}));
    if(audioNodes.length!==before+2)throw Error('both owned cries must start');
    if(audioNodes[before].buffer.getChannelData(0)[0]!==10000/32768||audioNodes[before+1].buffer.getChannelData(0)[0]!==-12000/32768)throw Error('same local id must not reuse another preview buffer');
    audio.release_buffer(a);if(!audio.has_buffer(a))throw Error('second owner still needs buffer');
    audio.release_buffer(a);audio.release_buffer(b);
    if(audio.has_buffer(a)||audio.has_buffer(b)||!audio.has_buffer('tone'))throw Error('release only owned buffers');
    const after=audioNodes.length;audio.request(a,JSON.stringify({id:65534,group:'cry'}));if(audioNodes.length!==after)throw Error('released buffer must not replay');
  });
  assert.deepEqual(errors,[]);
  console.log('Web Audio browser: gesture gate, pending BGM, no stale SE, copied PCM/rate, loop point, pause/resume, cry pitch/reversal/chorus, SE1/SE2 pan, mute preference passed.');
 } finally {await browser.close();}
})().catch(e=>{console.error(e);process.exit(1)});
