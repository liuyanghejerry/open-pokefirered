const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
(async()=>{
 const url=process.env.FIRERED_WEB_URL||'http://127.0.0.1:8080/';
 const tmpDir=path.resolve(require('node:path').dirname(__dirname),'../../tmp');
 fs.mkdirSync(tmpDir,{recursive:true});
 const failShot=path.join(tmpDir,'studio-web-audio-game-failure.png');
 const browser=await chromium.launch({args:['--mute-audio'],executablePath:process.env.CHROMIUM_EXECUTABLE});
 const page=await browser.newPage({viewport:{width:1200,height:850}});
 const errors=[];
 page.on('pageerror',e=>errors.push(e.message));
 try {
  await page.addInitScript(()=>{
   window.audioSources=[];window.audioGains=[];window.audioContexts=[];window.audioProcessors=[];
   const Native=window.AudioContext;
   window.AudioContext=class extends Native{
    constructor(...args){super(...args);audioContexts.push(this);}
    createBufferSource(){const s=super.createBufferSource();audioSources.push(s);return s;}
    createGain(){const g=super.createGain();audioGains.push(g);return g;}
    createScriptProcessor(...args){
     const node=super.createScriptProcessor(...args);
     const stats={callbacks:0,peak:0,lastPeak:0,lastSilent:true,sampleRate:this.sampleRate,channels:args[2]||2};
     let userHandler=null;
     Object.defineProperty(node,'onaudioprocess',{
      configurable:true,
      get(){return userHandler;},
      set(fn){
       userHandler=fn;
       if(!fn){node.removeEventListener('audioprocess',node.__wrapped);return;}
       node.__wrapped=event=>{
        fn(event);
        const out=event.outputBuffer;
        let peak=0;
        for(let ch=0;ch<out.numberOfChannels;ch++){
         const data=out.getChannelData(ch);
         for(let i=0;i<data.length;i++){
          const a=Math.abs(data[i]);
          if(a>peak)peak=a;
         }
        }
        stats.callbacks+=1;
        stats.lastPeak=peak;
        stats.lastSilent=peak===0;
        if(peak>stats.peak)stats.peak=peak;
       };
       node.addEventListener('audioprocess',node.__wrapped);
      }
     });
     audioProcessors.push({ctx:this,node,stats});
     return node;
    }
   };
  });
  await page.goto(url);
  await page.getByRole('button',{name:'启用声音'}).waitFor({timeout:60000});
  await page.getByRole('button',{name:'启用声音'}).click();
  await page.locator('canvas').click();
  await page.keyboard.press('Enter');
  await page.waitForTimeout(1000);
  await page.keyboard.press('z');
  await page.waitForFunction(()=>audioProcessors.some(p=>p.ctx.state==='running'&&p.stats.callbacks>4&&p.stats.peak>0.0005),null,{timeout:30000});
  const evidence=await page.evaluate(()=>audioProcessors.map(p=>({state:p.ctx.state,rate:p.stats.sampleRate,channels:p.stats.channels,callbacks:p.stats.callbacks,peak:p.stats.peak})));
  await page.getByRole('button',{name:'声音：开启',exact:true}).click();
  await page.waitForFunction(()=>{
   const p=audioProcessors[0];
   return p&&p.stats.callbacks>0&&p.stats.lastSilent;
  },null,{timeout:10000});
  assert.equal(await page.evaluate(()=>audioGains[0]?.gain.value??0),0);
  assert.equal(await page.evaluate(()=>audioProcessors[0].stats.lastPeak),0);
  await page.reload();
  await page.getByRole('button',{name:'声音：关闭',exact:true}).waitFor({timeout:60000});
  await page.locator('canvas').focus();
  await page.keyboard.press('ArrowDown');
  await page.waitForFunction(()=>audioProcessors[0]?.ctx.state==='running'&&audioProcessors[0].stats.callbacks>2,null,{timeout:15000});
  assert.equal(await page.evaluate(()=>audioGains[0]?.gain.value??0),0,'muted preference survives refresh and keyboard unlock');
  assert.equal(await page.evaluate(()=>audioProcessors[0].stats.peak),0,'live Mixer ScriptProcessorNode stays silent while muted');
  assert.deepEqual(errors,[]);
  if(fs.existsSync(failShot))fs.unlinkSync(failShot);
  console.log(JSON.stringify({passed:true,evidence}));
 }catch(e){
  await page.screenshot({path:failShot});
  console.error(errors);
  throw e;
 }finally{
  await browser.close();
 }
})().catch(e=>{console.error(e);process.exit(1)});
