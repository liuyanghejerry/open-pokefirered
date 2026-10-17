// A source-level control-flow view. No second script format is persisted.
export function targetIndex(command,args){
 if(command==='map_script_2')return 2;
 if(command==='goto'||command==='call'||command.startsWith('goto_if_')||command.startsWith('call_if_'))return args.length-1;
 if(command==='trainerbattle_single'&&args.length>3&&!['','TRUE','FALSE'].includes(args[3]))return 3;
 return -1;
}
export function scriptFlow(record,entry,externals=[]){
 const labels=Object.keys(record.stmts),external=new Set(externals),edges=[],warnings=[];
 for(const label of labels){let stopped=false;record.stmts[label].forEach(([command,args],index)=>{
  if(stopped){warnings.push({label,index,message:'此指令在无条件跳转或结束之后，顺序执行无法到达'});return;}
  const argument=targetIndex(command,args);
  if(argument>=0){const target=args[argument]||'',local=labels.includes(target);edges.push({label,index,argument,target,local,missing:!local&&!external.has(target),kind:command==='trainerbattle_single'?'战后':command.startsWith('call')?'调用':command==='goto'?'跳转':'条件成立',condition:command.includes('_if_')?args.slice(0,-1).join(' / '):'',command});}
  if(['goto','end','return'].includes(command))stopped=true;
 });}
 const depth=new Map(labels.includes(entry)?[[entry,0]]:[]),queue=[...depth.keys()];
 for(let i=0;i<queue.length;i++)for(const edge of edges.filter(e=>e.label===queue[i]&&e.local))if(!depth.has(edge.target)){depth.set(edge.target,depth.get(edge.label)+1);queue.push(edge.target);}
 for(const label of labels)if(!depth.has(label))warnings.push({label,index:0,message:'从当前入口没有静态连线到达此分支'});
 for(const edge of edges)if(edge.missing)warnings.push({label:edge.label,index:edge.index,message:'目标不存在：'+(edge.target||'（空）')});
 return {nodes:labels.map(label=>({label,depth:depth.get(label)??0,reachable:depth.has(label),count:record.stmts[label].length})),edges,warnings};
}
export function flowView({record,entry,externals=[],onSelect,onConnect,readOnly=false}){
 const root=document.createElement('section');root.className='script-flow';root.setAttribute('aria-label','剧情流程图');
 const text=(tag,value)=>{const el=document.createElement(tag);el.textContent=value;return el;};
 root.append(text('h3','剧情流程图'),text('p',readOnly?'当前游戏构建的脚本。点击节点定位指令；高亮标记运行位置。':'点击节点定位指令。条件不成立时继续下一条；调用返回后继续。连线目标修改直接更新脚本，外部目标可在指令参数中填写。'));
 const graph=scriptFlow(record,entry,externals),viewport=document.createElement('div'),board=document.createElement('div');viewport.className='script-flow-viewport';board.className='script-flow-board';viewport.append(board);root.append(viewport);
 const counts=new Map(),positions=new Map();for(const node of graph.nodes){const row=counts.get(node.depth)||0;counts.set(node.depth,row+1);positions.set(node.label,{x:16+node.depth*280,y:16+row*110});}
 const width=Math.max(280,...[...positions.values()].map(p=>p.x+260)),height=Math.max(100,...[...positions.values()].map(p=>p.y+86));board.style.width=width+'px';board.style.height=height+'px';
 const NS='http://www.w3.org/2000/svg',svg=document.createElementNS(NS,'svg');svg.setAttribute('width',width);svg.setAttribute('height',height);svg.setAttribute('aria-hidden','true');board.append(svg);
 for(const edge of graph.edges.filter(e=>e.local)){
  const a=positions.get(edge.label),b=positions.get(edge.target),path=document.createElementNS(NS,'path');
  const x=a.x+240,y=a.y+34,tx=b.x,ty=b.y+34;
  path.setAttribute('d',tx>x?`M ${x} ${y} C ${(x+tx)/2} ${y}, ${(x+tx)/2} ${ty}, ${tx} ${ty}`:`M ${x} ${y} H ${x+12} V ${Math.min(a.y,b.y)-8} H ${tx-12} V ${ty} H ${tx}`);path.setAttribute('class','script-flow-line');svg.append(path);
  const arrow=document.createElementNS(NS,'path');arrow.setAttribute('d',`M ${tx-7} ${ty-4} L ${tx} ${ty} L ${tx-7} ${ty+4}`);arrow.setAttribute('class','script-flow-line');svg.append(arrow);
 }
 for(const node of graph.nodes){const p=positions.get(node.label),button=text('button',`${node.label===entry?'入口 · ':''}${node.label}\n${node.count} 条指令${node.reachable?'':' · 未连接'}`);button.type='button';button.className='script-flow-node';button.style.left=p.x+'px';button.style.top=p.y+'px';button.title=node.label;button.dataset.label=node.label;button.onclick=()=>onSelect(node.label,0);board.append(button);}
 const links=document.createElement('div');links.className='script-flow-links';root.append(links);
 for(const edge of graph.edges){const row=document.createElement('div'),jump=text('button',`${edge.label} · 第 ${edge.index+1} 条 · ${edge.kind}${edge.condition?'（'+edge.condition+'）':''}`);jump.type='button';jump.onclick=()=>onSelect(edge.label,edge.index);row.append(jump);
  const select=document.createElement('select');select.setAttribute('aria-label',`${edge.label} 第 ${edge.index+1} 条连线目标`);
  for(const name of new Set([edge.target,...Object.keys(record.stmts)])){const option=text('option',name||'请选择目标');option.value=name;select.append(option);}select.value=edge.target;select.disabled=readOnly;select.onchange=()=>onConnect(edge.label,edge.index,edge.argument,select.value);row.append(select);if(!edge.local)row.append(text('span',edge.missing?'目标不存在':'外部脚本'));links.append(row);
 }
 if(graph.warnings.length){const issues=document.createElement('details');issues.append(text('summary',`${graph.warnings.length} 项流程提示`));for(const warning of graph.warnings){const button=text('button',`${warning.label} · ${warning.index+1}：${warning.message}`);button.type='button';button.onclick=()=>onSelect(warning.label,warning.index);issues.append(button);}root.append(issues);}
 return root;
}

