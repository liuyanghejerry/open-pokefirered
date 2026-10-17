/* Indexed pixel editing and tile/metatile/prefab composition. */
(function(root){
 const clone=v=>structuredClone(v),palette=['#000000','#253342','#526372','#91a5ad','#e1ebdd','#31583d','#50865c','#8ebc72','#493829','#825c3e','#b78b55','#dec394','#314777','#4d78bf','#85bdd9','#f4e0a5'];
 const uid=p=>p+'-'+Date.now().toString(36)+'-'+Math.random().toString(36).slice(2,6);
 // One shared palette for the entire imported animation; index zero stays transparent.
 function paletteFromRgba(frames){
  const counts=new Map();for(const raw of frames)for(let i=0;i<raw.length;i+=4){if(raw[i+3]<128)continue;const key=(raw[i]<<16)|(raw[i+1]<<8)|raw[i+2];counts.set(key,(counts.get(key)||0)+1);}
  const colors=[...counts].sort((a,b)=>a[0]-b[0]).map(([key,count])=>({rgb:[key>>16,(key>>8)&255,key&255],count}));
  const range=box=>[0,1,2].map(c=>{let low=255,high=0;for(const v of box){low=Math.min(low,v.rgb[c]);high=Math.max(high,v.rgb[c]);}return high-low;});
  const boxes=colors.length?[colors]:[];
  while(boxes.length<15){
   let chosen=-1,score=-1;for(let i=0;i<boxes.length;i++){if(boxes[i].length<2)continue;const r=Math.max(...range(boxes[i]));if(r>score){score=r;chosen=i;}}
   if(chosen<0)break;const box=boxes[chosen],spans=range(box),channel=spans.indexOf(Math.max(...spans));box.sort((a,b)=>a.rgb[channel]-b.rgb[channel]);
   const total=box.reduce((n,c)=>n+c.count,0);let sum=0,split=1;for(let i=0;i<box.length-1;i++){sum+=box[i].count;split=i+1;if(sum>=total/2)break;}
   boxes.splice(chosen,1,box.slice(0,split),box.slice(split));
  }
  const result=['#000000',...boxes.map(box=>{const total=box.reduce((n,c)=>n+c.count,0);return '#'+[0,1,2].map(channel=>Math.round(box.reduce((n,c)=>n+c.rgb[channel]*c.count,0)/total).toString(16).padStart(2,'0')).join('');})];
  while(result.length<16)result.push('#000000');return result;
 }
 function blank(name='新素材集'){return {version:1,id:uid('tileset'),name,palette:[...palette],tiles:[],metatiles:[],prefabs:[],sprites:[]};}
 function raster(bundle,kind,item,frame=0){
  if(kind==='tiles'){const opaqueZero=['party','learn_move','hatch_trade','ferry_water','battle_healthbox_colors','battle_message_colors'].includes(bundle.source_resource?.ui_tiles)||['party','learn_move','hatch_trade','ferry_water','battle_healthbox_colors','battle_message_colors'].some(slot=>bundle.ui_tile_banks?.[slot]);return {width:8,height:8,opaqueZero,pixels:(item.frames?.[frame]||item.pixels).map(i=>(i||opaqueZero)?i+(item.palette_index||0)*16:0)};}
  if(kind==='sprites')return {width:item.width,height:item.height,pixels:[...(item.frames[frame]||item.frames[0])]};
  if(kind==='metatiles'){
   const pixels=Array(256).fill(0);for(let q=0;q<8;q++){const part=item.tiles[q];if(!part)continue;const tile=bundle.tiles.find(t=>t.id===part.tile);if(!tile)continue;for(let y=0;y<8;y++)for(let x=0;x<8;x++){const ink=(tile.frames?.[0]||tile.pixels)[(part.flip_y?7-y:y)*8+(part.flip_x?7-x:x)];if(ink)pixels[(Math.floor(q%4/2)*8+y)*16+q%2*8+x]=ink+(tile.palette_index||0)*16;}}
   return {width:16,height:16,pixels};
  }
  const width=item.width*16,height=item.height*16,pixels=Array(width*height).fill(0);
  item.cells.forEach((id,i)=>{const mt=bundle.metatiles.find(m=>m.id===id);if(!mt)return;const r=raster(bundle,'metatiles',mt);for(let y=0;y<16;y++)for(let x=0;x<16;x++)pixels[(Math.floor(i/item.width)*16+y)*width+i%item.width*16+x]=r.pixels[y*16+x];});return {width,height,pixels};
 }
 // Match the runtime's tile placement, including the signpost's earlier taper.
 function windowRaster(sprite,slot){
  const width=240,height=48,pixels=Array(width*height).fill(0),source=sprite.frames[0],columns=sprite.width/8;
  const tile=(id,col,row,flip=false)=>{for(let y=0;y<8;y++)for(let x=0;x<8;x++){const ink=source[(Math.floor(id/columns)*8+(flip?7-y:y))*sprite.width+(id%columns)*8+x];if(ink)pixels[(row*8+y)*width+col*8+x]=ink;}};
  const field=slot==='dialogue'||slot==='signpost';
  if(field){
   for(let col=2;col<28;col++){tile(2,col,0);tile(2,col,5,true);}
   for(const [id,col]of [[0,0],[1,1],[3,28],[4,29]]){tile(id,col,0);tile(id,col,5,true);}
   for(let row=1;row<5;row++){const ids=row===1||row===(slot==='signpost'?3:4)?[5,6,8,9]:[10,11,12,13];[0,1,28,29].forEach((col,i)=>tile(ids[i],col,row,row>=3));}
  }else{
   for(let col=1;col<29;col++){tile(1,col,0);tile(7,col,5);}
   for(let row=1;row<5;row++){tile(3,0,row);tile(5,29,row);}
   for(const [id,col,row]of [[0,0,0],[2,29,0],[6,0,5],[8,29,5]])tile(id,col,row);
  }
  return {width,height,pixels,inset:field?16:8};
 }
 function canvasImage(bundle,r){const c=document.createElement('canvas');c.width=r.width;c.height=r.height;const ctx=c.getContext('2d');r.pixels.forEach((ink,i)=>{if(ink||r.opaqueZero){ctx.fillStyle=[bundle.palette,...(bundle.extra_palettes||[])][Math.floor(ink/16)][ink%16];ctx.fillRect(i%r.width,Math.floor(i/r.width),1,1);}});return c;}
 function fill(pixels,w,h,x,y,ink,selection=null){
  const inside=(x,y)=>x>=0&&y>=0&&x<w&&y<h&&(!selection||x>=selection.x&&y>=selection.y&&x<selection.x+selection.w&&y<selection.y+selection.h);
  if(!inside(x,y))return;const old=pixels[y*w+x];if(old===undefined||old===ink)return;
  const queue=[[x,y]];for(let n=0;n<queue.length;n++){const [a,b]=queue[n];if(!inside(a,b)||pixels[b*w+a]!==old)continue;pixels[b*w+a]=ink;queue.push([a-1,b],[a+1,b],[a,b-1],[a,b+1]);}
 }

 function npcSize(s){return s&&s.width>=8&&s.width<=128&&s.height>=8&&s.height<=128;}
 function owPose(sprite,direction,tick=0,walking=true){
  const poses={down:[0,3,4],up:[1,5,6],left:[2,7,8],right:[2,7,8]};
  if(!npcSize(sprite)||![3,9].includes(sprite.frames?.length)||!poses[direction])return null;
  const [idle,a,b]=poses[direction],sequence=walking&&sprite.frames.length===9?[idle,a,idle,b]:[idle];
  return {frame:sequence[Math.max(0,Math.floor(tick))%sequence.length],flip:direction==='right'};
 }
 function create({container,api,mount,message,openTarget,bindSource,onContextChange}){
  const storageReady=import('./project-draft.js');
  let saving=false,owTick=0,bindingSchema=null,pendingImageDraft=null,contentWorkflow=null,workflowAssetId=null;
  let pendingDeletion=false,bundle=null,revision='new',baseline='',kind='tiles',selected=null,ink=1,frame=0,history=[],future=[],stroke=null,clipboard=null,selection=null,animation=null,sourceImage=null,terrainSlots={};
  container.innerHTML=`<div class="pixel-top"><h1>像素素材</h1><select id="px-bundles" aria-label="素材集"></select><button id="px-new-bundle">新建 tileset</button><button id="px-native-open">原图素材库</button><select id="px-player-slot" aria-label="主角动作"><option value="walk">主角行走 · 9 帧</option><option value="surf">主角冲浪 · 3 帧</option><option value="field_move">主角场景动作 · 5 帧</option><option value="walk_female">女主角行走 · 9 帧</option><option value="surf_female">女主角冲浪 · 3 帧</option><option value="field_move_female">女主角场景动作 · 5 帧</option></select><button id="px-copy-player">复制主角原图</button><select id="px-native-sticker" aria-label="原作训练师卡贴纸"><option value="HOF_1">名人堂 · 等级 1</option><option value="HOF_2">名人堂 · 等级 2</option><option value="HOF_3">名人堂 · 等级 3</option><option value="HOF_4">名人堂 · 等级 4</option><option value="EGG_1">孵蛋 · 等级 1</option><option value="EGG_2">孵蛋 · 等级 2</option><option value="EGG_3">孵蛋 · 等级 3</option><option value="EGG_4">孵蛋 · 等级 4</option><option value="LINK_WIN_1">连接对战胜利 · 等级 1</option><option value="LINK_WIN_2">连接对战胜利 · 等级 2</option><option value="LINK_WIN_3">连接对战胜利 · 等级 3</option><option value="LINK_WIN_4">连接对战胜利 · 等级 4</option></select><select id="px-native-card-tiles" aria-label="原作训练师卡背景图块"><option value="BLUE_0">BLUE · 调色板 0</option><option value="BLUE_1">BLUE · 调色板 1</option><option value="BLUE_2">BLUE · 调色板 2</option><option value="GREEN_0">GREEN · 调色板 0</option><option value="GREEN_1">GREEN · 调色板 1</option><option value="GREEN_2">GREEN · 调色板 2</option><option value="BRONZE_0">BRONZE · 调色板 0</option><option value="BRONZE_1">BRONZE · 调色板 1</option><option value="BRONZE_2">BRONZE · 调色板 2</option><option value="SILVER_0">SILVER · 调色板 0</option><option value="SILVER_1">SILVER · 调色板 1</option><option value="SILVER_2">SILVER · 调色板 2</option><option value="GOLD_0">GOLD · 调色板 0</option><option value="GOLD_1">GOLD · 调色板 1</option><option value="GOLD_2">GOLD · 调色板 2</option><option value="FEMALE_1">女性背景 · 调色板 1</option></select><button id="px-copy-card-tiles">复制卡片图块</button><button id="px-copy-sticker">从原作贴纸新建</button><input id="px-bundle-name" aria-label="素材集名称" placeholder="素材集名称"><button id="px-save">保存素材集</button><button id="px-bind-source" hidden>用于原宝可梦</button><button id="px-clear-source" hidden title="像素素材和游戏图片绑定均保留">关闭快捷绑定</button><button id="px-references">查看使用位置</button><button id="px-remove-bundle">删除素材集</button><button id="px-undo">撤销</button><button id="px-redo">重做</button><button id="px-backups">恢复备份</button><button id="px-export-json">导出 JSON</button><button id="px-import-json">导入 JSON</button><input id="px-json-file" type="file" accept=".json" hidden><span id="px-dirty"></span></div>
  <p class="hint">Tile 为 8×8；metatile 为 16×16 双层组合；预制件组合整栋房屋、树木。OW 精灵按帧精修。索引 0 透明，每套 16 色。</p>
  <div class="pixel-layout"><aside><select id="px-kind" aria-label="素材类型"><option value="tiles">Tile · 像素图块</option><option value="metatiles">Metatile · 双层组合</option><option value="prefabs">预制件 · 房屋 / 树木</option><option value="sprites">OW / 精灵帧</option></select><button id="px-new">新建素材</button><button id="px-duplicate">复制素材</button><button id="px-remove-item">删除所选素材</button><div id="px-items"></div></aside>
  <section><div class="pixel-toolbar"><input id="px-name" aria-label="素材名称"><select id="px-tool" aria-label="像素工具"><option value="pencil">画笔</option><option value="erase">橡皮</option><option value="fill">桶填</option><option value="picker">吸管</option><option value="line">直线</option><option value="rect">矩形</option><option value="select">选区</option></select><button id="px-deselect" disabled>取消选区 Esc</button><button id="px-copy">复制选区</button><button id="px-paste">粘贴</button><button id="px-flip-x">水平翻转</button><button id="px-flip-y">垂直翻转</button><button id="px-rotate">旋转</button><label>缩放 <select id="px-zoom"><option>1</option><option>2</option><option>4</option><option>8</option><option selected>16</option><option>24</option><option>32</option></select></label></div>
  <div class="pixel-canvas-scroll"><canvas id="px-canvas" tabindex="0" aria-label="像素绘图画布"></canvas></div><p id="px-info" class="hint"></p><label>图块调色板 <select id="px-palette-bank" aria-label="图块调色板"></select></label><button id="px-add-palette">新增调色板</button><div id="px-palette"></div><label>当前颜色 <input id="px-color" type="color"></label><button id="px-png">导出 PNG</button><button id="px-import-png">导入图片 / 草稿</button><input id="px-png-file" type="file" accept="image/png,image/webp,image/jpeg" hidden></section>
  <aside><div id="px-draft-reference" hidden><button id="px-open-draft">查看原始草稿</button><section id="px-draft-panel" hidden><p id="px-draft-description"></p><label><input id="px-draft-grid" type="checkbox" checked>显示帧网格</label><canvas id="px-draft-canvas" aria-label="原始草稿对照" style="display:block;width:100%;max-height:320px;object-fit:contain;image-rendering:pixelated;background:repeating-conic-gradient(#869496 0% 25%,#d0dada 0% 50%) 0/8px 8px"></canvas><a id="px-download-draft">下载原始 PNG</a><button id="px-close-draft">收起原图</button></section></div><h3>组合与属性</h3><div id="px-compose"><label>来源 <select id="px-source"></select></label><label>绘制层 <select id="px-layer"><option value="0">底层</option><option value="1">上层</option></select></label><label><input type="checkbox" id="px-part-x">图块水平翻转</label><label><input type="checkbox" id="px-part-y">图块垂直翻转</label><button id="px-clear-part">清除所点格</button></div><div id="px-meta"><label>遮挡 <select id="px-layer-type"><option value="0">上层遮住人物 · Normal</option><option value="1">两层都在人物下方 · Covered</option><option value="2">上层遮住人物 · Split</option></select></label><label>碰撞 <select id="px-collision"><option value="0">可通行</option><option value="3">阻挡</option><option value="1">1</option><option value="2">2</option></select></label><label>高度 <input id="px-elevation" type="number" min="0" max="15"></label><label>行为 <input id="px-behavior" type="number" min="0" max="511"></label></div>
  <details id="px-ui-tiles"><summary>界面底图图块</summary><select id="px-ui-tiles-slot" aria-label="界面底图"><option value="battle_healthbox_colors">战斗血条与文字配色</option><option value="battle_message_colors">战斗消息文字配色</option><option value="ferry_water">渡轮海面与双向布局</option><option value="field_streaks_outdoors">户外秘传技横幅 · 图块与布局</option><option value="field_streaks_indoors">室内秘传技横幅 · 图块与布局</option><option value="hatch_trade">孵蛋／交换背景</option><option value="party">队伍页</option><option value="summary">宝可梦详情页</option><option value="learn_move">招式回忆底图</option><option value="learn_move_sprites">招式回忆箭头</option><option value="menu_info">菜单信息标签</option><option value="trainer_card_0">训练师卡 · 0 星</option><option value="trainer_card_1">训练师卡 · 1 星</option><option value="trainer_card_2">训练师卡 · 2 星</option><option value="trainer_card_3">训练师卡 · 3 星</option><option value="trainer_card_4">训练师卡 · 4 星</option></select><button id="px-copy-ui-tiles">复制界面图块原图</button><p id="px-ui-tiles-bindings"></p><div id="px-ui-layout-controls"><select id="px-ui-layout" aria-label="界面底图预览页"></select><select id="px-ui-layout-tool" aria-label="界面布局工具"><option value="pick">定位图块</option><option value="paint">绘制当前图块</option></select><label><input type="checkbox" id="px-ui-layout-x">布局水平翻转</label><label><input type="checkbox" id="px-ui-layout-y">布局垂直翻转</label><button id="px-ui-layout-restore">恢复当前原生布局</button><canvas id="px-ui-tiles-preview" width="240" height="160" aria-label="界面底图预览" style="width:100%;image-rendering:pixelated"></canvas><p class="hint">点击预览中的图块即可定位并精修；此处预览底图，不含动态文字和人物。</p></div><button id="px-bind-ui-tiles">绑定完整原生图块组</button><button id="px-unbind-ui-tiles">恢复原生图块</button><p id="px-ui-tiles-help" class="hint">保留原生图块编号、布局及动态配色。训练师卡调色板 0–2 为卡片、3 为徽章、4 为星星、5 为女性背景；图块 143 为星星，192–223 为徽章。调色板选择用于预览；游戏按布局编号绘制。</p></details>
  <details id="px-ui-icons"><summary>界面图标</summary><select id="px-ui-slot" aria-label="界面图标类型"></select><button id="px-copy-ui">复制界面图标原图</button><p id="px-ui-bindings"></p><button id="px-bind-ui">绑定当前精灵帧组</button><button id="px-unbind-ui">恢复原生图标</button><p id="px-ui-help" class="hint">每帧对应原生图标状态；保存并构建后生效。</p></details>
  <details id="px-title"><summary>界面与开场素材</summary><label>图层 <select id="px-title-slot"><option value="box">主角图</option><option value="logo">Logo</option><option value="field">背景</option><option value="copyright">开始提示 / 版权</option><option value="screen:battle_textbox">战斗对话框背景</option><option value="screen:evolution_bg">进化背景</option><option value="screen:storage_bg">宝可梦存储 · 背景</option><option value="screen:storage_pattern">宝可梦存储 · 滚动纹理</option><option value="screen:storage_panel">宝可梦存储 · 信息面板</option><option value="screen:bag_bg">背包 · 背景</option><option value="screen:bag_sprite">背包 · 袋子</option><option value="screen:item_pc_bg">物品 PC · 背景</option><option value="screen:berry_pouch_bg">树果袋 · 背景</option><option value="screen:berry_pouch_sprite">树果袋 · 袋子</option><option value="intro:oak">开场 · 大木博士</option><option value="intro:red">开场 · 男主角</option><option value="intro:leaf">开场 · 女主角</option></select></label><button id="px-copy-title">复制标题原图</button><canvas id="px-title-preview" aria-label="标题图层组合预览" style="width:100%;image-rendering:pixelated;background:#26363e"></canvas><p id="px-title-hint" class="hint"></p><ol id="px-title-stack" style="max-height:240px;overflow:auto"></ol><button id="px-title-add">加入当前预制件</button><button id="px-title-original-stack">绑定复制原图的完整组合</button><button id="px-unbind-title">恢复所选标题原图</button><p class="hint">保存并构建后生效。复制原图会保留全部颜色；可分别精修各层图块。</p></details><div id="px-window"><canvas id="px-window-preview" aria-label="窗口拼装预览" hidden style="width:100%;image-rendering:pixelated;background:#26363e"></canvas><p id="px-window-preview-hint" class="hint" hidden>实时拼装预览 · 不改变游戏布局</p><label>窗口边框 <select id="px-window-slot" aria-label="窗口边框"></select></label><button id="px-copy-window">复制窗口原图</button><p id="px-window-bindings" class="hint"></p><button id="px-bind-window">绑定当前精灵为所选窗口</button><button id="px-unbind-window">恢复所选窗口原图</button><p class="hint">保留原图单帧尺寸与透明索引；边框会按原布局平铺。保存并构建后生效。</p></div><details id="px-door"><summary>门的开合动画</summary><p class="hint">从地图选中门并复制开合帧，或制作三个1×1／1×2单层预制件。门格行为设为105，地图装入closed预制件后另行连接出口。修改后重新装入地图，保存并构建生效。</p><label>门元瓦片<select id="px-door-target" aria-label="门动画元瓦片"></select></label><label>开门帧1<select id="px-door-frame-0" aria-label="开门帧1"></select></label><label>开门帧2<select id="px-door-frame-1" aria-label="开门帧2"></select></label><label>开门帧3<select id="px-door-frame-2" aria-label="开门帧3"></select></label><label><input id="px-door-sliding" type="checkbox">使用滑动门音效</label><canvas id="px-door-preview" aria-label="门动画三帧预览" style="width:192px;image-rendering:pixelated;max-width:100%"></canvas><button id="px-door-bind">绑定开门帧</button><button id="px-door-unbind">解除门动画</button><div id="px-door-edit"></div><p id="px-door-status" class="hint"></p></details><details id="px-terrain-animation"><summary>地图图块动画</summary><label>原生动画 <select id="px-terrain-animation-slot" aria-label="地图图块动画"></select></label><p id="px-terrain-animation-info" class="hint"></p><button id="px-copy-terrain-animation">复制地图动画全部帧</button><p id="px-terrain-animation-bindings" class="hint"></p><button id="px-bind-terrain-animation">绑定当前精灵为地图动画</button><button id="px-unbind-terrain-animation">恢复所选地图原生动画</button><p class="hint">按地图原调色板索引精修；此处配色和 FPS 仅用于预览，游戏保持各地图原配色与动画节奏。全局替换使用该动画的地图，保存并构建后生效。</p></details><div id="px-player"><p id="px-player-bindings" class="hint"></p><button id="px-bind-player">绑定当前精灵为所选主角动作</button><button id="px-unbind-player">恢复所选主角原图</button><p class="hint">主角动作固定 16×32，请保持原图帧序；保存并构建后生效。</p></div><div id="px-battle" hidden><p id="px-battle-bindings" class="hint"></p><label>战斗背景 <select id="px-battle-terrain"></select></label><button id="px-bind-battle">将当前预制件绑定为背景</button><button id="px-unbind-battle">恢复所选原生背景</button><p class="hint">全局替换所选地形；需要填满的 15×10 预制件。屏幕外震动边距延伸边缘像素。保存并构建后生效。</p></div><section id="px-tile-animation" hidden><h3>自制图块动画</h3><button id="px-tile-animation-enable">启用两帧动画</button><button id="px-tile-animation-disable">停用动画，保留当前帧</button><label>每帧游戏帧数 <input id="px-tile-period" aria-label="图块动画每帧时长" type="number" min="1" max="3600" value="8"></label><label>相位 <input id="px-tile-phase" aria-label="图块动画相位" type="number" min="0" value="0"></label><p class="hint">使用下方逐帧绘制与播放。将此 tile 组合成 metatile 或预制件，再装入地图；更新后需重新装入已有地图。地图使用正常素材配色；同份动画在相邻地图同步。</p></section><div id="px-size"><label>宽 <input id="px-width" type="number" min="1" max="128"></label><label>高 <input id="px-height" type="number" min="1" max="128"></label><button id="px-resize">调整尺寸</button></div><div id="px-frames"><label>帧 <select id="px-frame"></select></label><button id="px-frame-prev">当前帧前移</button><button id="px-frame-next">当前帧后移</button><button id="px-add-frame">复制为新帧</button><button id="px-remove-frame">删除当前帧</button><button id="px-ow">建立 OW 九帧</button><label>预制件底层地面 <select id="px-prefab-ground"><option value="">无（保留透明像素）</option></select></label><button id="px-to-prefab">当前帧转地图预制件</button><label>FPS <input id="px-fps" type="number" min="1" max="30" value="6"></label><label><input id="px-onion" type="checkbox">洋葱皮（前红 / 后蓝）</label><label>播放内容 <select id="px-preview-mode" aria-label="播放内容"><option value="frames">全部帧顺序</option><option value="down">OW 朝下</option><option value="up">OW 朝上</option><option value="left">OW 朝左</option><option value="right">OW 朝右（镜像）</option></select></label><div id="px-ow-preview" hidden><label>动作 <select id="px-preview-action" aria-label="OW 预览动作"><option value="walk">行走</option><option value="idle">静止</option></select></label><button id="px-preview-step">预览下一拍</button><canvas id="px-preview-canvas" aria-label="OW 动作预览" style="display:block;image-rendering:pixelated;background:repeating-conic-gradient(#869496 0% 25%,#d0dada 0% 50%) 0/12px 12px"></canvas><p id="px-preview-info" class="hint"></p><p class="hint">朝右仅镜像预览，不改源像素。这里预览帧节奏；地图位移和碰撞请在游戏中检查。</p></div><button id="px-animate">播放 / 停止</button></div><div id="px-npc-binding"><label>NPC 外观标识 <input id="px-npc-id" placeholder="OBJ_EVENT_GFX_STUDIO_GUARD"></label><button id="px-register-npc">注册 NPC 外观</button><button id="px-unregister-npc">取消外观注册</button><details><summary>NPC 帧排列与覆盖规则</summary><p class="hint">保存后可在 NPC 外观中选择；构建试玩后进入游戏。宽高 8–128 像素，前三帧依次朝下、上、左，九帧的后六帧依次为下、上、左各两步；朝右由引擎镜像。使用原生标识会替换该外观。</p></details></div><div id="px-resource-binding"><label>图片用途 <select id="px-resource-kind"><option value="battle_front">宝可梦正面 · 64×64 / 1 帧</option><option value="battle_back">宝可梦背面 · 64×64 / 1 帧</option><option value="species_icon">宝可梦图标 · 32×32 / 1–2 帧</option><option value="item_icon">道具图标 · 24×24 / 1 帧</option><option value="trainer_pic">训练师立绘 · 64×64 / 1 帧</option><option value="trainer_card_tiles">训练师卡背景与边框图块</option><option value="trainer_card_sticker">训练师卡贴纸 · 16×16 / 1 帧</option></select></label><label>目标标识 <input id="px-resource-target" list="px-resource-targets" placeholder="PIDGEY / POTION / TRAINER_PIC_STUDIO_GUARD"></label><datalist id="px-resource-targets"></datalist><button id="px-register-resource">绑定游戏图片</button><button id="px-unregister-resource">取消图片绑定</button><details><summary>图片绑定说明</summary><p class="hint">保存并构建后应用。使用已有物种、道具或立绘标识可以替换原图；新立绘标识可供训练师使用。训练师卡贴纸：HOF 为名人堂、EGG 为孵蛋、LINK_WIN 为连接对战胜利，后缀 1–4 为奖励等级；只替换已获得的对应贴纸。取消绑定后恢复原图。帧尺寸须与用途一致。</p></details></div><button id="px-use">用于地图</button><p id="px-use-hint" class="hint">保存后可将 metatile 或整组预制件装入当前地图。原生素材与已有地图颜色不会被覆盖。</p></aside></div>
  <dialog id="px-references-dialog"><h2>素材集使用位置</h2><p id="px-references-summary"></p><ul id="px-references-list"></ul><p class="hint">检查已保存的地图及游戏记录；其他页面尚未保存的草稿不包含在内。</p><button id="px-close-references">关闭</button></dialog><dialog id="px-import-dialog"><h2>从草稿导入像素</h2><img id="px-import-preview" alt="原始图片草稿"><div><label>裁切 X <input id="px-crop-x" type="number" value="0"></label><label>Y <input id="px-crop-y" type="number" value="0"></label><label>宽 <input id="px-crop-w" type="number"></label><label>高 <input id="px-crop-h" type="number"></label><label>帧列数 <input id="px-import-cols" type="number" min="1" max="16" value="1"></label><label>帧行数 <input id="px-import-rows" type="number" min="1" max="16" value="1"></label></div><label><input id="px-import-fit" type="checkbox">按人物轮廓适配：统一比例、居中并对齐脚底</label><label>帧排列 <select id="px-import-order"><option value="grid">保留逐行顺序</option><option value="ow-rows">OW 朝向分行 → 游戏九帧（下／上／左，每行静止／迈步 1／迈步 2）</option></select></label><label>导入颜色 <select id="px-import-palette"><option value="current">沿用当前素材集调色板</option><option value="extract">从裁切草稿提取颜色（15 色 + 透明）</option></select></label><p>导入到当前 tile 或精灵帧，按目标像素尺寸取样。提取颜色会更新当前素材集的共用调色板，已有素材也会换色；整个操作可以撤销。原始草稿保留；导入后可以继续逐像素精修。</p><button id="px-confirm-import">导入为可编辑像素</button><button id="px-cancel-import">取消</button></dialog>`;
  container.insertAdjacentHTML('beforeend',`<dialog id="px-native-dialog" aria-label="原图素材库" style="width:min(1000px,94vw);max-height:90vh;overflow:auto"><h2>原图素材库</h2><p class="hint">浏览可复制的原生素材。预览不创建草稿；复制后可精修并按需绑定。</p><div id="px-native-tabs" role="tablist" aria-label="原图分类" style="display:flex;gap:6px;flex-wrap:wrap"></div><label>查找 <input id="px-native-search" type="search" placeholder="名称或标识" aria-label="查找原图"></label><p id="px-native-count" class="hint"></p><style>#px-native-body{display:grid;grid-template-columns:minmax(180px,1fr) minmax(200px,2fr);gap:16px}#px-native-body>*{min-width:0}#px-native-body section{overflow-wrap:anywhere}@media(max-width:650px){#px-native-body{grid-template-columns:1fr}}</style><div id="px-native-body"><select id="px-native-list" size="10" aria-label="原图列表" style="width:100%;min-height:250px"></select><section><h3 id="px-native-label"></h3><p id="px-native-spec" class="hint"></p><img id="px-native-preview" alt="原图预览" style="display:block;max-width:100%;max-height:320px;min-width:96px;image-rendering:pixelated;background:repeating-conic-gradient(#869496 0% 25%,#d0dada 0% 50%) 0/8px 8px"><p id="px-native-status" role="status"></p></section></div><button id="px-native-copy" disabled>复制为可编辑素材</button><button id="px-native-close">关闭</button></dialog>`);
  container.insertAdjacentHTML('beforeend',`<dialog id="px-backup-dialog"><h2>像素草稿备份</h2><p>恢复为新的未绑定素材集，原备份保留。</p><select id="px-backup-list" aria-label="像素备份"></select><button id="px-backup-restore">恢复为新素材集</button><button id="px-backup-export">导出备份 JSON</button><button id="px-backup-close">关闭</button></dialog>`);
  const $=id=>container.querySelector('#px-'+id),item=()=>bundle?.[kind]?.find(i=>i.id===selected),key=()=>`firered.studio.pixel.v1.${bundle.id}`;
  const properties=$('tile-animation').parentElement;properties.style.display='flex';properties.style.flexDirection='column';
  const paletteIndex=()=>kind==='tiles'?(item()?.palette_index||0):0;
  const activePalette=()=>[bundle.palette,...(bundle.extra_palettes||[])][paletteIndex()];
  let referenceId=null,referenceImage=null,referenceMeta=null;
  function syncDraftReference(){
   $('draft-reference').hidden=!bundle?.source_draft;
   if(referenceId!==bundle?.source_draft){referenceId=bundle?.source_draft;referenceImage=referenceMeta=null;$('draft-panel').hidden=true;$('open-draft').disabled=false;$('download-draft').removeAttribute('href');}
  }
  function drawDraftReference(){if(!referenceImage||!referenceMeta)return;
   const c=$('draft-canvas');c.width=referenceImage.naturalWidth;c.height=referenceImage.naturalHeight;const ctx=c.getContext('2d');ctx.drawImage(referenceImage,0,0);
   if($('draft-grid').checked){ctx.strokeStyle='#ff007f';ctx.lineWidth=Math.max(1,Math.max(c.width,c.height)/512);ctx.beginPath();for(let x=1;x<referenceMeta.columns;x++){ctx.moveTo(c.width*x/referenceMeta.columns,0);ctx.lineTo(c.width*x/referenceMeta.columns,c.height);}for(let y=1;y<referenceMeta.rows;y++){ctx.moveTo(0,c.height*y/referenceMeta.rows);ctx.lineTo(c.width,c.height*y/referenceMeta.rows);}ctx.stroke();}
  }
  $('open-draft').onclick=async()=>{const id=bundle?.source_draft;if(!id)return;$('open-draft').disabled=true;
   try{const d=await api('image-draft?id='+encodeURIComponent(id));const img=new Image();img.src=d.image;await img.decode();if(bundle?.source_draft!==id)return;referenceMeta=d;referenceImage=img;
    $('draft-description').textContent=`${d.name} · ${d.columns}×${d.rows} 帧 · 目标每帧 ${d.frame_width}×${d.frame_height} 像素\n${d.prompt}`;
    $('download-draft').href=d.image;$('download-draft').download=d.id+'.png';$('draft-panel').hidden=false;drawDraftReference();
   }catch(e){if(bundle?.source_draft===id)message(e.message);}finally{if(bundle?.source_draft===id)$('open-draft').disabled=false;}
  };
  $('draft-grid').onchange=drawDraftReference;$('close-draft').onclick=()=>$('draft-panel').hidden=true;
  function change(fn){stop();const before=clone(bundle);fn();if(JSON.stringify(before)!==JSON.stringify(bundle)){history.push(before);if(history.length>80)history.shift();future=[];}draw();}
  function dirty(){if(!bundle)return;for(const t of bundle.tiles||[])if(t.frames?.length)t.pixels=[...t.frames[0]];if(pendingDeletion){$('dirty').textContent='待删除 · 在助手中保存或撤销';$('save').disabled=$('undo').disabled=$('redo').disabled=true;return;}const changed=JSON.stringify(bundle)!==baseline;$('dirty').textContent=changed?'未保存草稿':'已保存';$('save').disabled=saving||!changed;$('undo').disabled=!history.length;$('redo').disabled=!future.length;
   if(stroke||animation)return;
   try{localStorage.setItem('firered.studio.pixel.active',bundle.id);}catch{}
   const id=bundle.id,snapshot=clone({...(workflowAssetId===id&&contentWorkflow?{_content_workflow:contentWorkflow}:{}),value:bundle,revision,dirty:changed,history:{undo:history,redo:future},view:{kind,selected,frame,ink,zoom:$('zoom').value,tool:$('tool').value,onion:$('onion').checked,previewMode:$('preview-mode').value,previewAction:$('preview-action').value}});
   storageReady.then(s=>s.writePixelDraft(id,snapshot)).catch(()=>message('素材草稿未持久化，请导出 JSON 备份'));
  }
  async function localBundles(){return (await storageReady).pixelDrafts();}
  let nativeRows=null,nativeFamily='',nativeRequest=0;
  function nativeSelection(){return nativeRows?.find(row=>row.id===$('native-list').value);}
  async function previewNative(){
   const request=++nativeRequest,row=nativeSelection();$('native-copy').disabled=true;$('native-preview').hidden=true;
   $('native-label').textContent=row?.label||'没有匹配的素材';$('native-spec').textContent=row?`${row.width}×${row.height} · ${row.preview_note} · ${row.id}`:'';
   if(!row){$('native-status').textContent='';return;}$('native-status').textContent='正在载入原图…';
   try{const value=await api('art-source-preview?family='+encodeURIComponent(row.family)+'&slot='+encodeURIComponent(row.slot));if(request!==nativeRequest||!$('native-dialog').open)return;
    $('native-preview').src=value.image;await $('native-preview').decode();if(request!==nativeRequest||!$('native-dialog').open)return;
    $('native-preview').hidden=false;$('native-status').textContent='原图预览';$('native-copy').disabled=false;
   }catch(e){if(request===nativeRequest)$('native-status').textContent=e.message;}
  }
  function filterNative(){
   const previous=$('native-list').value,q=$('native-search').value.trim().toLowerCase(),rows=(nativeRows||[]).filter(row=>(!nativeFamily||row.family===nativeFamily)&&`${row.label} ${row.id} ${row.group}`.toLowerCase().includes(q));
   $('native-list').replaceChildren(...rows.map(row=>new Option(row.label+' · '+row.slot,row.id)));$('native-list').value=rows.some(row=>row.id===previous)?previous:rows[0]?.id||'';
   $('native-count').textContent=`${rows.length} / ${nativeRows?.length||0} 组可复制原图`;
   for(const button of $('native-tabs').children)button.setAttribute('aria-selected',String(button.dataset.family===nativeFamily));previewNative();
  }
  $('native-open').onclick=async()=>{try{
   $('native-dialog').showModal();if(!nativeRows)nativeRows=await api('art-sources');
   const groups=[['','全部'],...new Map(nativeRows.map(row=>[row.family,row.group]))];$('native-tabs').replaceChildren(...groups.map(([family,label])=>{const button=document.createElement('button');button.textContent=label;button.dataset.family=family;button.setAttribute('role','tab');button.onclick=()=>{nativeFamily=family;filterNative();};return button;}));filterNative();
  }catch(e){$('native-status').textContent=e.message;}};
  $('native-list').onchange=previewNative;$('native-search').oninput=filterNative;
  $('native-close').onclick=()=>{$('native-dialog').close();nativeRequest++;};$('native-dialog').onclose=()=>{nativeRequest++;};
  $('native-copy').onclick=async()=>{try{
   const row=nativeSelection();if(!row||$('native-copy').disabled)return;$('native-copy').disabled=true;stop();dirty();const snapshot=JSON.stringify(bundle),id=uid('native_'+row.family+'_'+row.slot);
   const result=await api('content-preview',{plan:{operations:[{tool:row.copy.tool,target:id,args_json:JSON.stringify(row.copy.args)}]}});if(JSON.stringify(bundle)!==snapshot)throw Error('素材已改变，请重新复制');
   bundle=result.drafts.find(d=>d.table==='assets'&&d.id===id).value;revision='new';baseline='';pendingDeletion=false;history=[];future=[];kind=row.kind;selected=bundle[kind][0]?.id||null;frame=0;selection=null;
   if(['screen','title','intro'].includes(row.family)){$('title-slot').value=row.family==='title'?row.slot:row.family+':'+row.slot;$('title').open=true;}
   else if(row.family==='player')$('player-slot').value=row.slot;
   else if(row.family==='window')$('window-slot').value=row.slot;
   else if(row.family==='icons'){$('ui-slot').value=row.slot;$('ui-icons').open=true;}
   else if(row.family==='tiles'){$('ui-tiles-slot').value=row.slot;$('ui-tiles').open=true;}
   await refreshList();draw();$('native-dialog').close();message('已复制'+row.label+'；精修后可绑定，原素材草稿仍保留。');
  }catch(e){$('native-status').textContent=e.message;$('native-copy').disabled=false;}};
  async function refreshList(){const d=await api('assets');terrainSlots=d.tileset_animation_slots||{};const selectedSlot=$('terrain-animation-slot').value;$('terrain-animation-slot').replaceChildren(...Object.entries(terrainSlots).map(([slot,v])=>new Option(slot+' · '+v.frames+' 帧',slot)));if(terrainSlots[selectedSlot])$('terrain-animation-slot').value=selectedSlot;const entries=[...d.tilesets];for(const local of await localBundles())if(!entries.some(b=>b.id===local.value.id))entries.push({id:local.value.id,name:local.value.name+' · 草稿'});$('bundles').replaceChildren(...entries.map(b=>new Option(b.name,b.id)));if(bundle&&!entries.some(b=>b.id===bundle.id))$('bundles').add(new Option(bundle.name+' · 草稿',bundle.id));if(bundle)$('bundles').value=bundle.id;}
  async function load(id){stop();const local=await (await storageReady).readPixelDraft(id);let d;try{d=await api('asset?id='+encodeURIComponent(id));}catch(e){if(!local||local.revision!=='new')throw e;d={value:local.value,revision:'new'};}
   pendingDeletion=false;const recordDraft=await (await storageReady).readEditorDraft('firered.studio.draft.v1.assets.'+id,{observe:false});
   pendingDeletion=recordDraft?.value?._studio_delete===true;
   contentWorkflow=local?.revision===d.revision?local._content_workflow||null:null;workflowAssetId=id;
   bundle=d.value;revision=d.revision;baseline=revision==='new'?'':JSON.stringify(bundle);history=[];future=[];
   selected=null;selection=null;frame=0;
   if(local&&local.revision===revision){const h=(await storageReady).pixelHistory(local);bundle=local.value;history=h.undo;future=h.redo;const v=local.view||{};if(['frames','down','up','left','right'].includes(v.previewMode))$('preview-mode').value=v.previewMode;if(['walk','idle'].includes(v.previewAction))$('preview-action').value=v.previewAction;if(['tiles','metatiles','prefabs','sprites'].includes(v.kind))kind=v.kind;selected=typeof v.selected==='string'?v.selected:null;frame=Number.isInteger(v.frame)?Math.max(0,v.frame):0;ink=Number.isInteger(v.ink)&&v.ink>=0&&v.ink<16?v.ink:1;if(['1','2','4','8','16','24','32'].includes(v.zoom))$('zoom').value=v.zoom;if(['pencil','erase','fill','picker','line','rect','select'].includes(v.tool))$('tool').value=v.tool;$('onion').checked=v.onion===true;
   }else if(local&&local.dirty!==false){await (await storageReady).archivePixelDraft(bundle.id,local);message('素材源已变化，旧草稿保留为冲突备份');}
   draw();await refreshList();}
  async function openSprite(id,sprite,selectedFrame=0){await load(id);if(!bundle.sprites.some(s=>s.id===sprite))throw Error('未找到像素精灵');kind='sprites';selected=sprite;frame=Math.max(0,Math.min(selectedFrame,item().frames.length-1));selection=null;draw();}
  async function open(){bindingSchema=await api('authoring-schema');if(!bundle){pendingDeletion=false;const d=await api('assets'),local=await localBundles(),active=localStorage.getItem('firered.studio.pixel.active');if(active&&(local.some(v=>v.value.id===active)||d.tilesets.some(v=>v.id===active)))await load(active);else if(local.length)await load(local[0].value.id);else if(d.tilesets.length)await load(d.tilesets[0].id);else{pendingDeletion=false;bundle=blank();revision='new';baseline='';}}await refreshList();draw();}
  async function reload(){
   if(bundle){const view={id:bundle.id,kind,selected,frame,selection:selection?{...selection}:null};bundle=null;
    try{await load(view.id);if(!pendingDeletion&&bundle[view.kind]?.some(v=>v.id===view.selected)){
     kind=view.kind;selected=view.selected;frame=Math.max(0,Math.min(view.frame,(item().frames?.length||1)-1));const s=surface(),a=view.selection;
     selection=s&&a&&a.x>=0&&a.y>=0&&a.w>0&&a.h>0&&a.x+a.w<=s.width&&a.y+a.h<=s.height?a:null;draw();
    }return;}catch{}}
   await open();
  }
  function stop(){if(animation)clearInterval(animation);animation=null;$('animate').setAttribute('aria-pressed','false');}
  const uiSlots={hp_bar_hp_text:['血条 · HP 字样', 8, 8, 2],hp_bar_green:['血条 · 绿色填充', 8, 8, 9],exp_bar:['经验条填充', 8, 8, 9],status_psn:['战斗状态 · 中毒', 8, 8, 3],status_par:['战斗状态 · 麻痹', 8, 8, 3],status_slp:['战斗状态 · 睡眠', 8, 8, 3],status_frz:['战斗状态 · 冰冻', 8, 8, 3],status_brn:['战斗状态 · 灼伤', 8, 8, 3],hp_bar_yellow:['血条 · 黄色填充', 8, 8, 9],hp_bar_red:['血条 · 红色填充', 8, 8, 9],hp_bar_left_border:['血条左端', 8, 8, 1],ball_party_summary:['队伍托盘精灵球', 8, 8, 4],ball_caught:['战斗已捕获标记', 8, 8, 1],battle_back_red:['男主角 · 战斗背面动画', 64, 64, 5],battle_back_leaf:['女主角 · 战斗背面动画', 64, 64, 5],healthbox_opponent:['单打 · 对手血条', 128, 32, 1],healthbox_player:['单打 · 我方血条', 128, 64, 1],healthbox_doubles_player:['双打 · 我方血条', 128, 32, 1],healthbox_doubles_opponent:['双打 · 对手血条', 128, 32, 1],healthbox_safari:['狩猎区 · 血条', 128, 64, 1],party_summary_bar:['战斗队伍托盘', 128, 8, 1],bag_swap:['背包交换指示条', 16, 16, 2],red_arrow:['列表红箭头', 16, 16, 1],scroll_arrow:['列表滚动箭头', 16, 16, 4],enemy_mon_shadow:['对手脚下阴影', 32, 8, 1],storage_waveform:['存储波形',16,8,7],storage_markings:['存储标记组合',32,8,16],storage_cursor:['存储手形光标',32,32,4],storage_shadow:['存储光标阴影',16,16,1],party_ball:['队伍精灵球',32,32,2],held_item:['携带物标记',8,8,2],status:['状态图标',32,8,8],types:['属性图标',32,12,18],caught:['已捕获标记',12,12,1],keypad:['按键图标',8,12,6]};
  Object.assign(uiSlots,{ferry_boat:['渡轮船体',64,40,1],ferry_wake:['渡轮尾浪',32,32,4],hatch_egg:['孵蛋破壳动画',32,32,4],hatch_shards:['蛋壳碎片',8,8,4]});
  Object.assign(uiSlots,{"field_grass": ["草丛摇动", 16, 16, 5], "field_dust": ["推石尘土", 16, 8, 3], "field_heal_ball": ["治疗发光精灵球", 8, 8, 1], "field_heal_monitor": ["治疗显示屏", 32, 16, 4], "field_hof_monitor": ["名人堂显示屏", 16, 16, 4], "field_streaks_outdoors": ["户外秘传技条纹图块", 8, 8, 16], "field_streaks_indoors": ["室内秘传技条纹图块", 8, 8, 4], "field_emotes": ["人物表情气泡", 16, 16, 15]});
  Object.assign(uiSlots,{"battle_ball_poke": ["精灵球 · 捕捉／放出", 16, 16, 3], "battle_ball_great": ["超级球 · 捕捉／放出", 16, 16, 3], "battle_ball_ultra": ["高级球 · 捕捉／放出", 16, 16, 3], "battle_ball_master": ["大师球 · 捕捉／放出", 16, 16, 3], "battle_ball_safari": ["狩猎球 · 捕捉／放出", 16, 16, 3], "battle_ball_net": ["捕网球 · 捕捉／放出", 16, 16, 3], "battle_ball_dive": ["潜水球 · 捕捉／放出", 16, 16, 3], "battle_ball_nest": ["巢穴球 · 捕捉／放出", 16, 16, 3], "battle_ball_repeat": ["重复球 · 捕捉／放出", 16, 16, 3], "battle_ball_timer": ["计时球 · 捕捉／放出", 16, 16, 3], "battle_ball_luxury": ["豪华球 · 捕捉／放出", 16, 16, 3], "battle_ball_premier": ["纪念球 · 捕捉／放出", 16, 16, 3], "battle_ball_particles": ["开球粒子", 8, 8, 8]});
  const uiBound=()=>kind==='sprites'&&Object.values(bundle?.ui_icons||{}).includes(item()?.id);
  const uiLayoutWidth=slot=>slot==='hatch_trade'?64:slot?.startsWith("trainer_card_")?30:32;
  function drawUiTiles(){
   const slot=$('ui-tiles-slot').value;
   $('ui-tiles-help').textContent=['battle_healthbox_colors','battle_message_colors'].includes(slot)?'原生索引配色；色卡图块仅供预览，不绘制进游戏。修改下方调色板并绑定后生效。消息配色提供两套调色板；索引 0 可编辑。':slot.startsWith('trainer_card_')?'训练师卡调色板 0–2 为卡片、3 为徽章、4 为星星、5 为女性背景；图块 143 为星星，192–223 为徽章。':slot==='learn_move_sprites'?'滚动箭头：图块 4–5 为向下，6–7 为向上。索引 0 透明，位置由界面决定。':slot==='menu_info'?'信息标签保留原生图块编号，提供两套配色。索引 0 透明，位置由界面决定。':slot.startsWith('field_streaks_')?'完整32×10横幅；索引0透明，支持翻转并随游戏滚动。完整图块组绑定优先于旧条纹图片绑定；解除后恢复旧图片与原生布局。':slot==='ferry_water'?'海面索引0为不透明底色；向东与向西分别编辑32×32布局，保存并构建后参与滚动。':slot==='hatch_trade'?'完整64×32布局；调色板0来自复制时的消息底色，1–3为背景配色。两个场景共享绑定，翻转会进入游戏；消息框本身另行编辑。':'保留原生图块编号。调色板选择用于预览，游戏按布局编号绘制。';
   const source=bundle.source_resource,layouts=source?.ui_tiles===$('ui-tiles-slot').value?source.ui_layouts:null;
   const select=$('ui-layout'),canvas=$('ui-tiles-preview');$('ui-layout-controls').hidden=select.hidden=canvas.hidden=!layouts||!Object.keys(layouts).length;if(select.hidden)return;
   const old=select.value;select.replaceChildren(...Object.keys(layouts).map(id=>new Option(({banner:'秘传技横幅 · 32×10',wb_tilemap:'向西航行',eb_tilemap:'向东航行',front:'训练师卡正面',bg:'训练师卡背景',bg_map:'界面底图',page_info_map:'基础信息',page_skills_map:'能力',page_moves_map:'招式',page_moves_info_map:'招式说明'})[id]||id,id)));if(layouts[old])select.value=old;
   const entries=bundle.ui_tilemaps?.[source.ui_tiles]?.[select.value]||layouts[select.value],ids=bundle.ui_tile_banks?.[source.ui_tiles]||source.tile_order,tiles=new Map(bundle.tiles.map(t=>[t.id,t])),palettes=[bundle.palette,...(bundle.extra_palettes||[])],ctx=canvas.getContext('2d');
   const cols=slot==='hatch_trade'?64:slot==='ferry_water'||slot.startsWith('field_streaks_')?32:30,rows=slot.startsWith('field_streaks_')?10:['hatch_trade','ferry_water'].includes(slot)?32:20;canvas.width=cols*8;canvas.height=rows*8;ctx.fillStyle='#131d27';ctx.fillRect(0,0,canvas.width,canvas.height);
   for(let ty=0;ty<rows;ty++)for(let tx=0;tx<cols;tx++){
    const e=entries[ty*uiLayoutWidth(source.ui_tiles)+tx],tile=tiles.get(ids[e&1023]),colors=palettes[e>>>12];if(!tile||!colors)continue;
    for(let y=0;y<8;y++)for(let x=0;x<8;x++){const ink=tile.pixels[(e&2048?7-y:y)*8+(e&1024?7-x:x)];if(!ink&&!['party','learn_move','hatch_trade','ferry_water','battle_healthbox_colors','battle_message_colors'].includes(source.ui_tiles))continue;ctx.fillStyle=colors[ink];ctx.fillRect(tx*8+x,ty*8+y,1,1);}
   }
  }
  function draw(){onContextChange?.();if(!bundle)return;$('deselect').disabled=!selection;syncDraftReference();container.querySelector('.pixel-layout').inert=pendingDeletion;$('bundle-name').disabled=pendingDeletion;$('remove-bundle').disabled=pendingDeletion;if(!item())selected=bundle[kind]?.[0]?.id||null;const current=item();frame=current?.frames?Math.max(0,Math.min(frame,current.frames.length-1)):0;$('bundle-name').value=bundle.name;$('kind').value=kind;
   const target=bundle.source_target,size=target?.slot==='footprint'?16:target?.slot==='icon'?32:64;
   $('bind-source').hidden=!target||!bindSource;$('clear-source').hidden=!target;$('clear-source').disabled=pendingDeletion;$('bind-source').textContent=target?'用于 '+target.id+' 的'+({front:'正面',back:'背面',icon:'菜单图标',footprint:'图鉴足迹'}[target.slot]||'图片'):'用于原宝可梦';$('bind-source').title=`需要 ${size}×${size} 精灵，`+(size===32?'1 或 2 帧':size===16?'1 帧；索引 0 透明，其余像素为单色墨迹':'1 帧');$('bind-source').disabled=pendingDeletion||kind!=='sprites'||!current||current.width!==size||current.height!==size||!(size===32?[1,2]:[1]).includes(current.frames?.length);
   const owValid=kind==='sprites'&&!!owPose(current,'down');
   for(const option of $('preview-mode').options)option.disabled=option.value!=='frames'&&!owValid;
   if(!owValid&&$('preview-mode').value!=='frames'){stop();$('preview-mode').value='frames';}
   const pose=owValid?owPose(current,$('preview-mode').value,owTick,$('preview-action').value==='walk'):null;
   $('ow-preview').hidden=!pose;
   if(pose){const preview=$('preview-canvas');preview.width=current.width;preview.height=current.height;preview.style.width=current.width*6+'px';preview.style.height=current.height*6+'px';const ctx=preview.getContext('2d');ctx.imageSmoothingEnabled=false;if(pose.flip){ctx.translate(current.width,0);ctx.scale(-1,1);}ctx.drawImage(canvasImage(bundle,raster(bundle,'sprites',current,pose.frame)),0,0);$('preview-info').textContent=`源帧 ${pose.frame+1} / ${current.frames.length}${pose.flip?' · 镜像':''}${current.frames.length===3?' · 三帧素材仅静止':''}`;preview.dataset.frame=pose.frame;preview.dataset.flip=String(pose.flip);}
   $('items').replaceChildren();for(const v of bundle[kind]||[]){const b=document.createElement('button');b.className=v.id===selected?'selected':'';const c=canvasImage(bundle,raster(bundle,kind,v));c.style.width=Math.min(c.width*3,80)+'px';b.append(c,document.createTextNode(v.name));b.onclick=()=>{stop();selected=v.id;selection=null;frame=0;draw();};$('items').append(b);}
   for(const id of ['canvas','name','tool','copy','paste','flip-x','flip-y','rotate','png','use','duplicate','remove-item','remove-frame','add-frame','animate','ow','resize'])$(id).disabled=!current;
   $('compose').hidden=!['metatiles','prefabs'].includes(kind);$('meta').hidden=kind!=='metatiles';$('size').hidden=!['prefabs','sprites'].includes(kind);$('frames').hidden=kind!=='sprites'&&!(kind==='tiles'&&current?.frames);$('tile-animation').hidden=kind!=='tiles';$('tile-animation').style.order=kind==='tiles'?'-3':'';$('frames').style.order=kind==='tiles'?'-2':'';const tileAnimated=kind==='tiles'&&Boolean(current?.frames);$('tile-animation-enable').disabled=!current||tileAnimated;$('tile-animation-disable').disabled=!tileAnimated;$('tile-period').disabled=$('tile-phase').disabled=!tileAnimated;$('tile-period').value=current?.period||8;$('tile-phase').value=current?.phase||0;$('tile-phase').max=Number($('tile-period').value)-1;for(const id of ['ow','to-prefab'])$(id).hidden=kind!=='sprites';$('prefab-ground').parentElement.hidden=$('fps').parentElement.hidden=kind!=='sprites';
   const sources=kind==='metatiles'?bundle.tiles:bundle.metatiles,oldSource=$('source').value;$('source').replaceChildren(...sources.map(t=>new Option(t.name,t.id)));if(sources.some(t=>t.id===oldSource))$('source').value=oldSource;
   const paletteSets=[bundle.palette,...(bundle.extra_palettes||[])];$('palette-bank').replaceChildren(...paletteSets.map((_,i)=>new Option('调色板 '+i,i)));$('palette-bank').value=paletteIndex();$('palette-bank').disabled=kind!=='tiles'||!current;$('add-palette').disabled=kind!=='tiles'||!current||paletteSets.length>=13;
   const opaqueZero=kind==='tiles'&&(['party','learn_move','hatch_trade','ferry_water','battle_healthbox_colors','battle_message_colors'].includes(bundle.source_resource?.ui_tiles)||['party','learn_move','hatch_trade','ferry_water','battle_healthbox_colors','battle_message_colors'].some(slot=>bundle.ui_tile_banks?.[slot]));
   $('palette').replaceChildren(...activePalette().map((c,i)=>{const b=document.createElement('button');b.style.background=i===0&&!opaqueZero?'repeating-conic-gradient(#869496 0% 25%,#d0dada 0% 50%) 0/8px 8px':c;b.className=i===ink?'selected':'';b.textContent=i.toString(16);b.title=i===0&&!opaqueZero?'0 · 透明':c;b.onclick=()=>{ink=i;draw();};return b;}));$('color').value=activePalette()[ink];$('color').disabled=ink===0&&!opaqueZero;
   const uiSlot=$('ui-slot').value;$('ui-help').textContent=uiSlot.startsWith('field_streaks_')?'每帧是一个8×8图块编号，按原生布局与滚动使用；不要按时间动画重排。保存并构建后生效。':uiSlot.startsWith('field_')&&uiSlot!=='field_emotes'?'保留16色索引及重复颜色；治疗发光按索引控制。此处fps仅供预览，游戏沿用原生时序。保存并构建后生效。':'每帧对应原生图标状态；保存并构建后生效。';
   const ui=uiSlots[$('ui-slot').value];$('ui-bindings').textContent=Object.entries(bundle.ui_icons||{}).map(([slot,id])=>uiSlots[slot][0]+' → '+id).join('，')||'未绑定';$('bind-ui').disabled=kind!=='sprites'||!current||current.width!==ui[1]||current.height!==ui[2]||current.frames.length!==ui[3];$('unbind-ui').disabled=!Object.hasOwn(bundle.ui_icons||{},$('ui-slot').value);
   drawUiTiles();const bankSlot=$('ui-tiles-slot').value;$('ui-tiles-bindings').textContent=Object.keys(bundle.ui_tile_banks||{}).join('，')||'未绑定';$('unbind-ui-tiles').disabled=!Object.hasOwn(bundle.ui_tile_banks||{},bankSlot);$('bind-ui-tiles').disabled=bundle.source_resource?.ui_tiles!==bankSlot||!bundle.source_resource?.tile_order?.every(id=>bundle.tiles.some(t=>t.id===id));
   if(Object.keys(bundle.ui_tile_banks||{}).length)$('add-palette').disabled=true;
   const terrainSlot=$('terrain-animation-slot').value,terrainSpec=terrainSlots[terrainSlot];$('terrain-animation-info').textContent=terrainSpec?`${terrainSpec.width}×${terrainSpec.height} · ${terrainSpec.frames} 帧 · 每 ${terrainSpec.period} 游戏帧更新（相位 ${terrainSpec.phase}）`:'';$('terrain-animation-bindings').textContent='地图动画绑定：'+(Object.entries(bundle.tileset_animations||{}).map(([slot,id])=>slot+' → '+id).join('，')||'无');$('bind-terrain-animation').disabled=!terrainSpec||kind!=='sprites'||!current||current.width!==terrainSpec.width||current.height!==terrainSpec.height||current.frames.length!==terrainSpec.frames;$('unbind-terrain-animation').disabled=!Object.hasOwn(bundle.tileset_animations||{},terrainSlot);
   $('player-bindings').textContent='主角绑定：'+(Object.entries(bundle.player_sheets||{}).map(([slot,id])=>slot+' → '+id).join('，')||'无');$('unbind-player').disabled=!Object.hasOwn(bundle.player_sheets||{},$('player-slot').value);$('bind-player').disabled=kind!=='sprites'||!current||current.width!==16||current.height!==32||current.frames.length!==({walk:9,surf:3,field_move:5,walk_female:9,surf_female:3,field_move_female:5}[$('player-slot').value]);
   const windowSize=windowSlots[$('window-slot').value];$('window-bindings').textContent='窗口绑定：'+(Object.entries(bundle.window_frames||{}).map(([slot,id])=>windowSlots[slot][0]+' → '+id).join('，')||'无');$('unbind-window').disabled=!Object.hasOwn(bundle.window_frames||{},$('window-slot').value);$('bind-window').disabled=kind!=='sprites'||!current||current.width!==windowSize[1]||current.height!==windowSize[2]||current.frames.length!==1;
   const preview=$('window-preview'),showWindow=!$('bind-window').disabled;preview.hidden=$('window-preview-hint').hidden=!showWindow;
   if(showWindow){const r=windowRaster(current,$('window-slot').value);preview.width=r.width;preview.height=r.height;const pc=preview.getContext('2d');pc.fillStyle='#ffffff';pc.fillRect(r.inset,8,r.width-r.inset*2,32);pc.drawImage(canvasImage(bundle,r),0,0);}
   drawTitle();drawDoor();
   const canvas=$('canvas'),ctx=canvas.getContext('2d');if(!current){canvas.width=canvas.height=128;ctx.clearRect(0,0,128,128);$('info').textContent='新建 tile，或导入素材集开始制作';dirty();return;}
   $('battle').hidden=kind!=='prefabs';$('battle-bindings').textContent='当前素材集绑定：'+(Object.entries(bundle.battle_backgrounds||{}).map(([terrain,prefab])=>terrain+' → '+prefab).join('，')||'无');$('unbind-battle').disabled=!Object.hasOwn(bundle.battle_backgrounds||{},$('battle-terrain').value);$('bind-battle').disabled=kind!=='prefabs'||current.width!==15||current.height!==10;
   $('name').value=current.name;const r=raster(bundle,kind,current,frame),im=canvasImage(bundle,r);canvas.width=r.width;canvas.height=r.height;if(kind==='sprites'&&$('onion').checked&&!animation){for(const [offset,color]of [[-1,'#ff6677'],[1,'#55bbee']]){const pixels=current.frames[frame+offset];if(!pixels)continue;ctx.globalAlpha=.35;ctx.fillStyle=color;pixels.forEach((ink,i)=>{if(ink)ctx.fillRect(i%r.width,Math.floor(i/r.width),1,1);});}ctx.globalAlpha=1;}ctx.drawImage(im,0,0);const z=Number($('zoom').value);canvas.style.width=r.width*z+'px';canvas.style.height=r.height*z+'px';
   if(selection){ctx.strokeStyle='#ffffff';ctx.lineWidth=1;ctx.strokeRect(selection.x+.5,selection.y+.5,selection.w-1,selection.h-1);}
   $('info').textContent=`${r.width} × ${r.height} px · ${current.id}`;
   $('npc-binding').hidden=kind!=='sprites'||!npcSize(current);$('resource-binding').hidden=kind!=='sprites';
   if(kind==='sprites'){$('resource-kind').value=current.resource?.kind||'battle_front';$('resource-target').value=current.resource?.target||'';$('unregister-resource').disabled=!current.resource;resourceOptions();$('npc-id').value=current.npc_graphics||'';$('unregister-npc').disabled=!current.npc_graphics;}
   if(kind==='metatiles')for(const [id,k]of [['layer-type','layer'],['collision','collision'],['elevation','elevation'],['behavior','behavior']])$(id).value=current[k]??0;
   if(['prefabs','sprites'].includes(kind)){$('width').value=current.width;$('height').value=current.height;}
   if(kind==='sprites'){const ground=$('prefab-ground').value;$('prefab-ground').replaceChildren(new Option('无（保留透明像素）',''),...bundle.metatiles.filter(m=>m.tiles.slice(4).every(p=>p===null)).map(m=>new Option(m.name,m.id)));if([...$('prefab-ground').options].some(o=>o.value===ground))$('prefab-ground').value=ground;}
   if(kind==='sprites'||tileAnimated){$('frame').replaceChildren(...current.frames.map((_,i)=>new Option('帧 '+(i+1)+(kind==='sprites'&&current.frames.length===9?' · '+['下静止','上静止','左静止（右镜像）','下迈步 1','下迈步 2','上迈步 1','上迈步 2','左迈步 1','左迈步 2'][i]:''),i)));$('frame').value=frame;$('remove-frame').disabled=current.frames.length<=(kind==='tiles'?2:1);$('add-frame').disabled=current.frames.length>=64||kind==='tiles'&&(current.frames.length+1)*(current.period||8)>65535;$('frame-prev').disabled=frame===0;$('frame-next').disabled=frame===current.frames.length-1;$('fps').value=current.fps||6;}
   $('use').textContent=kind==='sprites'?'保存为 NPC 外观':'用于地图';$('use').disabled=!['metatiles','prefabs'].includes(kind)&&!(kind==='sprites'&&current.width>=8&&current.width<=128&&current.height>=8&&current.height<=128&&[1,9].includes(current.frames.length));$('use-hint').textContent=kind==='sprites'?'NPC 宽高支持 8–128 像素，脚底居中对齐所在格，碰撞仍为一格：单帧为静态外观；九帧为下/上/左静止，下两步、上两步、左两步；朝右镜像。保存后可在地图 NPC 外观列表选择。':'保存后可将 metatile 或预制件装入当前地图。';dirty();
  }
  function newItem(){if(!bundle)return;change(()=>{const id=uid(kind.slice(0,-1));let value={id,name:({tiles:'新图块',metatiles:'新元瓦片',prefabs:'新预制件',sprites:'新精灵'})[kind]};if(kind==='tiles')value.pixels=Array(64).fill(0);if(kind==='metatiles')Object.assign(value,{tiles:Array(8).fill(null),layer:0,collision:0,elevation:3,behavior:0});if(kind==='prefabs')Object.assign(value,{width:3,height:3,cells:Array(9).fill(null)});if(kind==='sprites')Object.assign(value,{width:16,height:32,frames:[Array(512).fill(0)],fps:6});bundle[kind].push(value);selected=id;frame=0;selection=null;});}
  function surface(){const v=item();if(!v)return null;if(kind==='tiles')return {pixels:v.frames?.[frame]||v.pixels,width:8,height:8};if(kind==='sprites')return {pixels:v.frames[frame],width:v.width,height:v.height};return null;}
  function point(e){const r=$('canvas').getBoundingClientRect();return [Math.floor((e.clientX-r.left)/r.width*$('canvas').width),Math.floor((e.clientY-r.top)/r.height*$('canvas').height)];}
  function put(x,y,value){const s=surface();if(s&&x>=0&&y>=0&&x<s.width&&y<s.height&&(!selection||x>=selection.x&&y>=selection.y&&x<selection.x+selection.w&&y<selection.y+selection.h))s.pixels[y*s.width+x]=value;}
  function line(a,b,value){const n=Math.max(Math.abs(a[0]-b[0]),Math.abs(a[1]-b[1]));for(let i=0;i<=n;i++)put(Math.round(a[0]+(b[0]-a[0])*i/(n||1)),Math.round(a[1]+(b[1]-a[1])*i/(n||1)),value);}
  $('canvas').oncontextmenu=e=>e.preventDefault();
  $('canvas').onpointerdown=e=>{if(!item()||![0,2].includes(e.button))return;e.preventDefault();stop();$('canvas').focus();const p=point(e),s=surface(),tool=$('tool').value;
   if(!s){change(()=>{if(kind==='metatiles'){const q=Math.floor(p[1]/8)*2+Math.floor(p[0]/8)+Number($('layer').value)*4;item().tiles[q]=e.button===2||$('clear-part').classList.contains('selected')?null:$('source').value?{tile:$('source').value,flip_x:$('part-x').checked,flip_y:$('part-y').checked}:null;}else{const i=Math.floor(p[1]/16)*item().width+Math.floor(p[0]/16);item().cells[i]=e.button===2||$('clear-part').classList.contains('selected')?null:$('source').value||null;}});return;}
   if(tool==='picker'){ink=s.pixels[p[1]*s.width+p[0]]??0;draw();return;}
   if(tool==='fill'){change(()=>fill(s.pixels,s.width,s.height,...p,e.button===2?0:ink,selection));return;}
   if(tool==='select')selection=null;stroke={before:clone(bundle),start:p,last:p,tool,ink:e.button===2||tool==='erase'?0:ink};$('canvas').setPointerCapture(e.pointerId);if(['pencil','erase'].includes(tool))put(...p,stroke.ink);draw();};
  $('canvas').onpointermove=e=>{if(!stroke)return;const p=point(e);if(['pencil','erase'].includes(stroke.tool))line(stroke.last,p,stroke.ink);stroke.last=p;draw();};
  function finish(){if(!stroke)return;const s=stroke;stroke=null;const l=Math.min(s.start[0],s.last[0]),t=Math.min(s.start[1],s.last[1]),r=Math.max(s.start[0],s.last[0]),b=Math.max(s.start[1],s.last[1]);if(s.tool==='line')line(s.start,s.last,s.ink);if(s.tool==='rect')for(let y=t;y<=b;y++)for(let x=l;x<=r;x++)if(x===l||x===r||y===t||y===b)put(x,y,s.ink);if(s.tool==='select'){selection={x:Math.max(0,l),y:Math.max(0,t),w:Math.min($('canvas').width,r+1)-Math.max(0,l),h:Math.min($('canvas').height,b+1)-Math.max(0,t)};if(selection.w<=0||selection.h<=0)selection=null;}if(JSON.stringify(bundle)!==JSON.stringify(s.before)){history.push(s.before);future=[];}draw();}
  $('canvas').onpointerup=finish;$('canvas').onpointercancel=finish;
  $('deselect').onclick=()=>{selection=null;draw();};
  $('copy-card-tiles').onclick=async()=>{try{
   const target=$('native-card-tiles').value,original=bindingSchema?.trainer_card_tile_templates?.[target];
   if(!original)throw Error('原作卡片图块尚未加载');
   stop();bundle=blank('卡片图块 '+target);revision='new';baseline='';history=[];future=[];
   bundle.palette=clone(original.palette);bundle.sprites=[clone(original.sprite)];kind='sprites';selected=bundle.sprites[0].id;frame=0;selection=null;
   draw();await refreshList();message('已复制无损图块表；修改后绑定对应颜色版本和调色板组');
  }catch(e){message(e.message);}};
  $('copy-sticker').onclick=async()=>{try{
   const target=$('native-sticker').value,original=bindingSchema?.trainer_card_sticker_templates?.[target];
   if(!original)throw Error('原作贴纸素材尚未加载');
   stop();bundle=blank('原作贴纸 '+target);revision='new';baseline='';history=[];future=[];
   bundle.palette=clone(original.palette);bundle.sprites=[clone(original.sprite)];kind='sprites';selected=bundle.sprites[0].id;frame=0;selection=null;
   draw();await refreshList();message('已新建未绑定贴纸草稿，可逐像素修改后选择奖励槽位绑定');
  }catch(e){message(e.message);}};
  $('new').onclick=newItem;$('new-bundle').onclick=async()=>{stop();pendingDeletion=false;bundle=blank();revision='new';baseline='';history=[];future=[];selected=null;await refreshList();draw();};$('bundles').onchange=()=>load($('bundles').value).catch(e=>message(e.message));$('kind').onchange=()=>{stop();kind=$('kind').value;selected=null;selection=null;frame=0;draw();};
  $('palette-bank').onchange=()=>change(()=>item().palette_index=Number($('palette-bank').value));
  $('add-palette').onclick=()=>change(()=>{const colors=[...activePalette()];bundle.extra_palettes||=[];bundle.extra_palettes.push(colors);item().palette_index=bundle.extra_palettes.length;});
  $('bundle-name').onchange=()=>change(()=>bundle.name=$('bundle-name').value);$('name').onchange=()=>change(()=>item().name=$('name').value);$('color').onchange=()=>change(()=>activePalette()[ink]=$('color').value);$('zoom').onchange=draw;
  $('undo').onclick=()=>{if(!history.length)return;future.push(clone(bundle));bundle=history.pop();frame=Math.min(frame,(item()?.frames?.length||1)-1);draw();};$('redo').onclick=()=>{if(!future.length)return;history.push(clone(bundle));bundle=future.pop();draw();};
  $('remove-item').onclick=async()=>{const current=item();if(!current)return;stop();
   const refs=kind==='tiles'?[...bundle.metatiles.filter(m=>m.tiles.some(p=>p?.tile===current.id)),...Object.entries(bundle.ui_tile_banks||{}).filter(([,ids])=>ids.includes(current.id)).map(([slot])=>({name:'界面图块 '+slot}))]:kind==='metatiles'?bundle.prefabs.filter(p=>p.cells.includes(current.id)):kind==='prefabs'?[...Object.entries(bundle.battle_backgrounds||{}).filter(([,id])=>id===current.id).map(([terrain])=>({name:'战斗背景 '+terrain})),...Object.entries(bundle.screen_layers||{}).filter(([,ids])=>ids.includes(current.id)).map(([slot])=>({name:'界面图片 '+slot})),...Object.entries(bundle.title_layers||{}).filter(([,ids])=>ids.includes(current.id)).map(([slot])=>({name:'标题图层 '+slot})),...Object.entries(bundle.intro_portraits||{}).filter(([,ids])=>ids.includes(current.id)).map(([slot])=>({name:'开场人物 '+slot}))]:kind==='sprites'?[...Object.entries(bundle.tileset_animations||{}).filter(([,id])=>id===current.id).map(([slot])=>({name:'地图动画 '+slot})),...Object.entries(bundle.ui_icons||{}).filter(([,id])=>id===current.id).map(([slot])=>({name:'界面图标 '+slot})),...Object.entries(bundle.player_sheets||{}).filter(([,id])=>id===current.id).map(([slot])=>({name:'主角动作 '+slot})),...Object.entries(bundle.window_frames||{}).filter(([,id])=>id===current.id).map(([slot])=>({name:'窗口边框 '+slot}))]:[];
   for(const[id,d]of Object.entries(bundle.door_animations||{}))if(kind==='metatiles'&&id===current.id||kind==='prefabs'&&d.frames.includes(current.id))refs.push({name:'门动画 '+id});
   if(refs.length){message('此素材仍被组合使用，请先替换引用：'+refs.map(v=>v.name).join('、'));return;}
   if(current.npc_graphics||current.resource){message('请先取消此精灵的 NPC 注册或游戏图片绑定，再删除素材');return;}
   const candidate=clone(bundle),snapshot=JSON.stringify(bundle);candidate[kind]=candidate[kind].filter(v=>v.id!==current.id);container.inert=true;
   try{const project=await (await storageReady).readProjectDraft({observe:false});await api('validate-asset',{value:candidate,revision,operations:project?.value.operations||[]});
    if(JSON.stringify(bundle)!==snapshot)throw Error('素材草稿已变化，请重新删除');
    change(()=>{bundle=candidate;selected=null;selection=null;frame=0;});message('素材已从草稿删除，可撤销；保存时会检查游戏引用');
   }catch(e){message(e.message);}finally{container.inert=false;}
  };
  $('remove-frame').onclick=()=>{if(!['sprites','tiles'].includes(kind)||!item()?.frames)return;if(!frameCountAllowed(item().frames.length-1))return;if(terrainBound()){message('请先解除地图动画绑定再改变尺寸或帧数');return;}if(uiBound()){message('请先解除界面图标绑定再改变尺寸或帧数');return;}if(!['sprites','tiles'].includes(kind)||!item()?.frames||item().frames.length<=(kind==='tiles'?2:1))return;if(Object.values(bundle.player_sheets||{}).includes(item().id)){message('请先解除主角绑定再删除帧');return;}stop();change(()=>{item().frames.splice(frame,1);frame=Math.min(frame,item().frames.length-1);selection=null;});};
  $('duplicate').onclick=()=>change(()=>{const v=clone(item());v.id=uid(kind.slice(0,-1));v.name+=' 副本';delete v.npc_graphics;delete v.resource;bundle[kind].push(v);selected=v.id;});
  $('clear-part').onclick=()=>$('clear-part').classList.toggle('selected');
  for(const [id,k]of [['layer-type','layer'],['collision','collision'],['elevation','elevation'],['behavior','behavior']])$(id).onchange=()=>change(()=>item()[k]=Number($(id).value));
  function transform(op){const s=surface();if(!s)return;const area=selection||{x:0,y:0,w:s.width,h:s.height};if(op==='rotate'&&area.w!==area.h){message('旋转需要正方形选区');return;}change(()=>{const old=[...s.pixels];for(let y=0;y<area.h;y++)for(let x=0;x<area.w;x++){const sx=op==='x'?area.w-1-x:op==='rotate'?y:x,sy=op==='y'?area.h-1-y:op==='rotate'?area.h-1-x:y;s.pixels[(area.y+y)*s.width+area.x+x]=old[(area.y+sy)*s.width+area.x+sx];}});}
  $('flip-x').onclick=()=>transform('x');$('flip-y').onclick=()=>transform('y');$('rotate').onclick=()=>transform('rotate');
  $('copy').onclick=()=>{const s=surface();if(!s)return;const a=selection||{x:0,y:0,w:s.width,h:s.height};clipboard={width:a.w,height:a.h,pixels:Array.from({length:a.w*a.h},(_,i)=>s.pixels[(a.y+Math.floor(i/a.w))*s.width+a.x+i%a.w])};message('选区已复制');};$('paste').onclick=()=>{if(!clipboard||!surface())return;change(()=>clipboard.pixels.forEach((c,i)=>put((selection?.x||0)+i%clipboard.width,(selection?.y||0)+Math.floor(i/clipboard.width),c)));};
  $('to-prefab').onclick=async()=>{try{if(kind!=='sprites'||!item())return;const id=uid('prefab'),snapshot=JSON.stringify(bundle);const result=await api('content-preview',{plan:{operations:[{tool:'assets.sprite-to-prefab',target:bundle.id,args_json:JSON.stringify({sprite:item().id,frame,prefab:id,...($('prefab-ground').value?{ground:$('prefab-ground').value}:{})})}]},context:{drafts:[{table:'assets',id:bundle.id,value:clone(bundle),revision}]}});if(JSON.stringify(bundle)!==snapshot)throw Error('素材已改变，请重新转换当前帧');const value=result.drafts.find(d=>d.table==='assets'&&d.id===bundle.id).value;change(()=>{bundle=value;kind='prefabs';selected=id;selection=null;});message('已转为地图预制件；右侧和底部透明补齐到16像素。放置前请设置各块碰撞及遮挡；已选地面会保留在底层；未选时可继续手工补充。');}catch(e){message(e.message);}};
  const screenSlots={battle_textbox:[15, 10, '战斗对话框背景'],evolution_bg:[15, 10, '进化背景'],storage_bg:[15,10,'存储背景'],storage_pattern:[2,2,'存储滚动纹理'],storage_panel:[4,1,'存储信息面板'],bag_bg:[15,10,'背包背景'],bag_sprite:[4,4,'背包图片'],item_pc_bg:[15,10,'物品 PC 背景'],berry_pouch_bg:[15,10,'树果袋背景'],berry_pouch_sprite:[4,4,'树果袋图片']};
  Object.assign(screenSlots,{"credits_circle":[10,10,"片尾 · 完整光环"],"credits_the_end": [15, 10, "片尾 · the_end"], "credits_copyright": [15, 10, "片尾 · copyright"], "credits_ground_city": [4, 16, "片尾 · 城市地面（8 帧）"], "credits_ground_dirt": [4, 16, "片尾 · 泥土地面（8 帧）"], "credits_ground_grass": [4, 16, "片尾 · 草地地面（8 帧）"], "credits_scene_white_circle": [4, 8, "片尾 · 光环旧图块表（兼容）"], "credits_scene_pokeball": [8, 8, "片尾 · scene_pokeball"], "credits_scene_charizard_1": [5, 5, "片尾 · scene_charizard_1"], "credits_scene_charizard_2": [6, 7, "片尾 · scene_charizard_2"], "credits_scene_blastoise_1": [5, 5, "片尾 · scene_blastoise_1"], "credits_scene_blastoise_2": [5, 6, "片尾 · scene_blastoise_2"], "credits_scene_venusaur_1": [5, 5, "片尾 · scene_venusaur_1"], "credits_scene_venusaur_2": [6, 5, "片尾 · scene_venusaur_2"], "credits_scene_pikachu_1": [5, 5, "片尾 · scene_pikachu_1"], "credits_scene_pikachu_2": [6, 6, "片尾 · scene_pikachu_2"], "credits_scene_player_male": [4, 24, "片尾 · scene_player_male"], "credits_scene_player_female": [4, 24, "片尾 · scene_player_female"], "credits_scene_rival": [4, 24, "片尾 · scene_rival"]});
  for(const [slot,spec] of Object.entries(screenSlots))if(slot.startsWith('credits_'))$('title-slot').add(new Option(spec[2],'screen:'+slot));
  screenSlots['move_bg_0']=[15,7,"招式背景 · BG_NONE"];
  $('title-slot').add(new Option("招式背景 · BG_NONE",'screen:move_bg_0'));
  screenSlots['move_bg_1']=[15,7,"招式背景 · BG_DARK"];
  $('title-slot').add(new Option("招式背景 · BG_DARK",'screen:move_bg_1'));
  screenSlots['move_bg_2']=[15,7,"招式背景 · BG_GHOST"];
  $('title-slot').add(new Option("招式背景 · BG_GHOST",'screen:move_bg_2'));
  screenSlots['move_bg_3']=[15,7,"招式背景 · BG_PSYCHIC"];
  $('title-slot').add(new Option("招式背景 · BG_PSYCHIC",'screen:move_bg_3'));
  screenSlots['move_bg_4']=[15,7,"招式背景 · BG_IMPACT_OPPONENT"];
  $('title-slot').add(new Option("招式背景 · BG_IMPACT_OPPONENT",'screen:move_bg_4'));
  screenSlots['move_bg_5']=[15,7,"招式背景 · BG_IMPACT_PLAYER"];
  $('title-slot').add(new Option("招式背景 · BG_IMPACT_PLAYER",'screen:move_bg_5'));
  screenSlots['move_bg_6']=[15,7,"招式背景 · BG_IMPACT_CONTESTS"];
  $('title-slot').add(new Option("招式背景 · BG_IMPACT_CONTESTS",'screen:move_bg_6'));
  screenSlots['move_bg_7']=[15,7,"招式背景 · BG_DRILL"];
  $('title-slot').add(new Option("招式背景 · BG_DRILL",'screen:move_bg_7'));
  screenSlots['move_bg_8']=[15,7,"招式背景 · BG_DRILL_CONTESTS"];
  $('title-slot').add(new Option("招式背景 · BG_DRILL_CONTESTS",'screen:move_bg_8'));
  screenSlots['move_bg_9']=[15,7,"招式背景 · BG_HIGHSPEED_OPPONENT"];
  $('title-slot').add(new Option("招式背景 · BG_HIGHSPEED_OPPONENT",'screen:move_bg_9'));
  screenSlots['move_bg_10']=[15,7,"招式背景 · BG_HIGHSPEED_PLAYER"];
  $('title-slot').add(new Option("招式背景 · BG_HIGHSPEED_PLAYER",'screen:move_bg_10'));
  screenSlots['move_bg_11']=[15,7,"招式背景 · BG_THUNDER"];
  $('title-slot').add(new Option("招式背景 · BG_THUNDER",'screen:move_bg_11'));
  screenSlots['move_bg_12']=[15,7,"招式背景 · BG_GUILLOTINE_OPPONENT"];
  $('title-slot').add(new Option("招式背景 · BG_GUILLOTINE_OPPONENT",'screen:move_bg_12'));
  screenSlots['move_bg_13']=[15,7,"招式背景 · BG_GUILLOTINE_PLAYER"];
  $('title-slot').add(new Option("招式背景 · BG_GUILLOTINE_PLAYER",'screen:move_bg_13'));
  screenSlots['move_bg_14']=[15,7,"招式背景 · BG_GUILLOTINE_CONTESTS"];
  $('title-slot').add(new Option("招式背景 · BG_GUILLOTINE_CONTESTS",'screen:move_bg_14'));
  screenSlots['move_bg_15']=[15,7,"招式背景 · BG_ICE"];
  $('title-slot').add(new Option("招式背景 · BG_ICE",'screen:move_bg_15'));
  screenSlots['move_bg_16']=[15,7,"招式背景 · BG_COSMIC"];
  $('title-slot').add(new Option("招式背景 · BG_COSMIC",'screen:move_bg_16'));
  screenSlots['move_bg_17']=[15,7,"招式背景 · BG_IN_AIR"];
  $('title-slot').add(new Option("招式背景 · BG_IN_AIR",'screen:move_bg_17'));
  screenSlots['move_bg_18']=[15,7,"招式背景 · BG_SKY"];
  $('title-slot').add(new Option("招式背景 · BG_SKY",'screen:move_bg_18'));
  screenSlots['move_bg_19']=[15,7,"招式背景 · BG_SKY_CONTESTS"];
  $('title-slot').add(new Option("招式背景 · BG_SKY_CONTESTS",'screen:move_bg_19'));
  screenSlots['move_bg_20']=[15,7,"招式背景 · BG_AURORA"];
  $('title-slot').add(new Option("招式背景 · BG_AURORA",'screen:move_bg_20'));
  screenSlots['move_bg_21']=[15,7,"招式背景 · BG_FISSURE"];
  $('title-slot').add(new Option("招式背景 · BG_FISSURE",'screen:move_bg_21'));
  screenSlots['move_bg_22']=[15,7,"招式背景 · BG_BUG_OPPONENT"];
  $('title-slot').add(new Option("招式背景 · BG_BUG_OPPONENT",'screen:move_bg_22'));
  screenSlots['move_bg_23']=[15,7,"招式背景 · BG_BUG_PLAYER"];
  $('title-slot').add(new Option("招式背景 · BG_BUG_PLAYER",'screen:move_bg_23'));
  screenSlots['move_bg_24']=[15,7,"招式背景 · BG_SOLAR_BEAM_OPPONENT"];
  $('title-slot').add(new Option("招式背景 · BG_SOLAR_BEAM_OPPONENT",'screen:move_bg_24'));
  screenSlots['move_bg_25']=[15,7,"招式背景 · BG_SOLAR_BEAM_PLAYER"];
  $('title-slot').add(new Option("招式背景 · BG_SOLAR_BEAM_PLAYER",'screen:move_bg_25'));
  screenSlots['move_bg_26']=[15,7,"招式背景 · BG_SOLAR_BEAM_CONTESTS"];
  $('title-slot').add(new Option("招式背景 · BG_SOLAR_BEAM_CONTESTS",'screen:move_bg_26'));
  for(const [name,label] of [['orange','橙色'],['harbor','港口'],['glitter','闪光'],['mech','机械'],['wood','木纹'],['wave','波浪'],['bead','珠子'],['shadow','阴影'],['tropic','热带'],['dream','梦幻'],['fab','华丽'],['retro','复古']]){const slot='mail_'+name;screenSlots[slot]=[15,10,'信纸 · '+label];$('title-slot').add(new Option('信纸 · '+label,'screen:'+slot));}
  for(const [name,label] of [['forest','森林'],['city','城市'],['desert','沙漠'],['savanna','草原'],['crag','岩山'],['volcano','火山'],['snow','雪地'],['cave','洞穴'],['beach','海滩'],['seafloor','海底'],['river','河流'],['sky','天空'],['stars','星空'],['pokecenter','宝可梦中心'],['tiles','瓷砖'],['simple','简约']]){const slot='storage_wallpaper_'+name;screenSlots[slot]=[10,9,'存储壁纸 · '+label];$('title-slot').add(new Option('存储壁纸 · '+label,'screen:'+slot));}
  $('register-npc').onclick=()=>{const v=item(),id=$('npc-id').value.trim();if(!/^OBJ_EVENT_GFX_[A-Z][A-Z0-9_]{0,95}$/.test(id)){message('填写 OBJ_EVENT_GFX_ 开头的大写外观标识');return;}if(!npcSize(v)||![1,3,9].includes(v.frames.length)){message('NPC 宽高需要 8–128 像素，1 个静帧、3 个朝向静帧或 9 个行走帧');return;}if(bundle.sprites.some(s=>s!==v&&s.npc_graphics===id)){message('本素材集中已有此 NPC 外观标识');return;}change(()=>{v.npc_graphics=id;delete v.resource;});message('已加入外观注册草稿，保存素材后可绑定 NPC');};
  $('unregister-npc').onclick=()=>change(()=>delete item().npc_graphics);
  function resourceOptions(){const k=$('resource-kind').value,names=k==='trainer_card_tiles'?bindingSchema?.trainer_card_tile_targets:k==='trainer_card_sticker'?bindingSchema?.trainer_card_sticker_targets:k==='item_icon'?bindingSchema?.items:k==='trainer_pic'?bindingSchema?.trainer_pics:bindingSchema?.species;$('resource-targets').replaceChildren(...(names||[]).map(n=>new Option(n,n)));}
  $('resource-kind').onchange=resourceOptions;
  $('register-resource').onclick=()=>{const v=item(),kind=$('resource-kind').value,target=$('resource-target').value.trim(),spec={battle_front:[64,64,[1]],battle_back:[64,64,[1]],species_icon:[32,32,[1,2]],item_icon:[24,24,[1]],trainer_pic:[64,64,[1]],trainer_card_sticker:[16,16,[1]],trainer_card_tiles:[128,96,[1]]}[kind];if(kind==='trainer_card_tiles'&&!bindingSchema?.trainer_card_tile_targets?.includes(target)){message('选择卡片颜色版本及调色板组');return;}if(kind==='trainer_card_sticker'&&!/^(HOF|EGG|LINK_WIN)_[1-4]$/.test(target)){message('选择贴纸类型及等级：HOF / EGG / LINK_WIN，1–4');return;}if(!/^[A-Z][A-Z0-9_]{0,127}$/.test(target)){message('填写大写目标标识');return;}if(v.width!==spec[0]||v.height!==spec[1]||!spec[2].includes(v.frames.length)){message(`此用途需要 ${spec[0]}×${spec[1]}，帧数 ${spec[2].join(' 或 ')}`);return;}if(bundle.sprites.some(s=>s!==v&&s.resource?.kind===kind&&s.resource?.target===target)){message('本素材集中已绑定此图片');return;}change(()=>{v.resource={kind,target};delete v.npc_graphics;});message('已加入图片绑定草稿，保存并构建后生效');};
  $('unregister-resource').onclick=()=>change(()=>delete item().resource);
  function titleConfig(){const value=$('title-slot').value;if(value.startsWith('screen:')){const slot=value.slice(7),[width,height,label]=screenSlots[slot];return {slot,width,height,label,field:'screen_layers',source:'screen_layer',tool:'assets.copy-screen'};}const intro=value.startsWith('intro:');return {slot:intro?value.slice(6):value,field:intro?'intro_portraits':'title_layers',source:intro?'intro_portrait':'title_layer',width:intro?4:16,height:intro?6:10,tool:intro?'assets.copy-intro-portrait':'assets.copy-title',label:intro?'开场人物':'标题'};}
  function drawTitle(){
   const config=titleConfig(),{slot,field}=config,stack=bundle[field]?.[slot]||[],candidate=item();
   $('copy-title').textContent='复制'+config.label+'原图';$('unbind-title').textContent='恢复所选'+config.label+'原图';$('title-hint').textContent=`${config.width*16}×${config.height*16} · 从下到上组合`+(field==='title_layers'?'，游戏显示左侧 240 像素':field==='screen_layers'?'，保持原界面位置与透明区域':'，保持原开场人物位置与动画');
   const copied=bundle.source_resource?.[config.source]===slot?(bundle.source_resource.prefab_layers||['title_layer']):[];
   const valid=id=>bundle.prefabs.some(p=>p.id===id&&p.width===config.width&&p.height===config.height);
   $('title-add').disabled=kind!=='prefabs'||!candidate||!valid(candidate.id)||stack.includes(candidate.id)||stack.length>=13;
   $('title-original-stack').disabled=!copied.length||!copied.every(valid);
   $('unbind-title').disabled=!stack.length;
   const list=$('title-stack');list.replaceChildren();
   stack.forEach((id,index)=>{const li=document.createElement('li'),name=document.createElement('span');name.textContent=bundle.prefabs.find(p=>p.id===id)?.name||id;li.append(name);
    for(const [label,delta] of [['下移',-1],['上移',1],['移除',0]]){const button=document.createElement('button');button.textContent=label;button.disabled=delta!==0&&(index+delta<0||index+delta>=stack.length);button.onclick=()=>change(()=>{const values=bundle[field][slot];if(delta)[values[index],values[index+delta]]=[values[index+delta],values[index]];else{values.splice(index,1);if(!values.length)delete bundle[field][slot];}});li.append(button);}list.append(li);
   });
   const c=$('title-preview');c.width=config.width*16;c.height=config.height*16;c.style.width=(config.width===4?'128px':'100%');const ctx=c.getContext('2d');
   for(const id of stack.length?stack:copied){const p=bundle.prefabs.find(p=>p.id===id);if(p)ctx.drawImage(canvasImage(bundle,raster(bundle,'prefabs',p)),0,0);}
  }
  $('title-slot').onchange=draw;
  $('copy-title').onclick=async()=>{try{stop();dirty();const snapshot=JSON.stringify(bundle),config=titleConfig(),slot=config.slot,id=uid(config.field+'_'+slot);const result=await api('content-preview',{plan:{operations:[{tool:config.tool,target:id,args_json:JSON.stringify({slot})}]}});if(JSON.stringify(bundle)!==snapshot)throw Error('素材已改变，请重新复制');bundle=result.drafts[0].value;revision='new';baseline='';pendingDeletion=false;history=[];future=[];kind='prefabs';selected=bundle.prefabs[0].id;frame=0;selection=null;await refreshList();draw();message('已复制原图；选择完整组合绑定后保存。');}catch(e){message(e.message);}};
  $('title-add').onclick=()=>{if($('title-add').disabled)return;const {slot,field}=titleConfig();change(()=>{bundle[field]??={};(bundle[field][slot]??=[]).push(item().id);});};
  $('title-original-stack').onclick=()=>{if($('title-original-stack').disabled)return;const {slot,field}=titleConfig();change(()=>{bundle[field]??={};bundle[field][slot]=[...(bundle.source_resource.prefab_layers||['title_layer'])];});};
  $('unbind-title').onclick=()=>{const {slot,field}=titleConfig();change(()=>{delete (bundle[field]||{})[slot];});};
  const windowSlots={standard:['地图名 / 保存信息',24,24],dialogue:['普通对话框',48,24],signpost:['告示牌',40,32],...Object.fromEntries(Array.from({length:10},(_,i)=>['user_'+(i+1),['用户窗口 '+(i+1),24,24]]))};
  $('window-slot').replaceChildren(...Object.entries(windowSlots).map(([id,[label,w,h]])=>new Option(label+' · '+w+'×'+h,id)));
  $('window-slot').value='dialogue';
  $('window-slot').onchange=draw;
  $('copy-window').onclick=async()=>{try{stop();dirty();const snapshot=JSON.stringify(bundle),slot=$('window-slot').value,id=uid('window_'+slot);const result=await api('content-preview',{plan:{operations:[{tool:'assets.copy-window',target:id,args_json:JSON.stringify({slot})}]}});if(JSON.stringify(bundle)!==snapshot)throw Error('素材已改变，请重新复制');bundle=result.drafts[0].value;revision='new';baseline='';pendingDeletion=false;history=[];future=[];kind='sprites';selected=slot;frame=0;selection=null;await refreshList();draw();message('已复制窗口原图；精修后可绑定。原素材草稿仍保留。');}catch(e){message(e.message);}};
  $('bind-window').onclick=()=>{if($('bind-window').disabled)return;change(()=>{bundle.window_frames??={};bundle.window_frames[$('window-slot').value]=item().id;});};
  $('unbind-window').onclick=()=>change(()=>{delete (bundle.window_frames||{})[$('window-slot').value];});
  function drawDoor(){
   const target=$('door-target'),prior=target.value,metas=bundle.metatiles.filter(m=>m.behavior===105);target.replaceChildren(...metas.map(m=>new Option(m.name,m.id)));if(metas.some(m=>m.id===prior))target.value=prior;
   $('door').hidden=!metas.length&&!Object.keys(bundle.door_animations||{}).length;if(metas.length)$('door').parentElement.prepend($('door'));
   const binding=bundle.door_animations?.[target.value],frames=bundle.prefabs.filter(p=>p.width===1&&[1,2].includes(p.height)&&!p.cells.includes(null));
   for(let i=0;i<3;i++){$('door-frame-'+i).replaceChildren(...frames.map(p=>new Option(p.name,p.id)));if(binding)$('door-frame-'+i).value=binding.frames[i];}
   $('door-sliding').checked=binding?.sliding||false;$('door-bind').disabled=!metas.length||!frames.length;$('door-unbind').disabled=!binding;
   $('door-status').textContent=binding?'此门已绑定三个开合帧；修改帧对应的图块可精修。':'此门尚未绑定开合动画';$('door-edit').replaceChildren();
   const preview=$('door-preview'),ctx=preview.getContext('2d');preview.width=48;preview.height=binding?(bundle.prefabs.find(p=>p.id===binding.frames[0])?.height||1)*16:16;
   if(binding)binding.frames.forEach((id,i)=>{const prefab=bundle.prefabs.find(p=>p.id===id);if(!prefab)return;ctx.drawImage(canvasImage(bundle,raster(bundle,'prefabs',prefab)),i*16,0);const b=document.createElement('button');b.textContent='编辑开门帧'+(i+1);b.onclick=()=>{stop();kind='prefabs';selected=id;selection=null;draw();};$('door-edit').append(b);});
  }
  $('door-target').onchange=drawDoor;
  $('door-bind').onclick=async()=>{try{const snapshot=JSON.stringify(bundle),result=await api('content-preview',{plan:{operations:[{tool:'assets.bind-door',target:bundle.id,args_json:JSON.stringify({metatile:$('door-target').value,frames:[0,1,2].map(i=>$('door-frame-'+i).value),sliding:$('door-sliding').checked})}]},context:{drafts:[{table:'assets',id:bundle.id,value:clone(bundle),revision}]}});if(JSON.stringify(bundle)!==snapshot)throw Error('素材已改变，请重新绑定');change(()=>{bundle=result.drafts.find(d=>d.table==='assets'&&d.id===bundle.id).value;});}catch(e){message(e.message);}};
  $('door-unbind').onclick=()=>change(()=>{delete(bundle.door_animations||{})[$('door-target').value];});
  function frameCountAllowed(n){const v=item();if(n<1||n>64)return false;
   if(v.npc_graphics&&![1,3,9].includes(n)){message('已注册 NPC 需要 1、3 或 9 帧。请先取消外观注册，再调整帧数并重新注册。');return false;}
   if(v.resource&&!(v.resource.kind==='species_icon'?[1,2]:[1]).includes(n)){message('此图片绑定不支持目标帧数。请先取消图片绑定，再调整帧数。');return false;}return true;
  }
  function terrainBound(){return kind==='sprites'&&item()&&Object.values(bundle.tileset_animations||{}).includes(item().id);}
  $('terrain-animation-slot').onchange=draw;
  $('copy-terrain-animation').onclick=async()=>{try{stop();dirty();const snapshot=JSON.stringify(bundle),slot=$('terrain-animation-slot').value,id=uid('map_animation');const result=await api('content-preview',{plan:{operations:[{tool:'assets.copy-tileset-animation',target:id,args_json:JSON.stringify({slot})}]}});if(JSON.stringify(bundle)!==snapshot)throw Error('素材已改变，请重新复制');bundle=result.drafts[0].value;revision='new';baseline='';pendingDeletion=false;history=[];future=[];kind='sprites';selected='animation';frame=0;selection=null;await refreshList();draw();message('已复制全部原生动画帧；精修后绑定。配色仅预览，游戏保持地图调色板。原素材草稿仍保留。');}catch(e){message(e.message);}};
  $('bind-terrain-animation').onclick=()=>{if($('bind-terrain-animation').disabled)return;change(()=>{bundle.tileset_animations??={};bundle.tileset_animations[$('terrain-animation-slot').value]=item().id;});};
  $('unbind-terrain-animation').onclick=()=>change(()=>{delete (bundle.tileset_animations||{})[$('terrain-animation-slot').value];});
  $('tile-animation-enable').onclick=()=>{if(kind!=='tiles'||!item()||item().frames)return;if(Object.values(bundle.ui_tile_banks||{}).some(ids=>ids.includes(item().id))){message('请先解除界面图块绑定；自制动画用于地图');return;}stop();change(()=>{item().frames=[[...item().pixels],[...item().pixels]];item().period=8;item().phase=0;frame=0;});};
  $('tile-animation-disable').onclick=()=>{if(kind!=='tiles'||!item()?.frames)return;stop();change(()=>{item().pixels=[...item().frames[frame]];delete item().frames;delete item().period;delete item().phase;frame=0;});};
  for(const [id,field]of [['tile-period','period'],['tile-phase','phase']])$(id).onchange=()=>{if(kind!=='tiles'||!item()?.frames)return;const n=Number($(id).value),t=item();if(!Number.isInteger(n)||$(id).value===''||field==='period'&&(n<1||n>3600||n*t.frames.length>65535)||field==='phase'&&(n<0||n>=(t.period||8))){message('动画时序超出允许范围');draw();return;}stop();change(()=>{t[field]=n;if(field==='period')t.phase=Math.min(t.phase||0,n-1);});};
  $('player-slot').onchange=draw;
  $('copy-player').onclick=async()=>{try{stop();dirty();const snapshot=JSON.stringify(bundle),slot=$('player-slot').value,id=uid('player_'+slot);const result=await api('content-preview',{plan:{operations:[{tool:'assets.copy-player',target:id,args_json:JSON.stringify({slot})}]}});if(JSON.stringify(bundle)!==snapshot)throw Error('素材已改变，请重新复制');bundle=result.drafts[0].value;revision='new';baseline='';pendingDeletion=false;history=[];future=[];kind='sprites';selected=slot;frame=0;selection=null;await refreshList();draw();message('已复制原图；修改后可绑定主角动作。原素材草稿仍保留。');}catch(e){message(e.message);}};
  $('ui-tiles-slot').onchange=()=>draw();
  $('ui-layout').onchange=()=>drawUiTiles();
  $('ui-layout-restore').onclick=()=>{const slot=$('ui-tiles-slot').value,name=$('ui-layout').value;if(bundle.ui_tilemaps?.[slot]?.[name])change(()=>delete bundle.ui_tilemaps[slot][name]);};
  let layoutStroke=null;
  const layoutCanvas=$('ui-tiles-preview');layoutCanvas.style.touchAction='none';
  function layoutPoint(e){const r=layoutCanvas.getBoundingClientRect(),cols=layoutCanvas.width/8,rows=layoutCanvas.height/8;return [Math.max(0,Math.min(cols-1,Math.floor((e.clientX-r.left)*cols/r.width))),Math.max(0,Math.min(rows-1,Math.floor((e.clientY-r.top)*rows/r.height)))];}
  function paintLayoutTo(point){
   if(!layoutStroke||layoutStroke.bundle!==bundle.id)return;
   const {slot,name,entry,last}=layoutStroke,n=Math.max(Math.abs(point[0]-last[0]),Math.abs(point[1]-last[1]));
   for(let i=0;i<=n;i++){const x=Math.round(last[0]+(point[0]-last[0])*i/(n||1)),y=Math.round(last[1]+(point[1]-last[1])*i/(n||1));bundle.ui_tilemaps[slot][name][y*uiLayoutWidth(slot)+x]=entry;}
   layoutStroke.last=point;drawUiTiles();
  }
  function finishLayout(e){
   if(!layoutStroke||e.pointerId!==layoutStroke.pointer)return;
   const state=layoutStroke;layoutStroke=null;
   if(layoutCanvas.hasPointerCapture(e.pointerId))layoutCanvas.releasePointerCapture(e.pointerId);
   if(state.bundle!==bundle.id)return;
   if(JSON.stringify(state.before)!==JSON.stringify(bundle)){history.push(state.before);if(history.length>80)history.shift();future=[];}
   draw();
  }
  layoutCanvas.onpointermove=e=>{if(layoutStroke&&e.pointerId===layoutStroke.pointer)paintLayoutTo(layoutPoint(e));};
  layoutCanvas.onpointerup=finishLayout;layoutCanvas.onpointercancel=finishLayout;layoutCanvas.onlostpointercapture=finishLayout;
  layoutCanvas.onpointerdown=e=>{
   if(e.button!==0||layoutStroke)return;e.preventDefault();

   const source=bundle.source_resource,slot=source?.ui_tiles,name=$('ui-layout').value,native=source?.ui_layouts?.[name],entries=bundle.ui_tilemaps?.[slot]?.[name]||native;if(!entries)return;
   const r=e.currentTarget.getBoundingClientRect(),cols=layoutCanvas.width/8,rows=layoutCanvas.height/8,x=Math.floor((e.clientX-r.left)*cols/r.width),y=Math.floor((e.clientY-r.top)*rows/r.height);if(x<0||x>=cols||y<0||y>=rows)return;
   const ids=bundle.ui_tile_banks?.[slot]||source.tile_order;
   if($('ui-layout-tool').value==='paint'){
    const index=kind==='tiles'?ids.indexOf(selected):-1;if(index<0){message('请先选择原生编号中的图块');return;}
    const entry=index|(paletteIndex()<<12)|($('ui-layout-x').checked?1024:0)|($('ui-layout-y').checked?2048:0);
    layoutStroke={bundle:bundle.id,before:clone(bundle),slot,name,entry,last:[x,y],pointer:e.pointerId};
    bundle.ui_tilemaps??={};bundle.ui_tilemaps[slot]??={};bundle.ui_tilemaps[slot][name]??=[...native];
    layoutCanvas.setPointerCapture(e.pointerId);paintLayoutTo([x,y]);return;
   }
   const entry=entries[y*uiLayoutWidth(slot)+x],id=ids[entry&1023];if(!bundle.tiles.some(t=>t.id===id))return;
   stop();kind='tiles';selected=id;selection=null;frame=0;$('ui-layout-x').checked=!!(entry&1024);$('ui-layout-y').checked=!!(entry&2048);change(()=>{item().palette_index=entry>>>12;});
  };

  $('copy-ui-tiles').onclick=async()=>{try{stop();dirty();const snapshot=JSON.stringify(bundle),slot=$('ui-tiles-slot').value,id=uid('ui_tiles_'+slot);const result=await api('content-preview',{plan:{operations:[{tool:'assets.copy-ui-tiles',target:id,args_json:JSON.stringify({slot})}]}});if(JSON.stringify(bundle)!==snapshot)throw Error('素材已改变，请重新复制');bundle=result.drafts[0].value;revision='new';baseline='';pendingDeletion=false;history=[];future=[];kind='tiles';selected=bundle.tiles[0].id;frame=0;selection=null;await refreshList();draw();message('已复制原图；修改后可绑定界面图块。原素材草稿仍保留。');}catch(e){message(e.message);}};
  $('bind-ui-tiles').onclick=()=>{if($('bind-ui-tiles').disabled)return;change(()=>{bundle.ui_tile_banks??={};bundle.ui_tile_banks[$('ui-tiles-slot').value]=[...bundle.source_resource.tile_order];});};
  $('unbind-ui-tiles').onclick=()=>change(()=>{delete (bundle.ui_tile_banks||{})[$('ui-tiles-slot').value];});
  $('ui-slot').replaceChildren(...Object.entries(uiSlots).map(([id,v])=>new Option(v[0]+' · '+v[3]+(id.startsWith('field_streaks_')?' 块':' 帧'),id)));
  $('ui-slot').onchange=()=>draw();
  $('copy-ui').onclick=async()=>{try{stop();dirty();const snapshot=JSON.stringify(bundle),slot=$('ui-slot').value,id=uid('ui_'+slot);const result=await api('content-preview',{plan:{operations:[{tool:'assets.copy-ui-icons',target:id,args_json:JSON.stringify({slot})}]}});if(JSON.stringify(bundle)!==snapshot)throw Error('素材已改变，请重新复制');bundle=result.drafts[0].value;revision='new';baseline='';pendingDeletion=false;history=[];future=[];kind='sprites';selected=slot;frame=0;selection=null;await refreshList();draw();message('已复制原图；修改后可绑定界面图标。原素材草稿仍保留。');}catch(e){message(e.message);}};
  $('bind-ui').onclick=()=>{if($('bind-ui').disabled)return;change(()=>{bundle.ui_icons??={};bundle.ui_icons[$('ui-slot').value]=item().id;});};
  $('unbind-ui').onclick=()=>change(()=>{delete (bundle.ui_icons||{})[$('ui-slot').value];});
  $('bind-player').onclick=()=>{if($('bind-player').disabled)return;change(()=>{bundle.player_sheets??={};bundle.player_sheets[$('player-slot').value]=item().id;});};
  $('unbind-player').onclick=()=>change(()=>{delete (bundle.player_sheets||{})[$('player-slot').value];});
  $('battle-terrain').replaceChildren(...'grass long_grass sand underwater water pond mountain cave building plain link gym leader indoor_2 indoor_1 lorelei bruno agatha lance champion'.split(' ').map(k=>new Option(k,k)));
  $('battle-terrain').onchange=()=>draw();
  $('bind-battle').onclick=()=>{if(kind!=='prefabs'||!item())return;change(()=>{bundle.battle_backgrounds??={};bundle.battle_backgrounds[$('battle-terrain').value]=item().id;});message('背景绑定已进入草稿；保存时校验完整性，构建后生效。');};
  $('unbind-battle').onclick=()=>{change(()=>{delete (bundle.battle_backgrounds||{})[$('battle-terrain').value];});};
  $('resize').onclick=()=>{if(terrainBound()){message('请先解除地图动画绑定再改变尺寸或帧数');return;}if(uiBound()){message('请先解除界面图标绑定再改变尺寸或帧数');return;}const v=item(),w=Number($('width').value),h=Number($('height').value),max=kind==='prefabs'?32:128;if(kind==='prefabs'&&Object.entries(bundle.screen_layers||{}).some(([slot,ids])=>ids.includes(v.id)&&(w!==screenSlots[slot][0]||h!==screenSlots[slot][1]))){message('请先解除界面图片绑定再改变尺寸');return;}if(kind==='prefabs'&&Object.values(bundle.intro_portraits||{}).some(ids=>ids.includes(v.id))&&(w!==4||h!==6)){message('请先解除开场人物绑定再改变尺寸');return;}if(kind==='prefabs'&&Object.values(bundle.title_layers||{}).some(ids=>ids.includes(v.id))&&(w!==16||h!==10)){message('请先解除标题绑定再改变尺寸');return;}if(kind==='sprites'&&Object.values(bundle.window_frames||{}).includes(v.id)&&(w!==v.width||h!==v.height)){message('请先解除窗口绑定再改变尺寸');return;}if(kind==='sprites'&&Object.values(bundle.player_sheets||{}).includes(v.id)&&(w!==16||h!==32)){message('请先解除主角绑定再改变尺寸');return;}if(kind==='prefabs'&&Object.values(bundle.battle_backgrounds||{}).includes(v.id)&&(w!==15||h!==10)){message('此预制件已绑定战斗背景，请先解除绑定再改变尺寸');return;}if(!Number.isInteger(w)||!Number.isInteger(h)||w<(kind==='sprites'?8:1)||h<(kind==='sprites'?8:1)||w>max||h>max){message('尺寸超出允许范围');return;}change(()=>{const resize=(old,fill)=>Array.from({length:w*h},(_,i)=>i%w<v.width&&Math.floor(i/w)<v.height?old[Math.floor(i/w)*v.width+i%w]:fill);if(kind==='prefabs')v.cells=resize(v.cells,null);else v.frames=v.frames.map(f=>resize(f,0));v.width=w;v.height=h;selection=null;});};
  for(const [id,delta] of [['frame-prev',-1],['frame-next',1]])$(id).onclick=()=>{stop();const next=frame+delta;if(!['sprites','tiles'].includes(kind)||!item()?.frames||next<0||next>=item().frames.length)return;change(()=>{const frames=item().frames;[frames[frame],frames[next]]=[frames[next],frames[frame]];frame=next;});};
  $('frame').onchange=()=>{frame=Number($('frame').value);draw();};$('add-frame').onclick=()=>{if(!frameCountAllowed(item().frames.length+1))return;if(terrainBound()){message('请先解除地图动画绑定再改变尺寸或帧数');return;}if(uiBound()){message('请先解除界面图标绑定再改变尺寸或帧数');return;}if(Object.values(bundle.window_frames||{}).includes(item().id)){message('请先解除窗口绑定再改变帧数');return;}if(Object.values(bundle.player_sheets||{}).includes(item().id)){message('请先解除主角绑定再增加帧');return;}change(()=>{if(item().frames.length>=64||kind==='tiles'&&(item().frames.length+1)*(item().period||8)>65535)return;item().frames.push([...item().frames[frame]]);frame=item().frames.length-1;});};$('ow').onclick=()=>{if(!frameCountAllowed(9))return;if(terrainBound()){message('请先解除地图动画绑定再改变尺寸或帧数');return;}if(uiBound()){message('请先解除界面图标绑定再改变尺寸或帧数');return;}if(Object.values(bundle.window_frames||{}).includes(item().id)){message('请先解除窗口绑定再改变帧数');return;}if(Object.values(bundle.player_sheets||{}).includes(item().id)){message('请先解除主角绑定再改变帧数');return;}change(()=>{while(item().frames.length<9)item().frames.push([...item().frames[0]]);});};$('fps').onchange=()=>change(()=>item().fps=Number($('fps').value));$('animate').onclick=()=>{if(animation){stop();return;}if(kind==='tiles'){let counter=0;animation=setInterval(()=>{counter=(counter+1)%((item().period||8)*item().frames.length);if(counter%(item().period||8)===(item().phase||0)){frame=Math.floor(counter/(item().period||8))%item().frames.length;draw();}},1000/60);}else animation=setInterval(()=>{if($('preview-mode').value==='frames')frame=(frame+1)%item().frames.length;else owTick++;draw();},1000/(item().fps||6));$('animate').setAttribute('aria-pressed','true');};
  $('onion').onchange=draw;
  for(const id of ['preview-mode','preview-action'])$(id).onchange=()=>{stop();owTick=0;draw();};
  $('preview-step').onclick=()=>{stop();owTick++;draw();};
  function rebaseSaved(records,values){if(!bundle)return;const sent=values.find(d=>d.table==='assets'&&d.id===bundle.id),saved=sent&&records.find(d=>d.table==='assets'&&d.id===sent.id);if(saved&&revision===sent.revision){revision=saved.revision;baseline=JSON.stringify(sent.value);dirty();}}
  async function save(){
   if(saving)return false;
   saving=true;$('save').disabled=true;
   const submitted=clone(bundle),sentRevision=revision;
   try{
    const storage=await storageReady,before=await storage.readPixelDraft(submitted.id,{checkVersion:true});
    const data=await api('save-asset',{value:submitted,revision:sentRevision});
    try{
     const after=await storage.readPixelDraft(submitted.id,{checkVersion:true});
     if(bundle?.id!==submitted.id||JSON.stringify(bundle)!==JSON.stringify(submitted)||JSON.stringify(after)!==JSON.stringify(before)){
      message('提交的素材版本已保存；保存期间的新草稿已保留，请先导出并重新载入核对');return false;
     }
     await storage.writePixelDraft(submitted.id,null);
    }catch(e){message('提交的素材版本已保存；本机草稿已保留，请先导出并重新载入核对：'+e.message);return false;}
    revision=data.revision;baseline=JSON.stringify(submitted);history=[];future=[];
    try{await refreshList();draw();}catch(e){message('素材集已保存，但页面刷新失败：'+e.message);return false;}
    message('素材集已保存');return true;
   }finally{saving=false;$('save').disabled=JSON.stringify(bundle)===baseline;}
  }
  $('save').onclick=()=>save().catch(e=>message(e.message));
  $('clear-source').onclick=()=>change(()=>delete bundle.source_target);
  $('bind-source').onclick=async()=>{if($('bind-source').disabled)return;try{await bindSource({target:clone(bundle.source_target),asset:bundle.id,sprite:item().id});}catch(e){message(e.message);}};
  $('close-references').onclick=()=>$('references-dialog').close();
  $('references').onclick=async()=>{if(!bundle)return;const id=bundle.id,label=bundle.name,expected=revision;try{
   const result=expected==='new'?{references:[],locations:[]}:(await api('asset-references?id='+encodeURIComponent(id))),refs=result.references;
   if(bundle?.id!==id)return;
   $('references-summary').textContent=label+'：'+(expected==='new'?'尚未保存，未登记游戏引用':refs.length?'共 '+refs.length+' 处已保存引用':'没有已保存引用');
   $('references-list').replaceChildren(...refs.map(ref=>{const li=document.createElement('li'),target=result.locations?.find(v=>v.source===ref)?.target;li.textContent=ref;if(target&&openTarget){const button=document.createElement('button');const label={'credits-timeline':'片尾时间线',items:'道具',species:'宝可梦',trainers:'训练师',maps:'地图',events:'NPC 与出口'};button.textContent='打开 '+label[target.table]+' '+target.id;button.onclick=async()=>{try{await openTarget(target);$('references-dialog').close();}catch(e){message(e.message);}};li.append(document.createElement('br'),button);}return li;}));
   $('references-dialog').showModal();
  }catch(e){message(e.message);}};
  $('remove-bundle').onclick=async()=>{if(!bundle)return;stop();const id=bundle.id,expected=revision;try{
   if(expected!=='new'){const result=await api('asset-references?id='+encodeURIComponent(id));if(result.references.length){message('不能删除仍被引用的素材集：\n'+result.references.slice(0,30).join('\n'));return;}}
   if(!confirm('删除素材集“'+bundle.name+'”？其中的图块、预制件和精灵及当前草稿将被移除。需要保留时请先导出 JSON。'))return;
   if(bundle.id!==id||revision!==expected)throw Error('素材已切换，请重新操作');
   if(expected!=='new')await api('remove-asset',{id,revision:expected});
   const storage=await storageReady;await storage.readPixelDraft(id,{checkVersion:true});await storage.writePixelDraft(id,null);const recordKey='firered.studio.draft.v1.assets.'+id;await storage.readEditorDraft(recordKey);await storage.writeEditorDraft(recordKey,null);if(localStorage.getItem('firered.studio.pixel.active')===id)localStorage.removeItem('firered.studio.pixel.active');
   bundle=null;baseline='';history=[];future=[];selected=null;await open();message('素材集已删除');
  }catch(e){message(e.message);}};

  function download(data,name,type){const a=document.createElement('a');a.href=typeof data==='string'&&data.startsWith('data:')?data:URL.createObjectURL(new Blob([data],{type}));a.download=name;a.click();if(a.href.startsWith('blob:'))setTimeout(()=>URL.revokeObjectURL(a.href),1000);}
  let backupRows=[];
  $('backups').onclick=async()=>{try{backupRows=await (await storageReady).pixelBackups();$('backup-list').replaceChildren(...backupRows.map(row=>new Option((row.draft.value?.name||'未命名素材')+' · '+(row.draft.archived_at?new Date(row.draft.archived_at).toLocaleString():'旧版备份'),row.id)));$('backup-restore').disabled=$('backup-export').disabled=!backupRows.length;$('backup-dialog').showModal();}catch(e){message(e.message);}};
  $('backup-close').onclick=()=>$('backup-dialog').close();
  $('backup-export').onclick=()=>{const row=backupRows.find(r=>r.id===$('backup-list').value);if(row)download(JSON.stringify(row.draft.value,null,2),row.id+'.json','application/json');};
  $('backup-restore').onclick=async()=>{const row=backupRows.find(r=>r.id===$('backup-list').value);if(!row)return;const candidate=clone(row.draft.value);candidate.id=uid('recovered');candidate.name=(candidate.name+' · 恢复').slice(0,80);for(const sprite of candidate.sprites||[]){delete sprite.npc_graphics;delete sprite.resource;}for(const key of ['ui_icons','ui_tile_banks','ui_tile_maps','window_frames','player_sheets','battle_backgrounds','title_layers','screen_layers','intro_portraits','tileset_animations','door_animations','source_target'])delete candidate[key];
   $('backup-restore').disabled=true;try{await api('validate-asset',{value:candidate});stop();dirty();const storage=await storageReady;await storage.writePixelDraft(candidate.id,{value:candidate,revision:'new',dirty:true});await load(candidate.id);$('backup-dialog').close();message('已恢复为新素材集，原备份保留；可重新绑定游戏图片或NPC外观');}catch(e){message(e.message);}finally{$('backup-restore').disabled=false;}
  };
  $('export-json').onclick=()=>download(JSON.stringify(bundle,null,2),bundle.id+'.json','application/json');$('import-json').onclick=()=>$('json-file').click();$('json-file').onchange=async e=>{try{const f=e.target.files[0];if(!f||f.size>4*1024*1024)throw Error('JSON 最大 4MB');const value=JSON.parse(await f.text());await api('validate-asset',{value});pendingDeletion=false;bundle=value;bundle.id=uid('import');revision='new';baseline='';history=[];future=[];await refreshList();draw();}catch(error){message(error.message);}finally{e.target.value='';}};
  $('png').onclick=()=>{if(!item())return;let r=raster(bundle,kind,item(),frame);if(kind==='sprites'){const v=item();r={width:v.width*v.frames.length,height:v.height,pixels:Array(v.width*v.frames.length*v.height).fill(0)};v.frames.forEach((f,n)=>f.forEach((c,i)=>r.pixels[Math.floor(i/v.width)*r.width+n*v.width+i%v.width]=c));}download(canvasImage(bundle,r).toDataURL(),item().id+'.png');};
  $('use').onclick=async()=>{try{if(JSON.stringify(bundle)!==baseline&&!(await save()))return;if(kind==='sprites'){message('OW 已保存；在地图新增 NPC 或角色外观列表中选择此素材集 / 精灵名称。构建后进入游戏。');return;}await mount(bundle,kind,item());}catch(e){message(e.message);}};
  async function importImage(url,draft=null){const decoded=new Image();decoded.src=url;await decoded.decode();stop();sourceImage=decoded;pendingImageDraft=draft;
   if(!draft){if(!bundle){pendingDeletion=false;bundle=blank('草稿精修');baseline='';}if(!surface()){kind='sprites';newItem();}}
   $('import-preview').src=url;$('import-palette').value=draft?'extract':'current';$('import-fit').checked=false;$('import-order').value='grid';
   $('crop-x').value=$('crop-y').value=0;$('crop-w').value=sourceImage.width;$('crop-h').value=sourceImage.height;$('import-cols').value=draft?.columns||1;$('import-rows').value=draft?.rows||1;$('import-dialog').showModal();}
  $('import-png').onclick=()=>$('png-file').click();$('png-file').onchange=async e=>{try{const f=e.target.files[0];if(!f||f.size>8*1024*1024)throw Error('图片最大 8MB');const url=URL.createObjectURL(f);await importImage(url);URL.revokeObjectURL(url);}catch(error){message(error.message);}finally{e.target.value='';}};$('cancel-import').onclick=()=>$('import-dialog').close();$('import-dialog').addEventListener('close',()=>{pendingImageDraft=null;sourceImage=null;});
  $('confirm-import').onclick=()=>{try{
   const x=Number($('crop-x').value),y=Number($('crop-y').value),w=Number($('crop-w').value),h=Number($('crop-h').value),cols=Number($('import-cols').value),rows=Number($('import-rows').value);
   if(![x,y,w,h,cols,rows].every(Number.isInteger)||x<0||y<0||w<1||h<1||x+w>sourceImage.width||y+h>sourceImage.height||cols<1||rows<1||cols>16||rows>16||cols*rows>64)throw Error('裁切范围或帧网格无效');
   const draft=pendingImageDraft,targetKind=draft?'sprites':kind,s=draft?{width:draft.frame_width,height:draft.frame_height}:surface(),samples=[];
   if(targetKind==='sprites'&&s.width*s.height*cols*rows>262144)throw Error('当前帧数和尺寸超出素材容量，请减少帧数或缩小精灵尺寸');
   const bounds=[];let scale=1;
   if($('import-fit').checked&&targetKind==='sprites'){
    if(w*h>16777216)throw Error('轮廓适配的裁切范围过大');
    for(let n=0;n<cols*rows;n++){
     const cell=document.createElement('canvas');cell.width=Math.ceil(w/cols);cell.height=Math.ceil(h/rows);const cc=cell.getContext('2d');cc.drawImage(sourceImage,x+n%cols*w/cols,y+Math.floor(n/cols)*h/rows,w/cols,h/rows,0,0,cell.width,cell.height);
     const rgba=cc.getImageData(0,0,cell.width,cell.height).data;let left=cell.width,top=cell.height,right=-1,bottom=-1;
     for(let i=0;i<cell.width*cell.height;i++)if(rgba[i*4+3]>=128){const px=i%cell.width,py=Math.floor(i/cell.width);left=Math.min(left,px);right=Math.max(right,px);top=Math.min(top,py);bottom=Math.max(bottom,py);}
     bounds.push(right<0?null:{x:left*w/cols/cell.width,y:top*h/rows/cell.height,w:(right-left+1)*w/cols/cell.width,h:(bottom-top+1)*h/rows/cell.height});
    }
    const nonempty=bounds.filter(Boolean);if(!nonempty.length)throw Error('所选帧均为透明，无法适配人物轮廓');
    scale=Math.min((s.width-2)/Math.max(...nonempty.map(b=>b.w)),(s.height-2)/Math.max(...nonempty.map(b=>b.h)));
   }
   for(let n=0;n<(targetKind==='sprites'?cols*rows:1);n++){const c=document.createElement('canvas');c.width=s.width;c.height=s.height;const ctx=c.getContext('2d');ctx.imageSmoothingEnabled=false;if(bounds.length){const b=bounds[n];if(b){const dw=Math.max(1,Math.round(b.w*scale)),dh=Math.max(1,Math.round(b.h*scale));ctx.drawImage(sourceImage,x+n%cols*w/cols+b.x,y+Math.floor(n/cols)*h/rows+b.y,b.w,b.h,Math.floor((s.width-dw)/2),s.height-1-dh,dw,dh);}}else ctx.drawImage(sourceImage,x+n%cols*w/cols,y+Math.floor(n/cols)*h/rows,w/cols,h/rows,0,0,c.width,c.height);samples.push(ctx.getImageData(0,0,c.width,c.height).data);}
   const chosen=$('import-palette').value==='extract'?paletteFromRgba(samples):activePalette(),colors=chosen.map(c=>[1,3,5].map(i=>parseInt(c.slice(i,i+2),16)));
   let frames=samples.map(raw=>Array.from({length:s.width*s.height},(_,i)=>{if(raw[i*4+3]<128)return 0;let best=1,dist=Infinity;for(let j=1;j<16;j++){const d=colors[j].reduce((a,v,k)=>a+(v-raw[i*4+k])**2,0);if(d<dist){dist=d;best=j;}}return best;}));
   if($('import-order').value==='ow-rows'){if(targetKind!=='sprites'||cols!==3||rows!==3)throw Error('OW 朝向分行转换需要 3×3 精灵帧');frames=[0,3,6,1,2,4,5,7,8].map(i=>frames[i]);}
   if(draft){
    bundle=blank((draft.name+' · 精修').slice(0,80));pendingDeletion=false;revision='new';baseline='';history=[];future=[];kind='sprites';selected=uid('sprite');frame=0;selection=null;
    if(draft.id)bundle.source_draft=draft.id;if(draft.source)bundle.source_resource=clone(draft.source);if(draft.source_target)bundle.source_target=clone(draft.source_target);
    bundle.sprites.push({id:selected,name:'新精灵',width:s.width,height:s.height,frames:[Array(s.width*s.height).fill(0)],fps:6});
   }
   change(()=>{if(paletteIndex())bundle.extra_palettes[paletteIndex()-1]=[...chosen];else bundle.palette=[...chosen];if(targetKind==='sprites'){item().frames=frames;frame=0;}else if(kind==='tiles'&&item().frames)item().frames[frame]=frames[0];else item().pixels=frames[0];});$('import-dialog').close();refreshList().catch(e=>message(e.message));message('草稿已转为可编辑索引像素；请检查轮廓与帧对齐后保存');
  }catch(e){message(e.message);}};
  container.addEventListener('keydown',e=>{if(['INPUT','SELECT','TEXTAREA'].includes(e.target.tagName))return;if(e.key==='Escape'&&selection){e.preventDefault();e.stopPropagation();selection=null;draw();return;}if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='z'){e.preventDefault();e.stopPropagation();$(e.shiftKey?'redo':'undo').click();}});
  async function importDraft(d){await importImage(d.image,d);}
  function selectionContext(){
   const v=item();if(!bundle||!v)return null;
   const index=bundle[kind].findIndex(i=>i.id===selected),r=raster(bundle,kind,v,frame);
   return {scope:'selection_only',table:'assets',id:bundle.id,editor:'pixel_canvas',kind,item_id:selected,path:kind==='sprites'?[kind,index,'frames',frame]:[kind,index],frame:kind==='sprites'?frame:null,frame_index_base:0,width:r.width,height:r.height,selection:clone(selection),selection_units:'local_pixels',tool:$('tool').value,palette_index:ink,composition_layer:kind==='metatiles'?Number($('layer').value):null,form_values_included:false};
  }  function assistantVisual(){
   if(!bundle||pendingDeletion||!item())throw Error('请先选择可编辑的像素素材。');stop();
   const r=raster(bundle,kind,item(),frame),scale=Math.max(1,Math.min(8,Math.floor(512/Math.max(r.width,r.height))));
   if(r.width*scale>2048||r.height*scale>2048)throw Error('素材过大，请选择较小的组件查看。');
   const c=document.createElement('canvas');c.width=r.width*scale;c.height=r.height*scale;const ctx=c.getContext('2d');ctx.imageSmoothingEnabled=false;
   for(let y=0;y<c.height;y+=8)for(let x=0;x<c.width;x+=8){ctx.fillStyle=(x/8+y/8)%2?'#b8c6c8':'#e0e8e7';ctx.fillRect(x,y,8,8);}ctx.drawImage(canvasImage(bundle,r),0,0,c.width,c.height);
   return {kind:'pixels',id:bundle.id,value:clone(bundle),item_kind:kind,item_id:item().id,frame:kind==='sprites'||kind==='tiles'&&item().frames?frame:0,selection:selection?{...selection}:null,scale,image:c.toDataURL('image/png')};
  }
  return {selectionContext,focus:()=>bundle?{table:'assets',id:bundle.id,item_kind:kind,item_id:selected,frame}:null,assistantVisual,open,load,openSprite,reload,rebaseSaved,importDraft,importImage,invalidate:id=>{if(bundle?.id===id){stop();bundle=null;}},context:()=>bundle?{...(workflowAssetId===bundle.id&&contentWorkflow?{_content_workflow:contentWorkflow}:{}),activity:'assets',id:bundle.id,value:pendingDeletion?{_studio_delete:true}:clone(bundle),revision,kind,selected,frame,selection:selection?{...selection}:null,editing:selectionContext()}:null,apply:value=>{change(()=>bundle=value);},stop};
 }
 root.StudioPixels={blank,raster,windowRaster,fill,paletteFromRgba,npcSize,owPose,create};if(typeof module!=='undefined')module.exports=root.StudioPixels;
})(globalThis);
