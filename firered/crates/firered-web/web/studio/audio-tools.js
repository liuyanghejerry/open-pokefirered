// Audio starts only after an explicit user gesture; changing views stops playback.
export function stopAudio(container){for(const audio of container.querySelectorAll('audio'))audio.pause();}
export function audioPlayer(sound){
 const box=document.createElement('div'),label=document.createElement('p'),audio=document.createElement('audio'),status=document.createElement('p');
 box.className='audio-preview';label.textContent=sound.label;audio.controls=true;audio.preload='none';audio.src=sound.audio;audio.title=sound.source||sound.label;audio.setAttribute('aria-label','试听 '+sound.label);status.setAttribute('role','status');
 audio.onplay=()=>{for(const other of document.querySelectorAll('audio'))if(other!==audio)other.pause();status.textContent='';};
 audio.onerror=()=>{status.textContent='音频加载失败，请重新选择曲目后重试。';};
 box.append(label,audio,status);return box;
}
export function audioWaveform(data,{label='音频波形',loop=0}={}){
 const box=document.createElement('figure');box.className='audio-waveform';
 const caption=document.createElement('figcaption');caption.textContent=`${label} · ${data.channels} 声道 · 峰值 ${data.peak_percent}%`;
 const canvas=document.createElement('canvas');canvas.width=768;canvas.height=data.channels*72;canvas.setAttribute('role','img');canvas.setAttribute('aria-label',caption.textContent);
 const g=canvas.getContext('2d');g.fillStyle='#101b23';g.fillRect(0,0,canvas.width,canvas.height);
 for(let channel=0;channel<data.channels;channel++){
  const mid=channel*72+36;g.strokeStyle='#3c505a';g.beginPath();g.moveTo(0,mid);g.lineTo(canvas.width,mid);g.stroke();
  g.fillStyle=channel?'#87b8dd':'#78c2a3';
  data.bins.forEach((bin,i)=>{const x=Math.floor(i*canvas.width/data.bins.length),right=Math.ceil((i+1)*canvas.width/data.bins.length),top=Math.floor(mid-bin[channel][1]*32/32768),bottom=Math.ceil(mid-bin[channel][0]*32/32768);g.fillRect(x,top,right-x,Math.max(1,bottom-top));});
 }
 const x=loop*canvas.width/data.frames;g.strokeStyle='#efc477';g.beginPath();g.moveTo(x,0);g.lineTo(x,canvas.height);g.stroke();
 box.append(caption,canvas);return box;
}

export function musicPreview(name){
 if(name==='MUS_NONE'){const note=document.createElement('p');note.textContent='此配置未指定背景音乐。';return note;}
 return audioPlayer({label:name,audio:'/api/studio/audio?kind=bgm&id='+encodeURIComponent(name)});
}

