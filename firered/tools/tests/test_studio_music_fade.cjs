const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
(async()=>{
 const nodes=[],gains=[];global.document={hidden:false};
 class Node{connect(){}disconnect(){}}
 global.AudioContext=class{
  constructor(){this.state='running';this.currentTime=0;this.destination=new Node();}
  addEventListener(){}resume(){return Promise.resolve();}
  createGain(){const g=new Node();g.gain={value:1,cancelScheduledValues(){},setValueAtTime(v){this.value=v;},linearRampToValueAtTime(v,t){this.ramp={value:v,time:t};}};gains.push(g);return g;}
  createStereoPanner(){const p=new Node();p.pan={value:0};return p;}
  createBuffer(channels,frames,rate){const lanes=Array.from({length:channels},()=>new Float32Array(frames));return{duration:frames/rate,getChannelData:c=>lanes[c]};}
  createBufferSource(){const s=new Node();s.playbackRate={value:1};s.start=(at,offset)=>{s.offset=offset;nodes.push(s);};s.stop=()=>s.stopped=true;return s;}
 };
 const code=fs.readFileSync(path.join(require('node:path').dirname(__dirname),'../crates/firered-web/src/web_audio.js'),'utf8');
 const audio=await import('data:text/javascript;base64,'+Buffer.from(code).toString('base64'));
 const key='preview-music:fade:1';audio.register(key,new Int16Array(16000),2,8000);audio.retain_buffer(key);
 const near=(a,b)=>assert(Math.abs(a-b)<1e-8,`${a} != ${b}`);
 audio.set_preview_frame(0);audio.set_audible(false);audio.request(key,JSON.stringify({id:1,group:'music',loop:true,volume:127}));
 audio.unlock();await Promise.resolve();audio.fade(6,false); // 96-frame fade issued during silent reconstruction
 audio.set_preview_frame(48);audio.set_audible(true);near(gains.at(-1).gain.value,.5);near(gains.at(-1).gain.ramp.time,.8);
 audio.pause(true);audio.set_preview_frame(300);audio.pause(false);near(gains.at(-1).gain.value,.5);near(gains.at(-1).gain.ramp.time,.8);
 audio.set_audible(false);audio.set_preview_frame(348);audio.set_audible(true);near(gains.at(-1).gain.value,0);
 audio.fade(6,true);audio.set_audible(false);audio.set_preview_frame(396);audio.set_audible(true);near(gains.at(-1).gain.value,.5);
 audio.set_audible(false);audio.set_preview_frame(500);audio.set_audible(true);near(gains.at(-1).gain.value,1);
 audio.silence_music();audio.request(key,JSON.stringify({id:1,group:'music',loop:true,volume:63}));near(gains.at(-1).gain.value,63/127);
 console.log('Muted fade reconstruction, pause/resume, fade-in completion and new-song envelope reset passed.');
})().catch(e=>{console.error(e);process.exit(1)});
