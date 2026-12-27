// Trigger the actual title-screen Charizard cry in an isolated authored WASM build.
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
(async()=>{
 const browser=await chromium.launch();let page;
 try{
  page=await browser.newPage();const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.addInitScript(()=>{
   window.__cry={pcm:[],peak:0,destinationPeak:0,contexts:[],analysers:[]};const Native=window.AudioContext;
   window.AudioContext=class extends Native{
    constructor(...args){super(...args);window.__cry.contexts.push(this);}
    createGain(){const g=super.createGain(),connect=g.connect.bind(g),a=this.createAnalyser();a.fftSize=1024;g.connect=t=>{connect(t);const split=this.createChannelSplitter(2);connect(split);split.connect(a,0);return t;};window.__cry.analysers.push(a);setInterval(()=>{const v=new Float32Array(1024);a.getFloatTimeDomainData(v);for(const n of v)window.__cry.destinationPeak=Math.max(window.__cry.destinationPeak,Math.abs(n));},10);return g;}
    createBufferSource(){const s=super.createBufferSource(),start=s.start.bind(s);s.start=(...args)=>{const l=s.buffer.getChannelData(0),r=s.buffer.getChannelData(1);for(let i=0;i<l.length;i++){window.__cry.pcm.push(l[i]-r[i]);window.__cry.peak=Math.max(window.__cry.peak,Math.abs(l[i]),Math.abs(r[i]));}return start(...args);};return s;}
   };
  });
  await page.goto(process.env.STUDIO_GAME_URL);
  await page.locator('#loading.hidden').waitFor({state:'attached',timeout:60000});
  await page.locator('#game-canvas').click();
  await page.keyboard.press('ArrowLeft');
  await page.waitForFunction(()=>window.__cry.contexts[0]?.state==='running');
  // The title startup must reach the PRESS START scene; repeated genuine key
  // presses advance its own state machine without injecting game functions.
  let evidence;
  for(let attempt=0;attempt<16;attempt++){
   await page.keyboard.press('Enter',{delay:100});
   await page.waitForFunction(n=>window.__cry.pcm.length>n+24000,await page.evaluate(()=>window.__cry.pcm.length),{timeout:10000});
   evidence=await page.evaluate(()=>{
    let seed=123456789;const signs=[];for(let i=0;i<128;i++){seed=(Math.imul(1664525,seed)+1013904223)>>>0;signs.push(seed&0x80000000?1:-1);}
    const pcm=window.__cry.pcm;let best=0,position=-1;
    for(let start=0;start+1024<pcm.length;start++){
     if(Math.abs(pcm[start])<.05)continue;
     let score=0;for(let j=0;j<128;j++){if(pcm[start+j*8]*signs[j]>.05)score++;else if(score+128-j<126)break;}
     if(score>best){best=score;position=start;}if(best>=126)break;
    }
    const a=window.__cry.analysers[0],v=new Float32Array(1024);a.getFloatTimeDomainData(v);
    return {matched:best>=126,score:best,position,frames:pcm.length,peak:window.__cry.peak,destinationPeak:window.__cry.destinationPeak};
   });
   if(evidence.matched)break;
  }
  if(process.env.STUDIO_CRY_OUTPUT)await page.screenshot({path:path.join(process.env.STUDIO_CRY_OUTPUT,'game.png')});
  assert(evidence.matched,JSON.stringify(evidence));assert(evidence.peak>0);assert(evidence.destinationPeak>0);assert.deepEqual(errors,[]);
  const out=process.env.STUDIO_CRY_OUTPUT;if(out){await page.screenshot({path:path.join(out,'game.png')});fs.writeFileSync(path.join(out,'pcm-evidence.json'),JSON.stringify(evidence,null,2)+'\n');}
  console.log('Real title input played imported Charizard cry through WASM and Web Audio:',JSON.stringify(evidence));
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