// Browse metadata first; only the selected preview can fetch audio bytes.
export function chooseAudio(kind,current,onSelect,{importedOnly=false,editSource=null}={}){
 const dialog=document.createElement('dialog');dialog.className='audio-picker';dialog.setAttribute('aria-label','选择音频资源');
 const title=document.createElement('h2');title.textContent=editSource?'编辑自制音频':importedOnly?'选择或导入自定义叫声':kind==='sfx'?'选择音效':'选择音乐';
 const search=document.createElement('input');search.type='search';search.placeholder='搜索资源标识';search.setAttribute('aria-label','搜索音频');
 const list=document.createElement('select');list.size=10;list.setAttribute('aria-label','音频资源');
 const preview=document.createElement('div'),status=document.createElement('p');status.setAttribute('role','status');status.textContent='正在载入音频目录…';
 const use=document.createElement('button');use.textContent='使用所选音频';use.disabled=true;
 const cancel=document.createElement('button');cancel.textContent='取消';cancel.onclick=()=>dialog.close();
 let rows=[];const abort=new AbortController();
 function show(){
  stopAudio(preview);preview.replaceChildren();const sound=rows.find(r=>r.id===list.value);use.disabled=!sound;
  if(sound){const info=document.createElement('p');info.textContent=`${sound.source}${sound.replacement?' → '+sound.replacement:''} · ${Number(sound.seconds).toFixed(2)} 秒`;preview.append(audioPlayer(sound),info);if(sound.source.startsWith('assets/editor/audio/'))preview.append(audioEditForm(sound,name=>{current=name;search.value='';load();},editSource===sound.id));else preview.append(audioBindingForm(sound,rows,()=>load()));}
 }
 function filter(){
  const selected=list.value||current,q=search.value.trim().toLowerCase(),matches=rows.filter(r=>(r.id+' '+r.source).toLowerCase().includes(q));
  list.replaceChildren(...matches.map(r=>new Option(r.label,r.id)));list.value=matches.some(r=>r.id===selected)?selected:matches[0]?.id||'';
  status.textContent=`${matches.length} / ${rows.length} 项`;show();
 }
 search.oninput=filter;list.onchange=show;
 use.onclick=()=>{const sound=rows.find(r=>r.id===list.value);if(sound){dialog.close();onSelect(sound.id);}};
 dialog.onclose=()=>{abort.abort();stopAudio(dialog);dialog.remove();};
 dialog.append(title,search,list,status,preview,use,cancel,audioImportForm(kind,name=>{current=name;search.value='';load();}));document.body.append(dialog);dialog.showModal();search.focus();
 function load(){return fetch('/api/studio/audio-catalog?kind='+encodeURIComponent(kind),{signal:abort.signal}).then(async response=>{
  const data=await response.json();if(!response.ok)throw Error(data.error||response.statusText);return data;
 }).then(data=>{if(!dialog.open)return;rows=importedOnly?data.filter(r=>r.source.startsWith('assets/editor/audio/')):data;list.replaceChildren();filter();}).catch(error=>{if(dialog.open)status.textContent='目录加载失败：'+error.message;});}
 load();return dialog;
}

