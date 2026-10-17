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
 const code=fs.readFileSync(path.join(__dirname,'../crates/firered-app/src/web_audio.js'),'utf8');
 const audio=await import('data:text/javascript;base64,'+Buffer.from(code).toString('base64'));
 const bg='preview-music:duck:1',cry='preview-cry:duck:1',fanfare='song:fanfare';
 for(const key of [bg,cry,fanfare])audio.register(key,new Int16Array(8000),1,8000);
 audio.set_preview_frame(0);audio.set_audible(false);audio.request(bg,JSON.stringify({id:1,group:'music',loop:true,volume:127}));
 audio.unlock();await Promise.resolve();const gain=()=>gains[1].gain.value;
 audio.request(cry,JSON.stringify({id:2,group:'cry',pitch:1}));audio.set_preview_frame(30);audio.set_audible(true);
 assert.equal(nodes.length,1,'only BGM starts, historical cry stays silent');assert.equal(gain(),.25);
 audio.set_preview_frame(60);assert.equal(gain(),1,'cry duck expires on timeline');
 audio.set_audible(false);audio.request(fanfare,JSON.stringify({id:3,group:'fanfare',player:2}));audio.request(cry,JSON.stringify({id:2,group:'cry',pitch:.5}));
 audio.set_preview_frame(90);audio.set_audible(true);assert.equal(nodes.length,2);assert.equal(gain(),0,'fanfare wins over cry');
 audio.set_preview_frame(120);assert.equal(gain(),.25,'long cry survives fanfare');audio.set_preview_frame(180);assert.equal(gain(),1);
 audio.set_audible(false);audio.request(fanfare,JSON.stringify({id:3,group:'fanfare',player:2}));audio.stop(3);audio.set_audible(true);assert.equal(gain(),1);
 audio.set_audible(false);audio.request(cry,JSON.stringify({id:2,group:'cry',pitch:1}));audio.retain_buffer(cry);audio.release_buffer(cry);audio.set_audible(true);assert.equal(gain(),1,'released resource leaves no ghost duck');
 audio.set_audible(false);audio.request(fanfare,JSON.stringify({id:3,group:'fanfare',player:2}));audio.set_preview_frame(0);audio.set_audible(true);assert.equal(gain(),1,'rewind resets old duck state');
 audio.request(fanfare,JSON.stringify({id:3,group:'fanfare',player:2}));assert.equal(gain(),0);nodes.at(-1).onended();assert.equal(gain(),1,'natural live end clears timeline duck too');
 audio.register(cry,new Int16Array(8000),1,8000);audio.set_audible(false);audio.request(cry,JSON.stringify({id:2,group:'cry',pitch:.5,hold:.1,release:.1}));audio.set_preview_frame(13);audio.set_audible(true);assert.equal(gain(),1,'explicit release bounds slow-pitch cry');
 console.log('Silent cry/fanfare duck restoration, expiry, priority, pitch duration, stop, release and rewind passed without sound replay.');
})().catch(e=>{console.error(e);process.exit(1)});
