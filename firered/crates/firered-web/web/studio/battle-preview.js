export function battlePreview(value,resources,copyBackground){
 const art=resources?.battle_terrains;if(!art)return document.createElement('span');
 const box=document.createElement('section');box.className='battle-preview';box.setAttribute('aria-label','战斗背景预览');
 const title=document.createElement('h3');title.textContent='战斗背景预览';box.append(title);
 const scene=value.battle_scene||'MAP_BATTLE_SCENE_NORMAL',normal=scene==='MAP_BATTLE_SCENE_NORMAL';
 const names={grass:'草地',long_grass:'长草',sand:'沙地',underwater:'水下',water:'海面',pond:'池塘',mountain:'山地',cave:'洞穴',building:'室内',plain:'普通地面',gym:'道馆',indoor_1:'室内 1',indoor_2:'室内 2',lorelei:'科拿',bruno:'希巴',agatha:'菊子',lance:'阿渡',link:'通信',leader:'馆主',champion:'冠军'};
 const map={MAP_TYPE_UNDERGROUND:'cave',MAP_TYPE_INDOOR:'building',MAP_TYPE_SECRET_BASE:'building',MAP_TYPE_UNDERWATER:'underwater'};
 let selected=normal?(map[value.map_type]||'plain'):scene.replace('MAP_BATTLE_SCENE_','').toLowerCase();if(!art[selected])selected='plain';
 const note=document.createElement('p');note.className='hint';note.textContent=normal?'普通场景会随脚下地形变化；下方可查看各地形底图。馆主、冠军战使用各自的背景。底部区域由战斗界面覆盖。':'此处展示场景底图；馆主、冠军战可覆盖地图设置。战斗界面另行绘制。';
 const image=document.createElement('img'),caption=document.createElement('p');image.width=240;image.height=160;image.style.cssText='image-rendering:pixelated;max-width:100%;height:auto';
 const draw=()=>{const a=art[selected];image.src=a.image;image.alt='战斗背景：'+(names[selected]||selected);caption.textContent=names[selected]||selected;};draw();
 if(normal){const select=document.createElement('select');select.setAttribute('aria-label','地形背景参考');for(const id of ['plain','grass','long_grass','sand','water','pond','mountain','cave','building','underwater','leader','champion'])if(art[id])select.add(new Option(names[id],id));select.value=selected;select.onchange=()=>{selected=select.value;draw();};box.append(select);}
 box.append(note,image,caption);if(copyBackground){const button=document.createElement('button');button.textContent='复制为可编辑背景';button.onclick=async()=>{button.disabled=true;try{await copyBackground(selected);}finally{button.disabled=false;}};box.append(button);}return box;
}