// Expand a visual parallel movement group into ordinary, editable script code.
export function movementGroup(tracks,{lock=true}={}){
 if(!Array.isArray(tracks)||tracks.length<1||tracks.length>8)throw Error('并行移动组需要 1–8 个对象');
 const seen=new Set();for(const row of tracks){if(!row||typeof row.target!=='string'||!row.target.trim()||typeof row.movement!=='string'||!row.movement.trim())throw Error('每个对象都需要目标标识和移动序列');const target=row.target.trim();if(seen.has(target))throw Error('同一移动组不能重复指定对象');seen.add(target);}
 const camera=seen.has('LOCALID_CAMERA'),out=[];
 if(lock)out.push(['lockall',[]]);
 if(camera)out.push(['special',['SpawnCameraObject']]);
 for(const row of tracks)out.push(['applymovement',[row.target.trim(),row.movement.trim()]]);
 out.push(['waitmovement',['0']]);
 if(camera)out.push(['special',['RemoveCameraObject']]);
 if(lock)out.push(['releaseall',[]]);
 return out;
}

// Sequential beats share camera/lock ownership; each beat has concurrent actors.
export function choreographySequence(stages,{lock=true}={}){
 if(!Array.isArray(stages)||!stages.length||stages.length>32)throw Error('演出需要 1–32 个段落');
 const groups=stages.map(stage=>{
  if(!stage||!Array.isArray(stage.tracks))throw Error('演出段落需要对象列表');
  const delay=stage.delay??0,sound=stage.sound??'',waitSound=stage.waitSound??false;
  if(!Number.isInteger(delay)||delay<0||delay>65535)throw Error('段落停顿需要 0–65535 帧');
  if(typeof sound!=='string'||(sound&&!/^(SE_|AUDIO_)[A-Za-z0-9_]+$/.test(sound)))throw Error('音效需要 SE_ 或 AUDIO_ 标识');
  if(typeof waitSound!=='boolean'||(waitSound&&!sound))throw Error('等待音效需要选择音效');
  if(!stage.tracks.length&&!sound&&!delay)throw Error('段落至少需要移动、音效或停顿');
  // Reuse target uniqueness and movement validation without nested ownership.
  const commands=stage.tracks.length?movementGroup(stage.tracks,{lock:false}).filter(([cmd])=>cmd!=='special'):[];
  return {commands,delay,sound,waitSound};
 });
 const camera=stages.some(s=>s.tracks.some(t=>t.target.trim()==='LOCALID_CAMERA')),out=[];
 if(lock)out.push(['lockall',[]]);
 if(camera)out.push(['special',['SpawnCameraObject']]);
 for(const g of groups){
  if(g.sound)out.push(['playse',[g.sound]]);
  out.push(...g.commands);
  if(g.waitSound)out.push(['waitse',[]]);
  if(g.delay)out.push(['delay',[String(g.delay)]]);
 }
 if(camera)out.push(['special',['RemoveCameraObject']]);
 if(lock)out.push(['releaseall',[]]);
 return out;
}
// Only accept slices that can be reproduced exactly: surrounding script logic stays intact.
export function readChoreography(commands){
 if(!Array.isArray(commands)||!commands.length)throw Error('请选择完整的演出指令范围');
 const same=(a,b)=>JSON.stringify(a)===JSON.stringify(b),is=(i,cmd,args)=>same(commands[i],[cmd,args]);
 let i=0,end=commands.length,lock=false;
 if(is(i,'lockall',[])){lock=true;i++;if(!is(end-1,'releaseall',[]))throw Error('角色锁定缺少对应释放');end--;}
 if(is(i,'special',['SpawnCameraObject'])){i++;if(!is(end-1,'special',['RemoveCameraObject']))throw Error('镜头缺少对应恢复');end--;}
 const stages=[];
 while(i<end){
  const start=i,stage={tracks:[],sound:'',waitSound:false,delay:0};
  if(commands[i]?.[0]==='playse'){stage.sound=commands[i][1]?.[0];i++;}
  while(i<end&&commands[i]?.[0]==='applymovement'){const args=commands[i][1];stage.tracks.push({target:args?.[0],movement:args?.[1]});i++;}
  if(stage.tracks.length){if(!is(i,'waitmovement',['0']))throw Error('并行移动段缺少 waitmovement 0');i++;}
  if(i<end&&is(i,'waitse',[])){stage.waitSound=true;i++;}
  if(i<end&&commands[i]?.[0]==='delay'){stage.delay=Number(commands[i][1]?.[0]);i++;}
  if(i===start)throw Error('范围包含不能还原的指令：'+String(commands[i]?.[0]));
  stages.push(stage);
 }
 const result={stages,lock};
 if(!same(choreographySequence(stages,{lock}),commands))throw Error('此范围无法无损还原；请使用指令编辑器或调整范围');
 return result;
}

