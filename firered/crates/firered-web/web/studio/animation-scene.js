import init,{studio_animation_scene_frame} from '../firered_web.js';
const $=s=>document.querySelector(s),canvas=$('#preview'),ctx=canvas.getContext('2d'),size=240*160*4;
let commands=null,assets='{"tilesets":[]}',pending=null,current=0,total=0,playing=false,ready=false,generation=0,last=0;
const render=(commands,frame,assets)=>studio_animation_scene_frame(commands,frame,$('#side').value==='player',assets,$('#scene').value==='double',Number($('#attacker').value),Number($('#target').value));
const stop=()=>{playing=false;$('#play').textContent='播放';};
function paint(){if(!commands)return;const bytes=render(commands,current,assets);ctx.putImageData(new ImageData(new Uint8ClampedArray(bytes.slice(0,size)),240,160),0,0);$('#seek').value=current;$('#frame').value=`${current} / ${total}`;}
async function load(request){
 pending=request;const {steps,assets:sourceAssets}=request;if(!ready)return;const revision=++generation;stop();$('#status').textContent='校验并编译步骤…';
 try{
  const response=await fetch('../api/studio/animation-preview',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({steps,assets:sourceAssets})});const data=await response.json();if(revision!==generation)return;if(!response.ok)throw Error(data.error||'步骤校验失败');
  const next=JSON.stringify(data.commands),nextAssets=JSON.stringify(data.assets),end=render(next,6000,nextAssets);if(!end[size+4])throw Error('动画在预览上限内未结束');
  commands=next;assets=nextAssets;total=new DataView(end.buffer,end.byteOffset+size,4).getUint32(0,true);current=0;$('#seek').max=total;
  for(const id of ['play','step','reset','seek'])$('#'+id).disabled=false;
  paint();$('#status').textContent='实际游戏粒子绘制 · 示例对战场景';
 }catch(error){if(revision!==generation)return;commands=null;ctx.clearRect(0,0,240,160);for(const id of ['play','step','reset','seek'])$('#'+id).disabled=true;$('#status').textContent=String(error.message||error);}
}
window.addEventListener('message',event=>{if(event.origin===location.origin && event.source===parent && event.data?.type==='studio-animation-preview')load(event.data);else if(event.origin===location.origin&&event.source===parent&&event.data?.type==='studio-animation-preview-error'){generation++;stop();commands=null;ctx.clearRect(0,0,240,160);for(const id of ['play','step','reset','seek'])$('#'+id).disabled=true;$('#status').textContent=event.data.message;}});
$('#play').onclick=()=>{if(playing){stop();return;}if(current>=total)current=0;playing=true;last=performance.now();$('#play').textContent='暂停';};
$('#step').onclick=()=>{stop();current=Math.min(total,current+1);paint();};$('#reset').onclick=()=>{stop();current=0;paint();};
$('#seek').oninput=()=>{stop();current=Number($('#seek').value);paint();};$('#side').onchange=()=>{if(pending)load(pending);};
for(const id of ['scene','attacker','target'])$('#'+id).onchange=()=>{$('#double-roles').hidden=$('#scene').value!=='double';$('#side').hidden=$('#scene').value==='double';if(pending)load(pending);};
document.addEventListener('visibilitychange',()=>{if(document.hidden)stop();});
function tick(now){if(playing&&now-last>=1000/60){last=now;current=Math.min(total,current+1);try{paint();}catch(e){stop();$('#status').textContent=String(e);}if(current===total)stop();}requestAnimationFrame(tick);}requestAnimationFrame(tick);
try{await init();ready=true;$('#status').textContent='等待动画步骤';parent.postMessage({type:'studio-animation-ready'},location.origin);if(pending)load(pending);}catch(e){$('#status').textContent='绘制器加载失败：'+String(e);}
