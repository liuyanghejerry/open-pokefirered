// Shop windows use the same origins and visible-row counts as ShopMenu.
export function drawShopEditor({editor,record,schema,art,helpers,submit,view}){
 const {el,input,select,field,btn}=helpers,meta=schema.ui_shop;
 const labels={money:'资金',tabs:'买卖标记',list:'普通商品列表',tm_list:'TM商品列表',quantity:'数量选择',bag_count:'背包数量',message:'消息',description:'道具说明',tm_description:'TM说明',tm_name:'TM名称',icon:'道具图标',confirm:'确认框'};
 editor.replaceChildren();const enabled=input('','checkbox');enabled.checked=record.enabled;enabled.onchange=()=>record.enabled=enabled.checked;editor.append(field('启用自定义商店界面',enabled),el('p','选择窗口后拖动或输入坐标，分别检查普通和 TM 商店。预览展示示例商品与交易状态；商品和价格在商店内容中编辑。'));
 const layout=el('div');layout.className='start-menu-editor';const preview=el('div'),controls=el('div');layout.append(preview,controls);editor.append(layout);
 const canvas=el('canvas');canvas.width=240;canvas.height=160;canvas.style.cssText='width:100%;image-rendering:pixelated;touch-action:none';canvas.setAttribute('aria-label','商店布局画布');preview.append(canvas);
 const kind=select([['normal','普通商店'],['tm','TM商店']],view.kind),phase=select([['browse','浏览'],['quantity','选择数量'],['confirm','确认交易']],view.phase),side=select([['buy','购买'],['sell','出售']],view.side);
 for(const [name,control,key] of [['商店预览类型',kind,'kind'],['商店预览状态',phase,'phase'],['商店预览交易',side,'side']]){control.onchange=()=>{view[key]=control.value;paint();};preview.append(field(name,control));}
 const pick=select(Object.entries(labels),view.part);pick.onchange=()=>{view.part=pick.value;sync();paint();};controls.append(field('商店窗口',pick));const coords={};for(const axis of ['x','y']){const f=input(record.shop_positions[view.part][axis],'number');f.oninput=()=>{record.shop_positions[view.part][axis]=Number(f.value);paint();};coords[axis]=f;controls.append(field('商店窗口 '+axis,f));}
 for(const [key,title] of [['normal','普通商店行数'],['tm','TM商店行数']]){const f=input(record.rows[key],'number');f.min=2;f.max=key==='tm'?5:6;f.oninput=()=>{record.rows[key]=Number(f.value);paint();};controls.append(field(title,f));}
 for(const key of meta.colors){const f=input(record.colors[key],'color');f.oninput=()=>{record.colors[key]=f.value;paint();};controls.append(field('商店颜色 '+key,f));}
 const error=el('p');error.setAttribute('role','alert');const add=btn('加入草稿',submit);editor.append(error,add);
 const shape=k=>{const s=meta.sizes[k];return [s.width,k==='list'?record.rows.normal*16:k==='tm_list'?record.rows.tm*16:s.height];};
 function sync(){for(const axis of ['x','y'])coords[axis].value=record.shop_positions[view.part][axis];}
 function valid(){if(!Number.isInteger(record.rows.normal)||record.rows.normal<2||record.rows.normal>6||!Number.isInteger(record.rows.tm)||record.rows.tm<2||record.rows.tm>5)return false;return Object.entries(record.shop_positions).every(([k,p])=>{const[w,h]=shape(k),margin=k==='quantity'?10:['list','tm_list'].includes(k)?8:0;return Number.isInteger(p.x)&&Number.isInteger(p.y)&&p.x>=0&&p.y>=margin&&p.x+w<=240&&p.y+h+margin<=160;});}
 function text(ctx,s,x,y,color=record.colors.ink){for(const c of s){const g=schema.ui_font[c];if(!g)continue;ctx.fillStyle=color;for(let gy=0;gy<16;gy++)for(let gx=0;gx<16;gx++)if(g.pixels[gy*16+gx]===1)ctx.fillRect(x+gx,y+gy,1,1);x+=g.width;}}
 function paint(){const ok=valid();error.textContent=ok?'':'窗口或箭头越界，请调整位置和行数。';add.disabled=!ok;const ctx=canvas.getContext('2d');ctx.imageSmoothingEnabled=false;ctx.fillStyle='#728878';ctx.fillRect(0,0,240,160);const pos=record.shop_positions,tm=view.kind==='tm',selling=view.side==='sell';
  function panel(k){const p=pos[k],[w,h]=shape(k);ctx.fillStyle=record.colors.border;ctx.fillRect(p.x,p.y,w,h);ctx.fillStyle=record.colors.panel;ctx.fillRect(p.x+1,p.y+1,w-2,h-2);}
  function line(k,s,x=0,y=0,color){const p=pos[k];text(ctx,s,p.x+x,p.y+y,color);}
  panel('money');line('money','3000',5,6);line('tabs',selling?'SELL':'BUY',0,0,record.colors.accent);line('tabs',selling?'BUY':'SELL',0,12);
  const list=tm?'tm_list':'list';panel(list);const rows=record.rows[view.kind];for(let i=0;i<rows;i++){line(list,i===rows-1?'CANCEL':tm?'TM'+String(i+1).padStart(2,'0'):['POTION','ANTIDOTE','POKE BALL','REPEL','AWAKENING'][i],9,2+i*16);if(i<rows-1)line(list,String(selling?150:300),105,2+i*16);}line(list,'>',1,2);
  if(tm){panel('tm_name');line('tm_name','No.1');line('tm_name','FOCUS PUNCH',0,16);}
  if(view.phase==='browse'){const key=tm?'tm_description':'description';panel(key);line(key,tm?'Teaches a move.':'Restores HP.',tm?2:0,3);if(!tm&&art.icon){const a=art.icon,tmp=el('canvas');tmp.width=a.width;tmp.height=a.height;tmp.getContext('2d').putImageData(a,0,0);ctx.drawImage(tmp,pos.icon.x,pos.icon.y);}}
  else {panel('message');line('message',view.phase==='quantity'?'How many?':'That will be 600. Okay?',4,2);if(view.phase==='quantity'){panel('quantity');line('quantity','x02',2,10);line('quantity','600',54,10);if(!selling){panel('bag_count');line('bag_count','IN BAG: 3',0,2);}}else{panel('confirm');line('confirm','YES',8,2);line('confirm','NO',8,16);line('confirm','>',0,2);}}
  const p=pos[view.part],[w,h]=shape(view.part);ctx.strokeStyle=ok?'#ffb858':'#ff4444';ctx.strokeRect(p.x+.5,p.y+.5,w-1,h-1);
 }
 const point=e=>{const b=canvas.getBoundingClientRect();return{x:(e.clientX-b.x)*240/b.width,y:(e.clientY-b.y)*160/b.height};};let drag=null;
 canvas.onpointerdown=e=>{const q=point(e),p=record.shop_positions[view.part],[w,h]=shape(view.part);if(q.x>=p.x&&q.y>=p.y&&q.x<p.x+w&&q.y<p.y+h){drag={x:q.x-p.x,y:q.y-p.y};canvas.setPointerCapture(e.pointerId);}};
 canvas.onpointermove=e=>{if(!drag)return;const q=point(e),p=record.shop_positions[view.part],[w,h]=shape(view.part),m=view.part==='quantity'?10:['list','tm_list'].includes(view.part)?8:0;p.x=Math.max(0,Math.min(240-w,Math.round(q.x-drag.x)));p.y=Math.max(m,Math.min(160-h-m,Math.round(q.y-drag.y)));sync();paint();};canvas.onpointerup=canvas.onpointercancel=()=>drag=null;paint();
}