// Nominal action time, not a second game executor. Sound waits and engine dispatch
// can extend it; unknown movement actions fail rather than silently becoming zero.
export function choreographyTimeline(stages,movements,options,soundTimings={}){
 choreographySequence(stages,{lock:false});
 const metadata=new Map(options.map(x=>[x.id,x])),targets=new Map(),beats=[],sounds=[];
 let time=0,uncertain=false,unknownSound=false;const players=new Map();
 for(const [index,stage] of stages.entries()){
  let duration=0;
  for(const track of stage.tracks){
   const target=track.target.trim(),name=track.movement.trim(),actions=movements[name];
   if(!Array.isArray(actions))throw Error('无法预览移动序列：'+name);
   if(actions.at(-1)!=='step_end'||actions.slice(0,-1).includes('step_end'))throw Error('移动序列缺少唯一结束动作：'+name);
   const row=targets.get(target)||{target,x:0,y:0,clips:[]};targets.set(target,row);
   const clip={stage:index,start:time,end:time,movement:name,actions:[]};
   for(const action of actions){
    const m=metadata.get(action);if(!m||!Number.isFinite(m.frames)||m.frames<0||!Number.isFinite(m.dx)||!Number.isFinite(m.dy))throw Error('暂不能预览动作：'+action);
    clip.actions.push({action,start:clip.end,end:clip.end+m.frames,x:row.x,y:row.y,dx:m.dx,dy:m.dy});
    clip.end+=m.frames;row.x+=m.dx;row.y+=m.dy;
   }
   row.clips.push(clip);duration=Math.max(duration,clip.end-time);
  }
  if(stage.sound){
   const info=soundTimings[stage.sound],cue={stage:index,start:time,end:null,sound:stage.sound,wait:!!stage.waitSound,started:null};sounds.push(cue);
   if(info){
    if(!Number.isInteger(info.frames)||info.frames<0||!Number.isInteger(info.player)||info.player<0||info.player>3||!Number.isInteger(info.priority)||info.priority<0||typeof info.gate!=='boolean')throw Error('音效时序数据无效：'+stage.sound);
    const previous=players.get(info.player);cue.player=info.player;cue.started=!(info.gate&&previous&&previous.end>time&&previous.priority>info.priority);
    if(cue.started){if(previous&&previous.end>time)previous.cue.end=time;cue.end=time+info.frames;players.set(info.player,{end:cue.end,priority:info.priority,cue});}else cue.end=time;
   }else unknownSound=true;
  }
  const movementEnd=time+duration;
  const waitEnd=stage.waitSound?Math.max(movementEnd,...[...players.values()].map(p=>p.end)):movementEnd;
  if(stage.waitSound&&unknownSound)uncertain=true;
  beats.push({index,start:time,movementEnd,waitEnd,end:waitEnd+(stage.delay||0)});
  time=waitEnd+(stage.delay||0);
 }
 return {duration:time,uncertain,beats,sounds,targets:[...targets.values()]};
}
export function choreographyPose(timeline,frame){
 const time=Math.max(0,Math.min(timeline.duration,Number(frame)||0));
 return timeline.targets.map(row=>{
  let x=0,y=0,action='等待';
  for(const clip of row.clips)for(const a of clip.actions){
   if(time<a.start)continue;
   const t=a.end===a.start?1:Math.min(1,(time-a.start)/(a.end-a.start));
   x=a.x+a.dx*t;y=a.y+a.dy*t;
   if(time>=a.start&&time<a.end)action=a.action;
  }
  return {target:row.target,x,y,action};
 });
}

