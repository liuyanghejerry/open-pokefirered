export function tilesetEditor({api,templates,id,revision,value,image,border,apply}){
 const el=(tag,text)=>{const e=document.createElement(tag);if(text!==undefined)e.textContent=text;return e;};
 const dialog=el('dialog');dialog.id='tileset-dialog';const title=el('h2','切换地图素材集'),close=el('button','关闭');close.onclick=()=>dialog.close();
 const help=el('p','逐项指定旧图块对应的新图块。碰撞、高度和事件保持原位；已使用的扩展图块也需映射，原扩展素材在应用后移除。先检查预览，再加入草稿。');
 const label=el('label','素材来源 '),source=el('select');source.setAttribute('aria-label','素材来源');for(const t of templates){const o=el('option',t.id);o.value=t.id;source.append(o);}source.value=value.tileset_map||templates[0]?.id;label.append(source);
 const rows=el('div'),error=el('p'),preview=el('button','预览素材切换'),accept=el('button','应用素材切换'),result=el('img');result.alt='素材切换后的地图预览';result.hidden=true;accept.disabled=true;
 let proposal=null,sequence=0,inputs=[],activeInput=null;
 const picker=el('details'),summary=el('summary','浏览目标素材（先选择映射输入框，再点图块）'),palette=el('canvas');picker.append(summary,palette);palette.setAttribute('aria-label','目标素材图块');
 const pattern=value.border_pattern||(value.border_fill!=null?{blocks:[value.border_fill]}:border);
 const used=[...new Set([...value.blocks,...pattern.blocks].map(b=>b&1023))].sort((a,b)=>a-b);
 function swatch(img,id){const c=el('canvas');c.width=c.height=16;c.style.width=c.style.height='32px';if(id!==null)c.getContext('2d').drawImage(img,id%16*16,Math.floor(id/16)*16,16,16,0,0,16,16);return c;}
 function invalidate(){sequence++;proposal=null;accept.disabled=true;result.hidden=true;}
 async function load(){invalidate();const ticket=sequence;preview.disabled=true;error.textContent='正在载入素材…';try{const data=await api('tileset-preview?id='+encodeURIComponent(source.value)),im=new Image();im.src=data.atlas;await im.decode();if(ticket!==sequence)return;
  inputs=[];activeInput=null;rows.replaceChildren();const valid=new Set(data.valid);palette.width=im.width;palette.height=im.height;palette.getContext('2d').drawImage(im,0,0);palette.onclick=e=>{if(!activeInput)return;const r=palette.getBoundingClientRect(),x=Math.floor((e.clientX-r.left)*palette.width/r.width/16),y=Math.floor((e.clientY-r.top)*palette.height/r.height/16),id=y*16+x;if(valid.has(id)){activeInput.value=id;activeInput.dispatchEvent(new Event('input'));}};
  for(const old of used){const row=el('label'),input=el('input');input.type='number';input.min=0;input.max=1023;input.required=true;input.setAttribute('aria-label',`图块 ${old} 映射`);input.value=valid.has(old)?old:'';let next=swatch(im,input.value===''?null:Number(input.value));row.append(swatch(image,old),el('span',`${old} →`),input,next);input.oninput=()=>{invalidate();const n=Number(input.value);input.setCustomValidity(input.value!==''&&valid.has(n)?'':'请选择素材集中存在的图块编号');const replacement=swatch(im,input.value!==''&&valid.has(n)?n:null);next.replaceWith(replacement);next=replacement;};input.onfocus=()=>{activeInput=input;for(const r of rows.children)r.style.outline='';row.style.outline='1px solid #e3c57c';};if(!activeInput)activeInput=input;inputs.push([old,input]);rows.append(row);}
  error.textContent='';preview.disabled=false;
 }catch(e){error.textContent=e.message;}}
 source.onchange=load;
 preview.onclick=async()=>{if(inputs.some(([,i])=>!i.reportValidity()))return;invalidate();const ticket=sequence;preview.disabled=true;error.textContent='正在生成预览…';try{const mapping=Object.fromEntries(inputs.map(([old,i])=>[old,Number(i.value)]));const data=await api('content-preview',{plan:{operations:[{tool:'map.tileset',target:id,args_json:JSON.stringify({source:source.value,mapping})}]},context:{table:'maps',id,revision,value}});if(ticket!==sequence)return;proposal=data.drafts.find(d=>d.table==='maps'&&d.id===id);result.src=proposal.image;result.hidden=false;accept.disabled=false;error.textContent='预览不会写入项目。';}catch(e){error.textContent=e.message;}finally{preview.disabled=false;}};
 accept.onclick=()=>{if(proposal){try{apply(proposal.value);dialog.close();}catch(e){error.textContent=e.message;}}};dialog.onclose=()=>{sequence++;dialog.remove();};
 dialog.append(title,close,help,label,rows,picker,error,preview,accept,result);document.body.append(dialog);dialog.showModal();load();
}
