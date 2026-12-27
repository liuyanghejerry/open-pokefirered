const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
(async()=>{
 const nodes=[];global.document={hidden:false};
 class Node{connect(){}disconnect(){}}
 global.AudioContext=class{
  constructor(){this.state='running';this.currentTime=0;this.destination=new Node();}
  addEventListener(){}resume(){return Promise.resolve();}
  createGain(){const g=new Node();g.gain={value:1};return g;}
  createStereoPanner(){const p=new Node();p.pan={value:0};return p;}
  createBuffer(channels,frames,rate){const lanes=Array.from({length:channels},()=>new Float32Array(frames));return{duration:frames/rate,getChannelData:c=>lanes[c]};}
  createBufferSource(){const s=new Node();s.playbackRate={value:1};s.start=(at,offset)=>{s.offset=offset;nodes.push(s);};s.stop=()=>s.stopped=true;return s;}
 };
 const code=fs.readFileSync(path.join(require('node:path').dirname(__dirname),'../crates/firered-web/src/web_audio.js'),'utf8');
 const audio=await import('data:text/javascript;base64,'+Buffer.from(code).toString('base64'));
 const key='preview-music:resume:1';audio.register(key,new Int16Array(16000),2,8000);audio.retain_buffer(key);
 audio.set_preview_frame(0);audio.set_audible(false);audio.request(key,JSON.stringify({id:1,group:'music',loop:true,loopStart:.25,volume:63}));
 audio.unlock();await Promise.resolve();assert.equal(nodes.length,0,'unlock while silent must not start queued music');
 audio.set_preview_frame(90);audio.set_audible(true);assert.equal(nodes.length,1);assert.equal(nodes[0].offset,.75,'seek time wraps in loop after intro');
 audio.set_audible(false);assert(nodes[0].stopped);audio.request(key,JSON.stringify({id:2,group:'se',player:1}));assert.equal(nodes.length,1,'silent SE discarded');
 audio.set_preview_frame(105);audio.set_audible(true);assert.equal(nodes.length,2);assert.equal(nodes[1].offset,.25);
 audio.pause(true);audio.set_preview_frame(180);audio.set_audible(false);audio.set_audible(true);assert.equal(nodes.length,2,'script pause survives preview toggles');
 audio.pause(false);assert.equal(nodes.length,3);assert.equal(nodes[2].offset,.25,'paused logical time does not advance music');
 audio.set_audible(false);audio.release_buffer(key);audio.set_audible(true);assert.equal(nodes.length,3,'released pending music cannot restart');
 assert(!audio.has_buffer(key));console.log('Music state resume: muted unlock, loop offsets, paused time, no SE replay and released pending buffer passed.');
})().catch(e=>{console.error(e);process.exit(1)});
