// Staff titles and names share seven row positions; blank lines are meaningful.
export function creditsEditor(value,change,resources={},openTimeline=()=>{}){
 const section=document.createElement('section');section.className='credits-editor';
 const note=document.createElement('p');note.textContent='每页 7 行；职位与姓名用空行错开位置。支持游戏现有字体，每行最多 224 像素。关闭时间线时，空职员表直接进入片尾图片。';section.append(note);if(resources.timeline_enabled){const info=document.createElement('p');info.textContent='片尾当前由时间线控制；新页保存后，还需加入职员文字指令。页面库换序不会改变分镜顺序。';const button=document.createElement('button');button.textContent='打开片尾时间线';button.onclick=()=>openTimeline();section.append(info,button);}
 const commit=(fn,redraw=true)=>{const next=structuredClone(value);fn(next.pages);value=next;change(next,redraw);};
 const newID=()=> 'staff_'+crypto.randomUUID().replaceAll('-','');
 const add=document.createElement('button');add.textContent='新增职员页';add.disabled=value.pages.length>=256;add.onclick=()=>commit(p=>p.push({id:newID(),title:'Director',names:'\nYour Name'}));section.append(add);
 value.pages.forEach((page,index)=>{
  const box=document.createElement('fieldset'),legend=document.createElement('legend');legend.textContent='第 '+(index+1)+' 页';legend.title=page.id||'保存时分配页面标识';box.append(legend);if(resources.timeline_enabled){const used=resources.timeline_usage?.[page.id]||[],info=document.createElement('p'),button=document.createElement('button');info.textContent=used.length?'时间线指令：'+used.join('、'):'未加入片尾时间线';button.textContent='编辑此页分镜';button.onclick=()=>openTimeline(page.id);box.append(info,button);}
  const fields=document.createElement('div');fields.className='fields';
  for(const [key,text] of [['title','职位'],['names','姓名']]){const label=document.createElement('label'),input=document.createElement('textarea');label.textContent=text;input.rows=7;input.value=page[key];input.spellcheck=false;input.setAttribute('aria-label','第 '+(index+1)+' 页'+text);input.onchange=()=>{commit(p=>{p[index][key]=input.value;},false);updatePreview();};label.append(input);fields.append(label);}box.append(fields);
  const preview=document.createElement('div');preview.className='credits-page-preview';preview.setAttribute('aria-label','第 '+(index+1)+' 页排版预览');
  const updatePreview=()=>{preview.replaceChildren();const titles=value.pages[index].title.split('\n'),names=value.pages[index].names.split('\n');for(let row=0;row<7;row++){const line=document.createElement('div');line.textContent=(titles[row]?.trim()?titles[row]:names[row]||' ').replace(/\{CLEAR_TO 0x[0-9A-Fa-f]{1,2}\}/g,'');if(titles[row]?.trim()&&names[row]?.trim()){line.textContent=titles[row]+' / '+names[row];line.className='credits-overlap';}preview.append(line);}};updatePreview();box.append(preview);
  const actions=document.createElement('div');actions.className='assistant-actions';
  for(const [step,text] of [[-1,'上移'],[1,'下移']]){const button=document.createElement('button');button.textContent=text;button.setAttribute('aria-label','第 '+(index+1)+' 页'+text);button.disabled=index+step<0||index+step>=value.pages.length;button.onclick=()=>commit(p=>{[p[index],p[index+step]]=[p[index+step],p[index]];});actions.append(button);}
  const duplicate=document.createElement('button');duplicate.textContent='复制页面';duplicate.setAttribute('aria-label','复制第 '+(index+1)+' 页');duplicate.disabled=value.pages.length>=256;duplicate.onclick=()=>commit(p=>p.splice(index+1,0,{...structuredClone(p[index]),id:newID()}));actions.append(duplicate);
  const remove=document.createElement('button');remove.textContent='删除页面';remove.setAttribute('aria-label','删除第 '+(index+1)+' 页');remove.onclick=()=>commit(p=>p.splice(index,1));actions.append(remove);box.append(actions);section.append(box);
 });return section;
}