function audioImportForm(kind,imported){
 const section=document.createElement('details'),summary=document.createElement('summary');summary.textContent='导入新的 WAV 音频';section.append(summary);
 const field=(label,type,value)=>{const wrap=document.createElement('label'),input=document.createElement('input');wrap.textContent=label;input.type=type;if(value!==undefined)input.value=value;input.setAttribute('aria-label',label);wrap.append(input);section.append(wrap);return input;};
 const id=field('新音频标识','text',kind==='bgm'?'MUS_STUDIO_':'SE_STUDIO_');
 const file=field('PCM WAV 文件','file');file.accept='.wav,audio/wav';
 const start=field('循环起点（采样帧）','number','0');start.min=0;start.step=1;start.disabled=kind==='sfx';
 const note=document.createElement('p');note.textContent='支持 4–48 kHz、8/16 位单声道或立体声 PCM WAV，每个文件最多 2 MiB。音乐先从开头播放，之后从循环起点重复到末尾；音效播放一次。';
 const status=document.createElement('p');status.setAttribute('role','status');const button=document.createElement('button');button.textContent='保存新音频到项目';
 button.onclick=async()=>{
  const f=file.files[0];if(!f){status.textContent='请选择 WAV 文件';return;}if(f.size>2*1024*1024){status.textContent='WAV 文件最大 2 MiB';return;}
  button.disabled=true;
  try{
   const encoded=await new Promise((resolve,reject)=>{const r=new FileReader();r.onload=()=>resolve(r.result.split(',')[1]);r.onerror=()=>reject(Error('读取文件失败'));r.readAsDataURL(f);});
   const args={kind,wav_base64:encoded,loop_start_frame:Number(start.value)},name=id.value.trim();
   const post=async(path,body)=>{const r=await fetch('/api/studio/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)}),data=await r.json();if(!r.ok)throw Error(data.error||r.statusText);return data;};
   const plan=await post('content-preview',{plan:{summary:'导入音频 '+name,operations:[{tool:'audio.import',target:name,args_json:JSON.stringify(args)}],notes:[]}});
   await post('content-save',{drafts:plan.drafts});status.textContent='音频已保存，可试听并选用；构建后进入游戏。';file.value='';imported(name);
  }catch(e){status.textContent=e.message;}finally{button.disabled=false;}
 };
 section.append(note,button,status);return section;
}


function audioEditForm(sound,saved,opened=false){
 const box=document.createElement('details'),summary=document.createElement('summary');box.className='audio-edit';summary.textContent='编辑这段自制音频';box.append(summary);
 const info=document.createElement('p'),status=document.createElement('p'),result=document.createElement('div'),wave=document.createElement('div');status.setAttribute('role','status');box.append(info,wave);
 const field=(text,type,value)=>{const label=document.createElement('label'),input=document.createElement('input');label.textContent=text;input.type=type;input.setAttribute('aria-label',text);if(value!==undefined)input.value=value;label.append(input);box.append(label);return input;};
 const file=field('替换 PCM WAV（可选）','file');file.accept='.wav,audio/wav';const start=field('裁切起点（采样帧）','number',0),end=field('裁切终点（不含）','number',0),loop=field('裁切后的循环起点','number',0);loop.disabled=sound.kind==='sfx';
 const gain=field('增益（百分比）','number',100),fadeIn=field('淡入（采样帧）','number',0),fadeOut=field('淡出（采样帧）','number',0);gain.min=0;gain.max=400;for(const input of [start,end,loop,gain,fadeIn,fadeOut]){input.min=0;input.step=1;}
 const note=document.createElement('p');note.textContent='不选文件时编辑当前采样；选文件时替换整段 WAV，裁切范围不参与替换。循环点相对于修改后的音频。保留资源标识、编号和所有引用。先裁切再调整增益与线性淡入淡出；淡入淡出帧数相对于最终音频，可重叠。增益超出 PCM 范围会削波，建议对照波形与试听。预览不写文件，保存后构建试玩。';box.append(note);
 const preview=document.createElement('button'),save=document.createElement('button'),reset=document.createElement('button'),remove=document.createElement('button');preview.textContent='预览音频修改';save.textContent='保存音频修改';reset.textContent='恢复打开时设置';preview.disabled=reset.disabled=true;save.disabled=true;remove.textContent='预览删除音频';remove.disabled=true;box.append(preview,save,reset,remove,status,result);
 let source=null,snapshot=null,pending=null,loading=false,loopEdited=false;const key='firered.studio.draft.v1.audio.'+sound.id;
 const post=async(path,body)=>{const response=await fetch('/api/studio/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)}),data=await response.json();if(!response.ok)throw Error(data.error||response.statusText);return data;};
 const invalidate=()=>{pending=null;save.textContent='保存音频修改';save.disabled=true;stopAudio(result);result.replaceChildren();};for(const input of [file,start,end,loop,gain,fadeIn,fadeOut])input.oninput=()=>{invalidate();start.disabled=end.disabled=!!file.files[0];};
 const context=()=>({drafts:[{table:'audio',id:sound.id,value:source.value,revision:source.revision}]});
 start.addEventListener('input',()=>{if(source&&!loopEdited)loop.value=sound.kind==='bgm'?source.metadata.loop_start_frame-Number(start.value):0;});loop.addEventListener('input',()=>loopEdited=true);
 const defaults=()=>{loopEdited=false;file.value='';start.value=0;gain.value=100;fadeIn.value=fadeOut.value=0;end.value=source.metadata.frames;loop.value=source.value.loop_start_frame||0;start.disabled=end.disabled=false;invalidate();status.textContent='';};
 async function load(){if(source||loading||!box.open)return;loading=true;try{
  const response=await fetch('/api/studio/content?table=audio&id='+encodeURIComponent(sound.id)),data=await response.json();if(!response.ok)throw Error(data.error||response.statusText);
  snapshot=localStorage.getItem(key);const local=snapshot?JSON.parse(snapshot):null;if(local&&local.revision!==data.revision)throw Error('音频源已变化；请先处理本机音频草稿冲突');source={...data,value:local?.value||data.value};
  const p=await post('content-preview',{plan:{operations:[{tool:'audio.edit',target:sound.id,args_json:JSON.stringify({start_frame:0,revision:data.revision})}]},context:context()});source.metadata=p.drafts[0].audio_metadata;wave.replaceChildren(audioWaveform(p.drafts[0].audio_waveform,{label:'源音频波形',loop:source.metadata.loop_start_frame}));
  if(!box.isConnected)return;info.textContent=`${source.metadata.rate} Hz · ${source.metadata.channels} 声道 · ${source.metadata.bits} 位 · ${source.metadata.frames} 采样帧（${source.metadata.seconds.toFixed(3)} 秒）`;defaults();preview.disabled=reset.disabled=remove.disabled=false;
 }catch(e){source=null;status.textContent=e.message;}finally{loading=false;}}
 box.ontoggle=load;reset.onclick=defaults;
 preview.onclick=async()=>{preview.disabled=true;invalidate();try{
  if(localStorage.getItem(key)!==snapshot)throw Error('本机音频草稿已变化，请重新打开编辑器');const f=file.files[0];let tool='audio.edit',args={start_frame:Number(start.value),end_frame:Number(end.value),loop_start_frame:Number(loop.value),revision:source.revision};
  if(f){if(f.size>2*1024*1024)throw Error('WAV 文件最大2 MiB');const encoded=await new Promise((resolve,reject)=>{const r=new FileReader();r.onload=()=>resolve(r.result.split(',')[1]);r.onerror=()=>reject(Error('读取 WAV 失败'));r.readAsDataURL(f);});tool='audio.replace';args={wav_base64:encoded,loop_start_frame:Number(loop.value),revision:source.revision};}
  const processing={gain_percent:Number(gain.value),fade_in_frames:Number(fadeIn.value),fade_out_frames:Number(fadeOut.value)},operations=[{tool,target:sound.id,args_json:JSON.stringify(tool==='audio.edit'?{...args,...processing}:args)}];if(tool==='audio.replace')operations.push({tool:'audio.edit',target:sound.id,args_json:JSON.stringify(processing)});const p=await post('content-preview',{plan:{summary:'编辑音频 '+sound.id,operations},context:context()});pending=p;const d=p.drafts[0],m=d.audio_metadata;result.append(audioWaveform(d.audio_waveform,{label:'处理后音频波形',loop:m.loop_start_frame}),audioPlayer({label:'待保存音频 · '+sound.id,audio:'data:audio/wav;base64,'+d.value.wav_base64}),Object.assign(document.createElement('p'),{textContent:`${m.frames} 采样帧 · 循环起点 ${m.loop_start_frame} · ${m.seconds.toFixed(3)} 秒`}));save.disabled=false;status.textContent='预览已就绪，尚未保存';
 }catch(e){status.textContent=e.message;}finally{preview.disabled=false;}};
 remove.onclick=async()=>{remove.disabled=true;invalidate();try{
  if(localStorage.getItem(key)!==snapshot)throw Error('本机音频草稿已变化，请重新打开编辑器');pending=await post('content-preview',{plan:{summary:'删除音频 '+sound.id,operations:[{tool:'record.remove',target:'audio:'+sound.id,args_json:'{}'}]},context:context()});result.textContent='将删除 WAV 文件并从资源列表移除。标识与编号保留，不能复用；保存时再次检查引用。';save.textContent='保存音频删除';save.disabled=false;status.textContent='删除预览已就绪，尚未保存';result.scrollIntoView({block:'nearest'});
 }catch(e){status.textContent=e.message;}finally{remove.disabled=false;}};
 save.onclick=async()=>{if(!pending)return;save.disabled=true;try{if(localStorage.getItem(key)!==snapshot)throw Error('本机音频草稿已变化，请重新打开编辑器');await post('content-save',{drafts:pending.drafts});if(localStorage.getItem(key)===snapshot)localStorage.removeItem(key);status.textContent='音频修改已保存，构建后进入游戏';saved(sound.id);}catch(e){status.textContent=e.message;save.disabled=false;}};
 if(opened)queueMicrotask(()=>{box.open=true;});return box;
}


function audioBindingForm(sound,rows,saved){
 const box=document.createElement('details'),title=document.createElement('summary');box.className='audio-edit';title.textContent='替换这段原作音频';box.append(title);
 const note=document.createElement('p');note.textContent='全局替换所有使用这段音频的场景，保留原编号、通道、优先级和音量。选择自制音频作为来源；留空可恢复原作。保存后构建试玩。';
 const label=document.createElement('label'),select=document.createElement('select');label.textContent='替换来源';select.setAttribute('aria-label','原作音频替换来源');label.append(select);
 const preview=document.createElement('button'),save=document.createElement('button'),status=document.createElement('p'),result=document.createElement('div');preview.textContent='预览原作音频替换';save.textContent='保存原作音频替换';preview.disabled=save.disabled=true;status.setAttribute('role','status');box.append(note,label,preview,save,status,result);
 let source=null,pending=null,snapshot=null,dependencies=[];const key='firered.studio.draft.v1.audio-bindings.overview';
 const post=async(path,body)=>{const r=await fetch('/api/studio/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)}),d=await r.json();if(!r.ok)throw Error(d.error||r.statusText);return d;};
 const localAudio=()=>Object.keys(localStorage).filter(k=>k.startsWith('firered.studio.draft.v1.audio.')).map(k=>({table:'audio',id:k.slice('firered.studio.draft.v1.audio.'.length),...JSON.parse(localStorage.getItem(k))}));
 box.ontoggle=async()=>{if(!box.open||source)return;try{const r=await fetch('/api/studio/content?table=audio-bindings&id=overview'),d=await r.json();if(!r.ok)throw Error(d.error);snapshot=localStorage.getItem(key);const local=snapshot?JSON.parse(snapshot):null;if(local&&local.revision!==d.revision)throw Error('原生音频绑定已变化，请先处理草稿冲突');source={...d,value:local?.value||d.value};select.replaceChildren(new Option('使用原作音频',''));
  const available=new Set(rows.filter(r=>r.source.startsWith('assets/editor/audio/')).map(r=>r.id));for(const d of localAudio())if(d.value?.kind===sound.kind&&!d.value?._studio_delete)available.add(d.id);for(const id of available)select.append(new Option(id,id));select.value=source.value.bindings[sound.id]||'';preview.disabled=false;
 }catch(e){source=null;status.textContent=e.message;}};
 select.onchange=()=>{pending=null;save.disabled=true;stopAudio(result);result.replaceChildren();};
 preview.onclick=async()=>{preview.disabled=true;save.disabled=true;stopAudio(result);result.replaceChildren();try{if(localStorage.getItem(key)!==snapshot)throw Error('本机绑定草稿已变化，请重新打开选择器');pending=await post('content-preview',{plan:{summary:'替换原作音频 '+sound.id,operations:[{tool:'audio.bind',target:sound.id,args_json:JSON.stringify({source:select.value||null})}]},context:{drafts:[{table:'audio-bindings',id:'overview',value:source.value,revision:source.revision},...localAudio()]}});
  dependencies=localAudio().filter(d=>Object.values(pending.drafts[0].value.bindings).includes(d.id)).map(d=>({...d,snapshot:localStorage.getItem('firered.studio.draft.v1.audio.'+d.id)}));
  result.append(audioPlayer({label:'原作 · '+sound.id,audio:sound.original_audio||sound.audio}));if(select.value){const local=localAudio().find(d=>d.id===select.value);result.append(audioPlayer({label:'替换为 · '+select.value,audio:local?.value?.wav_base64?'data:audio/wav;base64,'+local.value.wav_base64:rows.find(r=>r.id===select.value).audio}));}status.textContent='替换预览已就绪，尚未保存';save.disabled=false;
 }catch(e){status.textContent=e.message;}finally{preview.disabled=false;}};
 save.onclick=async()=>{if(!pending)return;save.disabled=true;try{if(localStorage.getItem(key)!==snapshot)throw Error('本机绑定草稿已变化，请重新打开选择器');for(const d of dependencies)if(localStorage.getItem('firered.studio.draft.v1.audio.'+d.id)!==d.snapshot)throw Error('来源音频草稿已变化，请重新预览');await post('content-save',{drafts:[...dependencies.map(({snapshot,...d})=>d),...pending.drafts]});for(const d of dependencies){const k='firered.studio.draft.v1.audio.'+d.id;if(localStorage.getItem(k)===d.snapshot)localStorage.removeItem(k);}if(localStorage.getItem(key)===snapshot)localStorage.removeItem(key);saved();}catch(e){status.textContent=e.message;save.disabled=false;}};
 return box;
}
