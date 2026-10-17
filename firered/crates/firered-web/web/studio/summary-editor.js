// Summary art is decoded from the same indexed tiles/palette as the runtime.
export function drawSummaryEditor({editor,record,schema,art,helpers,submit,view}){
 const {el,input,select,field,btn}=helpers;editor.replaceChildren();
 const enabled=input('','checkbox');enabled.checked=record.enabled;enabled.onchange=()=>record.enabled=enabled.checked;
 editor.append(field('启用自定义摘要页',enabled),el('p','拖动左侧立绘，修改各页标题和背景配色。预览使用原生背景与示例宝可梦；游戏显示实际个体数据。当前编辑背景和立绘，数值区布局保持原版。'));
 const layout=el('div');layout.className='start-menu-editor';const preview=el('div'),controls=el('div');layout.append(preview,controls);editor.append(layout);
 const canvas=el('canvas');canvas.width=240;canvas.height=160;canvas.style.cssText='width:100%;image-rendering:pixelated;touch-action:none';canvas.setAttribute('aria-label','摘要布局画布');preview.append(canvas);
 const page=select([['info','基本信息'],['skills','能力'],['moves','招式'],['moves_info','招式详情']],view.page);page.onchange=()=>{view.page=page.value;paint();};preview.append(field('摘要预览页面',page));
 const coords={};for(const axis of ['x','y']){const f=input(record.portrait[axis],'number');f.min=axis==='x'?0:16;f.max=axis==='x'?56:35;f.oninput=()=>{record.portrait[axis]=Number(f.value);paint();};coords[axis]=f;controls.append(field(axis==='x'?'摘要立绘横坐标':'摘要立绘纵坐标',f));}
 for(const [key,label]of [['info','基本信息标题'],['skills','能力页标题'],['moves','招式页标题']]){const f=input(record.page_titles[key]);f.oninput=()=>{record.page_titles[key]=f.value;paint();};controls.append(field(label,f));}
 const palette=el('details');palette.append(el('summary','背景与框体配色'));const colors=el('div');colors.className='fields';for(const key of schema.ui_summary.colors){const f=input(record.colors[key],'color');f.oninput=()=>{record.colors[key]=f.value;paint();};colors.append(field('摘要原色 '+key,f));}palette.append(colors);controls.append(palette);editor.append(btn('加入草稿',submit));
 function blit(ctx,key,x,y,recolor=false,flip=false){const src=art[key];if(!src)return;const image=new ImageData(new Uint8ClampedArray(src.data),src.width,src.height);if(recolor)for(let i=0;i<image.data.length;i+=4){const key='#'+Array.from(image.data.slice(i,i+3),v=>v.toString(16).padStart(2,'0')).join('').toUpperCase(),target=record.colors[key];if(target)for(let c=0;c<3;c++)image.data[i+c]=parseInt(target.slice(1+c*2,3+c*2),16);}const tmp=document.createElement('canvas');tmp.width=image.width;tmp.height=image.height;tmp.getContext('2d').putImageData(image,0,0);ctx.save();ctx.translate(x+(flip?src.width:0),y);if(flip)ctx.scale(-1,1);ctx.drawImage(tmp,0,0);ctx.restore();}
 function text(ctx,line,x,y,ink='#424242',shadow='#DEDEC6'){for(const char of line){const g=schema.ui_font[char];if(!g)continue;for(let gy=0;gy<16;gy++)for(let gx=0;gx<16;gx++){const v=g.pixels[gy*16+gx];if(v===1||v===2){ctx.fillStyle=v===1?ink:shadow;ctx.fillRect(x+gx,y+gy,1,1);}}x+=g.width;}}
 function paint(){const ctx=canvas.getContext('2d');ctx.imageSmoothingEnabled=false;ctx.clearRect(0,0,240,160);blit(ctx,view.page,0,0,true);const detail=view.page==='moves_info';if(detail)blit(ctx,'icon',8,16,false,true);else blit(ctx,'portrait',record.portrait.x,record.portrait.y,false,true);
  text(ctx,record.page_titles[view.page==='moves_info'?'moves':view.page],4,1,'#FFFFFF','#636363');blit(ctx,'header_'+view.page,104,0);text(ctx,'PAGE',176,0,'#FFFFFF','#636363');
  if(!detail){text(ctx,'Lv 12 CHARMANDER',6,17);ctx.strokeStyle='#f8b858';ctx.strokeRect(record.portrait.x+.5,record.portrait.y+.5,63,63);}
  if(view.page==='info'){text(ctx,'CHARMANDER',165,34);text(ctx,'RED',165,67);text(ctx,'12345',165,83);text(ctx,'Hardy nature.',8,115);}
  else if(view.page==='skills'){['35/35','22','18','24','20','19'].forEach((v,i)=>text(ctx,v,180,20+i*13));text(ctx,'BLAZE',74,129);}
  else {['SCRATCH','GROWL','EMBER','-'].forEach((v,i)=>text(ctx,v,160,21+i*28));if(detail)text(ctx,'A basic physical attack.',7,98);}
 }
 const point=e=>{const r=canvas.getBoundingClientRect();return{x:(e.clientX-r.left)*240/r.width,y:(e.clientY-r.top)*160/r.height};};let drag=null;
 canvas.onpointerdown=e=>{if(view.page==='moves_info')return;const p=point(e),o=record.portrait;if(p.x>=o.x&&p.x<o.x+64&&p.y>=o.y&&p.y<o.y+64){drag={x:p.x-o.x,y:p.y-o.y};canvas.setPointerCapture(e.pointerId);}};
 canvas.onpointermove=e=>{if(!drag)return;const p=point(e);record.portrait.x=Math.max(0,Math.min(56,Math.round(p.x-drag.x)));record.portrait.y=Math.max(16,Math.min(35,Math.round(p.y-drag.y)));coords.x.value=record.portrait.x;coords.y.value=record.portrait.y;paint();};canvas.onpointerup=canvas.onpointercancel=()=>drag=null;paint();
}