export function choreographySoundTiming(record){
 if(record?.kind!=='sfx'||!Array.isArray(record.samples)||record.samples.length<1||!Number.isInteger(record.rate)||record.rate<8000||record.rate>48000)throw Error('需要有效的自制音效 PCM');
 return {frames:Math.max(1,Math.ceil(record.samples.length*60/record.rate)),player:1,priority:5,gate:true};
}

// Link a temporary scene only. Persisted scripts retain their original local labels.
export async function linkSceneScripts(record,entry,load,roots=[]){
 const units=new Map([[entry,{record:structuredClone(record),entry}]]),branches=Object.create(null);
 const own=(object,key)=>Object.prototype.hasOwnProperty.call(object,key);
 const label=(unit,name)=>JSON.stringify([unit,name]);
 for(const root of new Set(roots)){if(!units.has(root)){if(units.size>=128)throw Error('预览依赖脚本超过 128');units.set(root,{record:structuredClone(await load(root)),entry:root});}}
 for(const [id,unit] of units){
  const stmts=unit.record?.stmts;
  if(!stmts||!own(stmts,unit.entry))throw Error('预览脚本缺少入口：'+unit.entry);
  for(const [name,rows] of Object.entries(stmts)){
   if(Object.keys(branches).length>=128)throw Error('预览脚本分支超过 128');
   branches[label(id,name)]=rows.map(([command,args])=>[command,[...args]]);
   for(const [command,args] of branches[label(id,name)]){
    const index=targetIndex(command,args);if(index<0)continue;
    const target=args[index];
    if(!target)throw Error('预览脚本缺少调用目标');
    if(own(stmts,target)){args[index]=label(id,target);continue;}
    if(!units.has(target)){
     if(units.size>=128)throw Error('预览依赖脚本超过 128');
     const dependency=await load(target);
     units.set(target,{record:structuredClone(dependency),entry:target});
    }
    args[index]=label(target,target);
   }
  }
 }
 return {entry:label(entry,entry),branches,entries:Object.fromEntries([...units.keys()].map(id=>[id,label(id,id)]))};
}
