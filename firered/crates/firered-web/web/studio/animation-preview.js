function node(tag,text){const el=document.createElement(tag);if(text!==undefined)el.textContent=text;return el;}
export function animationPreview({id,program,api,context,kind='battle',speciesOptions=[]}){
 const field=kind==='field';
 const preferenceKey='firered.studio.animation-scene.v1.'+kind+'.'+id;let preferred={},sceneReady=false;
 try{const v=JSON.parse(sessionStorage.getItem(preferenceKey)),name=n=>typeof n==='string'&&/^[A-Z][A-Z0-9_]{0,63}$/.test(n)&&n!=='NONE';if(v&&(field?typeof v.indoor==='boolean'&&name(v.species):typeof v.doubles==='boolean'&&['attacker','target'].every(k=>Number.isInteger(v[k])&&v[k]>=0&&v[k]<(v.doubles?4:2))&&[0,1].includes(v.turn)&&Array.isArray(v.species)&&v.species.length===4&&v.species.every(name)&&Array.isArray(v.levels)&&v.levels.length===4&&v.levels.every(n=>Number.isInteger(n)&&n>=1&&n<=100)))preferred=v;}catch{}

 const root=node('aside');root.className='animation-preview';root.setAttribute('aria-label','动画画面预览');root.append(node('h3','动画预览'));
 const config=node('div');config.className='fields';const select=(name,options)=>{const wrap=node('label',name),el=node('select');el.setAttribute('aria-label',name);for(const[v,text]of options)el.add(new Option(text,v));wrap.append(el);config.append(wrap);return el;};
 const mode=select('预览场景',field?[[0,'室外'],[1,'室内']]:[[0,'单打'],[1,'双打']]);mode.value=String(Number(field?preferred.indoor||false:preferred.doubles||false));
 const defaults=['CHARMANDER','RATTATA','PIDGEY','MEOWTH'],savedSpecies=[...new Set([...defaults,...speciesOptions])];
 const attacker=field?null:select('预览攻击者',[]),target=field?null:select('预览目标',[]),turn=field?null:select('招式回合',[[0,'第一回合'],[1,'第二回合']]),species=field?select('预览宝可梦',savedSpecies.map(n=>[n,n])):null;
 const party=field?[]:defaults.map((name,i)=>{const role=(i%2===0?'我方':'对方')+' '+(Math.floor(i/2)+1),pick=select(role+' 宝可梦',savedSpecies.map(n=>[n,n]));pick.value=name;const label=node('label',role+' 等级'),level=node('input');level.type='number';level.min=1;level.max=100;level.step=1;level.value=preferred.levels?.[i]||25;level.setAttribute('aria-label',role+' 等级');label.append(level);config.append(label);return {pick,level,labels:[pick.parentElement,label]};});
 const selections=field?[species]:party.map(row=>row.pick);
 selections.forEach(el=>el.disabled=true);
 Promise.resolve(context()).then(current=>{
  if(!root.isConnected)return;const available=new Set(savedSpecies);
  for(const draft of current.drafts||[])if(draft.table==='species'&&draft.value){const value=draft.value;if(value._studio_delete||value.studio_retired)available.delete(value.name||draft.id);else if(value.name&&value.name!=='NONE')available.add(value.name);}
  selections.forEach((el,i)=>{const chosen=(field?preferred.species:preferred.species?.[i])||el.value;el.replaceChildren(...[...available].sort().map(n=>new Option(n,n)));el.value=available.has(chosen)?chosen:available.has(defaults[i])?defaults[i]:el.options[0]?.value||'';});
 }).catch(error=>{if(root.isConnected)status.textContent=error.message;}).finally(()=>{if(root.isConnected){selections.forEach(el=>el.disabled=false);sceneReady=true;}});
 const actorOptions=()=>{if(field)return;const rows=mode.value==='1'?[[0,'我方 1'],[1,'对方 1'],[2,'我方 2'],[3,'对方 2']]:[[0,'我方'],[1,'对方']];for(const el of[attacker,target])el.replaceChildren(...rows.map(([v,t])=>new Option(t,v)));attacker.value='0';target.value='1';party.forEach((row,i)=>row.labels.forEach(label=>label.hidden=i>=2&&mode.value!=='1'));};actorOptions();if(!field){attacker.value=String(preferred.attacker??0);target.value=String(preferred.target??1);turn.value=String(preferred.turn??0);}root.append(config);
 const scene=()=>field?{indoor:mode.value==='1',species:species.value}:{doubles:mode.value==='1',attacker:Number(attacker.value),target:Number(target.value),turn:Number(turn.value),species:party.map(row=>row.pick.value),levels:party.map(row=>Number(row.level.value))};
 const canvas=node('canvas');canvas.width=240;canvas.height=160;canvas.setAttribute('aria-label','实际引擎动画画面');root.append(canvas);const ctx=canvas.getContext('2d');ctx.imageSmoothingEnabled=false;
 const status=node('p','生成预览以查看当前草稿。');status.setAttribute('role','status');status.className='animation-preview-status';root.append(status);
 const actions=node('div');actions.className='assistant-actions';const button=(text,fn)=>{const b=node('button',text);b.type='button';b.onclick=fn;actions.append(b);return b;};
 let generation=0,result=null,resourceContext=null,images=[],frame=0,playing=false,tick=0,clock=0,request=0,sounds=[];
 const stopSounds=()=>{for(const a of sounds)a.pause();sounds=[];};
 const pause=()=>{playing=false;cancelAnimationFrame(request);play.textContent='播放预览';stopSounds();};
 const invalidate=()=>{if(sceneReady)try{sessionStorage.setItem(preferenceKey,JSON.stringify(scene()));}catch{}generation++;pause();result=null;images=[];cues.replaceChildren();ctx.clearRect(0,0,240,160);for(const el of[play,previous,next,slider,review])el.disabled=true;refresh.disabled=false;status.textContent='草稿或场景已变更，请重新生成预览。';};
 const show=(n,emit=false)=>{if(!result)return;const prior=frame;frame=Math.min(result.frames.length-1,Math.max(0,n));ctx.clearRect(0,0,240,160);ctx.drawImage(images[result.frames[frame]],0,0);slider.value=frame;previous.disabled=frame===0;next.disabled=frame===result.total_frames;status.textContent=`第 ${frame} / ${result.total_frames} 帧`+(result.terminated?'':' · 已截取，动画尚未结束');if(emit&&audio.checked)for(const e of result.sfx)if(e.audio&&e.frame>prior&&e.frame<=frame){const a=new Audio(e.audio);a.volume=.5;a.playbackRate=Number(speed.value);sounds.push(a);a.play().catch(()=>{});}};
 const animate=now=>{if(!playing||!root.isConnected){pause();return;}const n=Math.floor((now-clock)*60*Number(speed.value)/1000);if(n){clock+=n*1000/(60*Number(speed.value));show(frame+n,true);}if(frame>=result.total_frames){pause();return;}request=requestAnimationFrame(animate);};
 const refresh=button('生成动画预览',async()=>{
  pause();result=null;images=[];cues.replaceChildren();ctx.clearRect(0,0,240,160);const token=++generation,body={id,value:structuredClone(program()),...(field?{kind:'field'}:{}),...scene()};refresh.disabled=true;for(const el of[play,previous,next,slider,review])el.disabled=true;status.textContent='准备实际引擎预览…';
  try{
   resourceContext=await context();const job=await api('animation-preview',{...body,context:resourceContext});let state=job;
   while(state.running){if(token!==generation||!root.isConnected)return;status.textContent=state.phase;await new Promise(r=>setTimeout(r,300));state=await api('animation-preview-job?id='+encodeURIComponent(job.id));}
   if(token!==generation||!root.isConnected)return;if(state.error)throw Error(state.error);const ready=state.result;status.textContent='载入预览画面…';const loaded=new Array(ready.images.length);let cursor=0;
   await Promise.all(Array.from({length:Math.min(6,ready.images.length)},async()=>{for(;;){const i=cursor++;if(i>=ready.images.length)return;const img=new Image();img.src=ready.images[i];await img.decode();loaded[i]=img;}}));
   if(token!==generation||!root.isConnected)return;result=ready;images=loaded;slider.max=ready.total_frames;frame=0;review.disabled=play.disabled=slider.disabled=false;show(0);cues.replaceChildren(...ready.sfx.map(e=>{const b=node('button',`${e.frame} 帧 · ${e.name}`);b.type='button';b.onclick=()=>{pause();show(e.frame);};return b;}));
  }catch(e){if(token===generation&&root.isConnected)status.textContent=e.message;}finally{if(token===generation)refresh.disabled=false;}
 });
 const previous=button('上一帧',()=>{pause();show(frame-1);}),play=button('播放预览',()=>{if(!result)return;if(playing){pause();return;}if(frame>=result.total_frames)show(0);playing=true;clock=performance.now();play.textContent='暂停预览';request=requestAnimationFrame(animate);}),next=button('下一帧',()=>{pause();show(frame+1);});
 const review=button('交给 Codex 看图调整',()=>{pause();window.dispatchEvent(new CustomEvent('studio-assistant-animation'));});
 root.assistantVisual=async()=>{
  if(!result)throw Error('请先重新生成当前动画预览，或取消附图。');
  if(JSON.stringify(await context())!==JSON.stringify(resourceContext))throw Error('素材草稿已变更，请重新生成动画预览。');
  const frames=[...new Set([0,frame,result.sfx[0]?.frame||0,Math.floor(result.total_frames/3),Math.floor(result.total_frames*2/3),result.total_frames])].sort((a,b)=>a-b),sheet=node('canvas');sheet.width=720;sheet.height=Math.ceil(frames.length/3)*180;const c=sheet.getContext('2d');c.imageSmoothingEnabled=false;c.fillStyle='#182229';c.fillRect(0,0,sheet.width,sheet.height);c.font='12px monospace';
  frames.forEach((n,i)=>{const x=i%3*240,y=Math.floor(i/3)*180;c.drawImage(images[result.frames[n]],x,y+20);c.fillStyle=n===frame?'#ffe08a':'#ffffff';c.fillText(`Frame ${n}${n===frame?' (selected)':''}`,x+4,y+14);});
  return {kind:field?'field-animation':'animation',id,value:structuredClone(program()),frames,selected:frame,total_frames:result.total_frames,terminated:result.terminated,scene:scene(),image:sheet.toDataURL('image/png')};
 };
 root.append(actions);const slider=node('input');slider.type='range';slider.min=0;slider.max=0;slider.value=0;slider.setAttribute('aria-label','动画预览帧');slider.oninput=()=>{pause();show(Number(slider.value));};root.append(slider);
 const controls=node('div');controls.className='assistant-actions';const speed=node('select');speed.setAttribute('aria-label','预览速度');for(const v of[.25,.5,1,2])speed.add(new Option(v+'×',v));speed.value='1';speed.onchange=()=>{clock=performance.now();for(const a of sounds)a.playbackRate=Number(speed.value);};const audio=node('input');audio.type='checkbox';audio.setAttribute('aria-label','预览音效');audio.onchange=()=>{if(!audio.checked)stopSounds();};const audioLabel=node('label','预览音效');audioLabel.append(audio);controls.append(speed);if(!field)controls.append(audioLabel);root.append(controls);
 const cues=node('div');cues.className='animation-preview-cues';cues.setAttribute('aria-label','动画音效时间线');root.append(cues,node('p',field?'当前秘传技草稿由实际游戏引擎渲染，读取当前素材草稿。场景使用固定的真新镇或洞穴，不推进剧情，不播放叫声。生成预览不保存内容。':'当前动画草稿由实际游戏引擎渲染；图片同步读取当前素材与绑定草稿。生成预览不保存内容。'));
 for(const el of[attacker,target,turn,...selections].filter(Boolean))el.onchange=invalidate;for(const row of party){let valid=Number(row.level.value);row.level.onchange=()=>{const n=Number(row.level.value);if(!Number.isInteger(n)||n<1||n>100){row.level.value=valid;return;}valid=n;invalidate();};}mode.onchange=()=>{actorOptions();invalidate();};for(const el of[play,previous,next,slider,review])el.disabled=true;
 const observer=new MutationObserver(()=>{if(!root.isConnected){pause();observer.disconnect();}});observer.observe(document.body,{childList:true,subtree:true});root.invalidate=invalidate;root.dispose=()=>{pause();observer.disconnect();};return root;
}
