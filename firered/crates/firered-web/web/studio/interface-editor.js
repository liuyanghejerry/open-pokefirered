import {imageFrameAt} from './ui-animation.js';

// Same integer center scoring as studio_ui::spatial_focus.
export function interfaceFocus(buttons,current,direction,navigation='list'){
 if(!buttons.length)return current;
 if(navigation==='list'){const delta=['down','right'].includes(direction)?1:buttons.length-1;for(let step=1;step<=buttons.length;step++){const next=(current+step*delta)%buttons.length;if(!buttons[next].disabled)return next;}return current;}
 const horizontal=['left','right'].includes(direction),sign=['down','right'].includes(direction)?1:-1;
 const axes=b=>horizontal?[2*b.x+b.width,2*b.y+b.height,b.y,b.y+b.height]:[2*b.y+b.height,2*b.x+b.width,b.x,b.x+b.width];
 const [along,cross,lo,hi]=axes(buttons[current]);let best=null,result=current;
 buttons.forEach((b,i)=>{if(i===current||b.disabled)return;const [next,other,blo,bhi]=axes(b),forward=(next-along)*sign;if(forward<=0)return;const sideways=Math.abs(other-cross),score=[Number(lo>=bhi||blo>=hi),forward*forward+sideways*sideways,sideways,i];
  if(!best||score.some((v,k)=>v<best[k]&&score.slice(0,k).every((n,j)=>n===best[j]))){best=score;result=i;}
 });return result;
}

// Keep viewport geometry and focus tracking aligned with InterfaceState.
export function interfaceListTop(layout,count,focus,top=0){
 if(!layout)return 0;const rows=Math.max(1,Math.floor(layout.rows)||1);
 if(focus<top)top=focus;if(focus>=top+rows)top=focus+1-rows;
 return Math.max(0,Math.min(top,Math.max(0,count-rows)));
}
export function interfaceButtonRect(button,index,layout,top){
 if(!layout)return button;
 if(index<top||index>=top+layout.rows)return null;
 return {...button,x:layout.x,y:layout.y+(index-top)*layout.row_height,width:layout.width,height:layout.row_height};
}

export function interfaceButtonEnabled(button,flags={},vars={}){
 const c=button.condition;if(!c)return true;
 if(c.kind==='flag')return !!flags[c.id]===c.value;
 const value=vars[c.id]??0;return {eq:value===c.value,ne:value!==c.value,ge:value>=c.value,le:value<=c.value}[c.op]===true;
}

export function interfaceText(layer,vars={}){return layer.binding?layer.text+String(vars[layer.binding.var]??0)+layer.binding.suffix:layer.text;}

