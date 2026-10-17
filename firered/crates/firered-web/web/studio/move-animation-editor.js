import {animationPreview} from './animation-preview.js';
const copy=v=>structuredClone(v);
function node(tag,text){const n=document.createElement(tag);if(text!==undefined)n.textContent=text;return n;}
function button(text,fn,disabled=false){const b=node('button',text);b.type='button';b.disabled=disabled;b.onclick=fn;return b;}
export function moveAnimationEditor(value,choices,change,options){
 let current=copy(value),selected=value.entry;const root=node('section');root.className='move-animation-editor';root.setAttribute('aria-label','招式动画脚本');
 const preview=options?animationPreview({...options,speciesOptions:choices.species,program:()=>current}):null,fields=node('div');fields.className='animation-program-fields';root.append(fields);if(preview)root.append(preview);
 const commit=fn=>{fn();current.enabled=true;change(copy(current));preview?.invalidate();draw();};
 const select=(name,current,options,fn)=>{const label=node('label',name),s=node('select');s.setAttribute('aria-label',name);for(const v of options)s.add(new Option(v,v));s.value=current;s.onchange=()=>fn(s.value);label.append(s);return label;};
 function draw(){
  fields.replaceChildren(node('p','修改会建立独立脚本，保留原作共享分支。保存并构建试玩后生效。仅支持现有动画指令与任务；每个分支须明确结束，不支持循环或递归。'));
  const enabled=node('input');enabled.type='checkbox';enabled.checked=current.enabled;enabled.setAttribute('aria-label','启用自定义动画');enabled.onchange=()=>{current.enabled=enabled.checked;change(copy(current));preview?.invalidate();};const enabledLabel=node('label','启用自定义动画');enabledLabel.append(enabled);fields.append(enabledLabel);
  const controls=node('div');controls.className='fields';controls.append(select('动画入口',current.entry,Object.keys(current.labels),v=>commit(()=>current.entry=v)),select('编辑分支',selected,Object.keys(current.labels),v=>{selected=v;draw();}));
  const name=node('input');name.placeholder='新分支标识';name.setAttribute('aria-label','新动画分支');controls.append(name,button('添加动画分支',()=>{const id=name.value.trim();if(!/^[A-Za-z_][A-Za-z0-9_.]{0,127}$/.test(id)||Object.hasOwn(current.labels,id)){name.setCustomValidity('请输入未使用的分支标识');name.reportValidity();return;}commit(()=>{current.labels[id]=[['return']];selected=id;});}));fields.append(controls);
  const incoming=Object.values(current.labels).flat().some(row=>(choices.targets[row[0]]||[]).some(i=>row[i+1]===selected));fields.append(button('删除当前分支',()=>commit(()=>{delete current.labels[selected];selected=current.entry;}),selected===current.entry||incoming));
  current.labels[selected].forEach((row,index)=>{
   const line=node('fieldset');line.className='script-command';line.append(node('legend',String(index+1)));
   line.append(select('动画指令 '+(index+1),row[0],Object.keys(choices.commands).sort(),op=>commit(()=>{const args=Array(choices.commands[op].min).fill(0);for(const i of choices.targets[op]||[])args[i]=current.entry;if(choices.symbols[op])args[0]=choices.symbols[op][0];current.labels[selected][index]=[op,...args];})));
   row.slice(1).forEach((arg,i)=>{
    const title='指令 '+(index+1)+' 参数 '+(i+1),target=(choices.targets[row[0]]||[]).includes(i);
    if(target||i===0&&choices.symbols[row[0]]){line.append(select(title,arg,target?Object.keys(current.labels):choices.symbols[row[0]],v=>commit(()=>row[i+1]=v)));return;}
    const label=node('label',title),input=node('input');input.type='number';input.step=1;input.value=arg;input.setAttribute('aria-label',title);input.onchange=()=>{if(!input.value||!Number.isInteger(Number(input.value)))return;commit(()=>row[i+1]=Number(input.value));};label.append(input);line.append(label);
   });
   const spec=choices.commands[row[0]];line.append(button('增加参数 '+(index+1),()=>commit(()=>row.push(0)),row.length-1>=spec.max),button('减少参数 '+(index+1),()=>commit(()=>row.pop()),row.length-1<=spec.min),button('上移指令 '+(index+1),()=>commit(()=>{const rows=current.labels[selected];[rows[index-1],rows[index]]=[rows[index],rows[index-1]];}),index===0),button('下移指令 '+(index+1),()=>commit(()=>{const rows=current.labels[selected];[rows[index+1],rows[index]]=[rows[index],rows[index+1]];}),index===current.labels[selected].length-1),button('删除指令 '+(index+1),()=>commit(()=>current.labels[selected].splice(index,1)),current.labels[selected].length===1));fields.append(line);
  });
  fields.append(button('添加动画指令',()=>commit(()=>{const rows=current.labels[selected];rows.splice(Math.max(0,rows.length-1),0,['delay',1]);})));
 }
 draw();return root;
}
