// Schedule short PCM blocks from the same Rust mixer used by the native game.
export function installGameAudio({samples,button,window=globalThis.window,document=globalThis.document}){
 const RATE=48000,FRAMES=960,KEY='firered.audio.muted.v1';
 let context=null,gain=null,timer=null,next=0,ready=false,disposed=false,busy=false;
 let hostHidden=false;try{hostHidden=window.frameElement?.closest('dialog')?.open===false;}catch{}
 let muted=false;try{muted=window.localStorage.getItem(KEY)==='true';}catch{}
 const sources=new Set();
 const label=()=>{button.textContent=muted?'声音：关':'声音：开';button.setAttribute('aria-pressed',String(!muted));};label();
 function stop(){if(timer!==null)window.clearInterval(timer);timer=null;for(const node of sources){try{node.stop();}catch{}node.disconnect();}sources.clear();next=0;}
 function pump(){
  if(disposed||!context||context.state!=='running'||document.hidden||hostHidden)return;
  const now=context.currentTime;if(next<now)next=now+.01;
  while(next<now+.06){
   const data=samples(FRAMES);if(data.length!==FRAMES*2)throw Error('音频采样长度错误');
   const buffer=context.createBuffer(2,FRAMES,RATE);
   for(let channel=0;channel<2;channel++){const target=buffer.getChannelData(channel);for(let i=0;i<FRAMES;i++)target[i]=data[i*2+channel];}
   const source=context.createBufferSource();source.buffer=buffer;source.connect(gain);source.onended=()=>{sources.delete(source);source.disconnect();};sources.add(source);source.start(next);next+=FRAMES/RATE;
  }
 }
 function failed(error){stop();button.title='声音未启动，点击重试：'+error.message;}
 async function resume(){
  if(disposed||document.hidden||hostHidden||busy)return;busy=true;
  try{
   if(!context){const Audio=window.AudioContext||window.webkitAudioContext;if(!Audio)throw Error('浏览器不支持 Web Audio');context=new Audio({sampleRate:RATE,latencyHint:'interactive'});gain=context.createGain();gain.gain.value=muted?0:1;gain.connect(context.destination);}
   await context.resume();if(disposed||document.hidden||hostHidden){await context.suspend();return;}
   ready=true;button.title='开启或关闭游戏声音';if(timer===null){pump();timer=window.setInterval(()=>{try{pump();}catch(e){failed(e);}},20);}
  }catch(e){failed(e);}finally{busy=false;}
 }
 const gesture=e=>{if(e.isTrusted&&!button.contains(e.target))void resume();};
 const toggle=()=>{muted=!muted;try{window.localStorage.setItem(KEY,String(muted));}catch{}if(gain)gain.gain.value=muted?0:1;label();void resume();};
 const suspend=()=>{stop();if(context)void context.suspend().catch(()=>{});};
 const visibility=()=>{if(document.hidden||hostHidden)suspend();else if(ready)void resume();};
 const hostVisibility=e=>{if(e.source===window.parent&&e.origin===window.location.origin&&e.data?.type==='firered-audio-visibility'&&typeof e.data.hidden==='boolean'){hostHidden=e.data.hidden;visibility();}};
 button.addEventListener('click',toggle);window.addEventListener('pointerdown',gesture,{capture:true});window.addEventListener('keydown',gesture,{capture:true});document.addEventListener('visibilitychange',visibility);window.addEventListener('pagehide',suspend);window.addEventListener('pageshow',visibility);window.addEventListener('message',hostVisibility);
 return {dispose(){disposed=true;stop();if(context)void context.close();button.removeEventListener('click',toggle);window.removeEventListener('pointerdown',gesture,true);window.removeEventListener('keydown',gesture,true);document.removeEventListener('visibilitychange',visibility);window.removeEventListener('pagehide',suspend);window.removeEventListener('pageshow',visibility);window.removeEventListener('message',hostVisibility);},state:()=>({started:ready,muted,context:context?.state||'uninitialized',queued:sources.size})};
}