export function drawInterfaceEditor({editor,record,schema,helpers,images,getImage,loadImage,submit,message}){
 const {el,input,select,field,btn}=helpers;
 let selection={kind:'buttons',index:0},focus=record.initial,top=0,tick=0;const previewFlags={},previewVars={};
 const previewButtons=()=>record.buttons.map(b=>({...b,disabled:!interfaceButtonEnabled(b,previewFlags,previewVars)}));
 const textWidth=s=>[...s].reduce((n,c)=>n+(schema.ui_font[c]?.width||0),0);
 const size=v=>v.kind==='text'?{width:textWidth(interfaceText(v,previewVars))*v.scale,height:16*v.scale}:v.kind==='image'?{width:(getImage(v)?.width||8)*v.scale,height:(getImage(v)?.height||8)*v.scale}:v;
 function render(){
  const previousScroll=editor.querySelector('.interface-inspector')?.scrollTop||0;editor.replaceChildren();editor.classList.add('interface-editor-host');
  const workspace=el('div'),stage=el('section'),inspector=el('section');workspace.className='interface-workspace';stage.className='interface-stage';inspector.className='interface-inspector';stage.setAttribute('aria-label','界面实时预览');inspector.setAttribute('aria-label','界面对象属性');workspace.append(stage,inspector);editor.append(workspace);
  const bg=input(record.layout.background,'color');bg.oninput=()=>{record.layout.background=bg.value;paint();};stage.append(field('界面背景颜色',bg));
  const canvas=el('canvas');canvas.width=240;canvas.height=160;canvas.tabIndex=0;canvas.setAttribute('aria-label','自定义界面画布');canvas.style.cssText='width:720px;max-width:100%;image-rendering:pixelated;touch-action:none';stage.append(canvas);
  const result=el('p','点击选中并拖动；画布聚焦后方向键切换按钮，A 确认、B 取消，仅预览返回值。');stage.append(result);
  const time=input(tick,'number');time.min=0;time.oninput=()=>{tick=Math.max(0,Math.floor(Number(time.value)||0));paint();};stage.append(field('界面预览帧',time));
  const group=select([['buttons','交互按钮'],['layers','背景图层']],selection.kind);group.onchange=()=>{selection={kind:group.value,index:0};render();};inspector.append(field('编辑对象类型',group));
  const list=selection.kind==='buttons'?record.buttons:record.layout.layers;selection.index=Math.max(0,Math.min(selection.index,list.length-1));
  const picker=select(list.map((v,i)=>[String(i),`${i+1} · ${v.label||v.text||v.sprite||v.kind}`]),String(selection.index));picker.onchange=()=>{selection.index=Number(picker.value);if(selection.kind==='buttons'&&record.list_layout)focus=selection.index;render();};inspector.append(field('选择界面对象',picker));
  const selected=list[selection.index];
  if(selected){
   const fields=el('div');fields.className='fields';
   for(const [key,label]of [['x','对象横坐标'],['y','对象纵坐标'],...(selection.kind==='buttons'||selected.kind==='rect'?[['width','对象宽度'],['height','对象高度']]:[['scale','对象倍率']])]){const v=input(selected[key],'number');v.disabled=selection.kind==='buttons'&&!!record.list_layout;v.oninput=()=>{selected[key]=Number(v.value);paint();};fields.append(field(label,v));}
   const stringField=(key,label)=>{const v=input(selected[key]);v.oninput=()=>{selected[key]=v.value;paint();};fields.append(field(label,v));};
   if(selection.kind==='buttons'){
    const description=el('textarea');description.value=selected.description||'';description.rows=4;description.oninput=()=>{selected.description=description.value;paint();};fields.append(field('按钮说明（每行16像素，手动换行）',description));
    stringField('id','按钮标识');stringField('label','按钮文字');const value=input(selected.result,'number');value.min=0;value.max=65535;value.oninput=()=>selected.result=Number(value.value);fields.append(field('按钮返回值',value));

    const condition=select([['none','始终可用'],['flag','任务标记'],['var','剧情变量']],selected.condition?.kind||'none');condition.onchange=()=>{if(condition.value==='none')delete selected.condition;else selected.condition=condition.value==='flag'?{kind:'flag',id:'FLAG_STUDIO_UNLOCKED',value:true}:{kind:'var',id:'VAR_STUDIO_PROGRESS',op:'ge',value:1};render();};fields.append(field('按钮解锁条件',condition));
    if(selected.condition){const c=selected.condition,id=input(c.id);id.onchange=()=>{c.id=id.value;render();};fields.append(field('条件状态标识',id));
     if(c.kind==='flag'){const expected=input('','checkbox');expected.checked=c.value;expected.onchange=()=>{c.value=expected.checked;paint();};fields.append(field('要求标记已设置',expected));const simulation=input('','checkbox');simulation.checked=!!previewFlags[c.id];simulation.onchange=()=>{previewFlags[c.id]=simulation.checked;paint();};fields.append(field('预览：标记已设置',simulation));}
     else{const compare=select([['eq','等于'],['ne','不等于'],['ge','大于等于'],['le','小于等于']],c.op);compare.onchange=()=>{c.op=compare.value;paint();};fields.append(field('条件比较方式',compare));const expected=input(c.value,'number');expected.min=0;expected.max=65535;expected.oninput=()=>{c.value=Number(expected.value);paint();};fields.append(field('条件目标值',expected));const simulation=input(previewVars[c.id]??0,'number');simulation.min=0;simulation.max=65535;simulation.oninput=()=>{previewVars[c.id]=Number(simulation.value);paint();};fields.append(field('预览：变量当前值',simulation));}
    }
   }else if(selected.kind==='text'){stringField('text','图层文字');const blink=input(selected.blink,'number');blink.oninput=()=>{selected.blink=Number(blink.value);paint();};fields.append(field('文字闪烁间隔',blink));
    const bound=input('','checkbox');bound.checked=!!selected.binding;bound.onchange=()=>{if(bound.checked)selected.binding={var:'VAR_STUDIO_PROGRESS',suffix:''};else delete selected.binding;render();};fields.append(field('显示剧情变量数值',bound));
    if(selected.binding){const b=selected.binding,id=input(b.var),suffix=input(b.suffix),simulation=input(previewVars[b.var]??0,'number');id.onchange=()=>{b.var=id.value;render();};suffix.oninput=()=>{b.suffix=suffix.value;paint();};simulation.min=0;simulation.max=65535;simulation.oninput=()=>{previewVars[b.var]=Number(simulation.value);paint();};fields.append(field('文字绑定变量',id),field('数值后缀',suffix),field('预览：文字变量值',simulation));}
   }
   if(selection.kind==='layers'&&selected.kind!=='image'){const color=input(selected.color,'color');color.oninput=()=>{selected.color=color.value;paint();};fields.append(field('对象颜色',color));}
   if(selected.kind==='image'){
    const choices=images(),pick=select(choices.map(v=>[v.asset+'/'+v.sprite,v.name]),selected.asset+'/'+selected.sprite);
    pick.onchange=async()=>{const row=choices.find(v=>v.asset+'/'+v.sprite===pick.value);if(!row)return;editor.inert=true;try{await loadImage(row.asset);Object.assign(selected,{asset:row.asset,sprite:row.sprite,frame:0,scale:1});delete selected.animation;render();editor.dispatchEvent(new Event('input',{bubbles:true}));}catch(e){message(e.message);}finally{editor.inert=false;}};
    const frame=input(selected.frame,'number');frame.oninput=()=>{selected.frame=Number(frame.value);paint();};fields.append(field('界面图片素材',pick),field('界面图片帧',frame));
    const animated=input('','checkbox');animated.checked=!!selected.animation;animated.onchange=()=>{if(animated.checked)selected.animation={frames:Array.from({length:Math.min(64,getImage(selected)?.frames.length||1)},(_,i)=>i),ticks:10,delay:0,mode:'loop'};else delete selected.animation;render();editor.dispatchEvent(new Event('input',{bubbles:true}));};fields.append(field('启用图片动画',animated));
    if(selected.animation){const a=selected.animation,sequence=input(a.frames.join(','));sequence.oninput=()=>{a.frames=sequence.value.split(',').map(v=>v.trim()===''?NaN:Number(v));paint();};fields.append(field('动画帧序列（从 0 开始，逗号分隔）',sequence));
     for(const [key,label,max]of [['ticks','每帧持续（游戏帧）',600],['delay','动画延迟（游戏帧）',3600]]){const v=input(a[key],'number');v.min=key==='ticks'?1:0;v.max=max;v.step=1;v.oninput=()=>{a[key]=Number(v.value);paint();};fields.append(field(label,v));}
     const repeat=select([['loop','循环'],['once','播放一次并停在末帧'],['ping_pong','往返播放']],a.mode);repeat.onchange=()=>{a.mode=repeat.value;paint();};fields.append(field('动画播放方式',repeat));
    }

   }
   inspector.append(fields,btn('对象前移',()=>{if(selection.index>0){const i=selection.index;[list[i-1],list[i]]=[list[i],list[i-1]];if(selection.kind==='buttons'){if(record.initial===i)record.initial--;else if(record.initial===i-1)record.initial++;}selection.index--;render();}}),btn('对象后移',()=>{if(selection.index<list.length-1){const i=selection.index;[list[i+1],list[i]]=[list[i],list[i+1]];if(selection.kind==='buttons'){if(record.initial===i)record.initial++;else if(record.initial===i+1)record.initial--;}selection.index++;render();}}));
   const remove=btn('删除对象',()=>{const i=selection.index;list.splice(i,1);if(selection.kind==='buttons'){if(record.initial>i)record.initial--;record.initial=Math.min(record.initial,list.length-1);}render();});remove.disabled=selection.kind==='buttons'&&list.length===1;inspector.append(remove);
  }
  const add=(kind,value)=>{const list=kind==='buttons'?record.buttons:record.layout.layers;if(list.length>=(kind==='buttons'?(record.list_layout?64:16):64))throw Error('界面对象已达上限');list.push(value);selection={kind,index:list.length-1};if(kind==='buttons'&&record.list_layout)focus=selection.index;render();};
  inspector.append(btn('＋ 交互按钮',()=>{let i=1;while(record.buttons.some(b=>b.id==='BUTTON_'+i))i++;add('buttons',{id:'BUTTON_'+i,label:'OPTION',x:80,y:80,width:80,height:24,result:i});}),btn('＋ 界面文字',()=>add('layers',{kind:'text',x:20,y:20,text:'NEW TEXT',color:'#FFFFFF',scale:1,blink:0})),btn('＋ 界面色块',()=>add('layers',{kind:'rect',x:20,y:20,width:40,height:20,color:'#386878'})),btn('＋ 界面图片',async()=>{const row=images()[0];if(!row)throw Error('请先创建像素精灵素材');editor.inert=true;try{await loadImage(row.asset);add('layers',{kind:'image',x:0,y:0,asset:row.asset,sprite:row.sprite,frame:0,scale:1});}finally{editor.inert=false;}}));
  const detailToggle=input('','checkbox');detailToggle.checked=!!record.details;detailToggle.onchange=()=>{if(detailToggle.checked)record.details={x:20,y:0,width:200,height:16,color:'#FFFFFF'};else delete record.details;render();};inspector.append(field('显示当前选项说明',detailToggle));
  if(record.details){
   inspector.append(el('p','说明随焦点切换；每行16像素，请用换行安排段落。区域放在按钮后方，避免与按钮重叠。关闭显示会保留各项说明。'));
   for(const [key,label,min,max]of [['x','说明横坐标',0,239],['y','说明纵坐标',0,159],['width','说明区域宽度',1,240],['height','说明区域高度',16,160]]){const v=input(record.details[key],'number');v.min=min;v.max=max;v.oninput=()=>{record.details[key]=Number(v.value);paint();};inspector.append(field(label,v));}
   const color=input(record.details.color,'color');color.oninput=()=>{record.details.color=color.value;paint();};inspector.append(field('说明文字颜色',color));
  }
  const scrolling=input('','checkbox');scrolling.checked=!!record.list_layout;scrolling.onchange=()=>{
   if(!scrolling.checked&&record.buttons.length>16){scrolling.checked=true;message('自由布局最多 16 个按钮，请先减少按钮数量。');return;}
   if(scrolling.checked){record.list_layout={x:20,y:20,width:200,row_height:24,rows:5};record.navigation='list';}else delete record.list_layout;
   top=0;render();
  };inspector.append(field('启用滚动选项列表',scrolling));
  if(record.list_layout){inspector.append(el('p','列表统一排列按钮；原来的按钮坐标和尺寸保留，关闭列表后恢复。方向键自动滚动，最多 64 项。'));
   for(const [key,label,min,max]of [['x','列表横坐标',0,239],['y','列表纵坐标',0,159],['width','列表宽度',20,240],['row_height','列表行高',20,160],['rows','列表可见行数',1,8]]){
    const v=input(record.list_layout[key],'number');v.min=min;v.max=max;v.step=1;v.oninput=()=>{record.list_layout[key]=Math.max(min,Math.min(max,Math.trunc(Number(v.value)||min)));paint();};inspector.append(field(label,v));
   }
  }
  const navigation=select([['spatial','按屏幕位置（边缘停留）'],['list','按对象顺序（循环）']],record.navigation||'list');navigation.disabled=!!record.list_layout;navigation.onchange=()=>{record.navigation=navigation.value;paint();};inspector.append(field('按钮方向导航',navigation));
  const initial=select(record.buttons.map((b,i)=>[String(i),b.label]),String(record.initial));initial.onchange=()=>{record.initial=Number(initial.value);focus=record.initial;paint();};inspector.append(field('初始选中按钮',initial));
  const cancel=input('','checkbox');cancel.checked=record.cancel_result!==null;cancel.onchange=()=>{record.cancel_result=cancel.checked?127:null;render();};inspector.append(field('允许 B 键取消',cancel));if(cancel.checked){const value=input(record.cancel_result,'number');value.oninput=()=>record.cancel_result=Number(value.value);inspector.append(field('取消返回值',value));}
  const colors=el('div');colors.className='fields';for(const [key,label]of Object.entries({button:'按钮底色',selected:'选中按钮底色',text:'按钮文字颜色',border:'按钮边框颜色'})){const v=input(record.colors[key],'color');v.oninput=()=>{record.colors[key]=v.value;paint();};colors.append(field(label,v));}inspector.append(colors);stage.append(btn('加入草稿',submit));inspector.scrollTop=previousScroll;
  function text(ctx,str,x,y,color,scale=1,shadow=false){ctx.fillStyle=color;for(const c of str){const g=schema.ui_font[c];if(!g)continue;for(let py=0;py<16;py++)for(let px=0;px<16;px++){const shade=g.pixels[py*16+px];if(shade===1||shadow&&shade===2){ctx.fillStyle=shade===1?color:'#585858';ctx.fillRect(x+px*scale,y+py*scale,scale,scale);}}x+=g.width*scale;}}
  function paint(){const ctx=canvas.getContext('2d');ctx.fillStyle=record.layout.background;ctx.fillRect(0,0,240,160);
   for(const l of record.layout.layers){if(l.kind==='rect'){ctx.fillStyle=l.color;ctx.fillRect(l.x,l.y,l.width,l.height);}else if(l.kind==='text'){if(!l.blink||Math.floor(tick/l.blink)%2===0)text(ctx,interfaceText(l,previewVars),l.x,l.y,l.color,l.scale);}else{const s=getImage(l);if(s)for(const[i,c]of(s.frames[imageFrameAt(l,tick)]||[]).entries()){if(!c)continue;ctx.fillStyle=s.palette[c];ctx.fillRect(l.x+i%s.width*l.scale,l.y+Math.floor(i/s.width)*l.scale,l.scale,l.scale);}}}
   focus=Math.max(0,Math.min(focus,record.buttons.length-1));const buttons=previewButtons();if(buttons[focus].disabled){const first=buttons.findIndex(b=>!b.disabled);if(first>=0)focus=first;}if(record.details){const d=record.details;for(const [row,line]of (buttons[focus].description||'').split('\n').entries())text(ctx,line,d.x,d.y+row*16,d.color);}top=interfaceListTop(record.list_layout,buttons.length,focus,top);buttons.forEach((source,i)=>{const b=interfaceButtonRect(source,i,record.list_layout,top);if(!b)return;ctx.fillStyle=record.colors.border;ctx.fillRect(b.x,b.y,b.width,b.height);ctx.fillStyle=record.colors[i===focus&&!b.disabled?'selected':'button'];ctx.fillRect(b.x+1,b.y+1,b.width-2,b.height-2);text(ctx,b.label,b.x+4,b.y+Math.trunc((b.height-16)/2),record.colors[b.disabled?'border':'text'],1,true);
    const l=record.list_layout;if(l){ctx.fillStyle=record.colors.text;const x=b.x+b.width-7;
     if(i===top&&top>0)for(let dy=0;dy<3;dy++)ctx.fillRect(x-dy,b.y+3+dy,dy*2+1,1);
     if(i===top+l.rows-1&&top+l.rows<buttons.length)for(let dy=0;dy<3;dy++)ctx.fillRect(x-dy,b.y+b.height-4-dy,dy*2+1,1);
    }
   });
   const v=selection.kind==='buttons'?interfaceButtonRect(record.buttons[selection.index],selection.index,record.list_layout,top):record.layout.layers[selection.index];if(v){const b=size(v);ctx.strokeStyle='#ffbd73';ctx.strokeRect(v.x+.5,v.y+.5,b.width,b.height);}
  }
  canvas.onkeydown=e=>{const k=e.key.toLowerCase();if(['arrowdown','arrowright','arrowup','arrowleft','a','b'].includes(k))e.preventDefault();if(k.startsWith('arrow'))focus=interfaceFocus(previewButtons(),focus,k.slice(5),record.navigation||'list');else if(k==='a')result.textContent=previewButtons()[focus].disabled?'此按钮尚未解锁':'预览返回值：'+record.buttons[focus].result;else if(k==='b')result.textContent=record.cancel_result===null?'此界面禁止取消':'预览返回值：'+record.cancel_result;paint();};
  let drag;const point=e=>{const b=canvas.getBoundingClientRect();return{x:(e.clientX-b.left)*240/b.width,y:(e.clientY-b.top)*160/b.height};};
  canvas.onpointerdown=e=>{canvas.focus();const p=point(e);for(const group of ['buttons','layers']){const items=group==='buttons'?record.buttons:record.layout.layers;for(let i=items.length-1;i>=0;i--){const v=group==='buttons'?interfaceButtonRect(items[i],i,record.list_layout,top):items[i];if(!v)continue;const b=size(v);if(p.x>=v.x&&p.y>=v.y&&p.x<v.x+b.width&&p.y<v.y+b.height){selection={kind:group,index:i};if(group==='buttons'&&record.list_layout){focus=i;render();editor.querySelector('canvas')?.focus();return;}drag={x:p.x-v.x,y:p.y-v.y};canvas.setPointerCapture(e.pointerId);paint();return;}}}};
  canvas.onpointermove=e=>{if(!drag)return;const p=point(e),v=(selection.kind==='buttons'?record.buttons:record.layout.layers)[selection.index],b=size(v);v.x=Math.max(0,Math.min(240-b.width,Math.round(p.x-drag.x)));v.y=Math.max(0,Math.min(160-b.height,Math.round(p.y-drag.y)));paint();};canvas.onpointerup=()=>{if(drag){drag=null;render();}};canvas.onpointercancel=()=>drag=null;paint();
 }
 render();
}
