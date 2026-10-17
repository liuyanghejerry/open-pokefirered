// Files become reviewable project transactions; importing never saves game data.
export function createContentPackages({api,context,apply,message}) {
 const el=(tag,text)=>{const e=document.createElement(tag);if(text!==undefined)e.textContent=text;return e;};
 const controls=el('div'),panel=el('section'),status=el('p'),details=el('div');panel.className='content-package-review';panel.hidden=true;status.setAttribute('role','status');
 const file=el('input');file.type='file';file.accept='.json,application/json';file.hidden=true;file.setAttribute('aria-label','导入内容包文件');
 const load=el('button','导入内容包'),save=el('button','导出内容包'),accept=el('button','加入整组草稿'),cancel=el('button','关闭预览');controls.append(load,save,file);panel.append(el('h2','内容包预览'),status,details,accept,cancel);
 let generation=0,pending=null,loading=false;
 const key=()=>JSON.stringify(context());
 function download(data){const url=URL.createObjectURL(new Blob([JSON.stringify(data,null,2)],{type:'application/json'}));const a=el('a');a.href=url;a.download='studio-content-package.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);}
 function render(result){details.replaceChildren();if(!result.ok){status.textContent='发现冲突，未修改当前草稿。';for(const c of result.conflicts){details.append(el('p',`${c.table||''} ${c.id||c.path||''}：${c.message}`));}accept.disabled=true;return;}
  status.textContent=`${result.name} · ${result.added} 项操作；应用后可整组撤销，保存并构建后才进入游戏。`;
  for(const [index,c] of result.changes.entries()){const row=el('details');row.append(el('summary',`${({create:'新增',put:'修改',clone:'复制',delete:'删除',rename:'重命名'})[c.action]||c.action} · ${c.table} / ${c.id}${c.new_id?' → '+c.new_id:''}`));const op=result.operations.slice(-result.added)[index];const text=JSON.stringify(op,(key,v)=>Array.isArray(v)&&v.length>128?{说明:'数组预览已收起，导入数据保留完整',数量:v.length,开头:v.slice(0,8)}:v,2);row.append(el('pre',text));details.append(row);}
  const files=el('details');files.append(el('summary',`将影响 ${result.files.length} 个项目文件`));for(const f of result.files)files.append(el('p',f));details.append(files);accept.disabled=false;
 }
 load.onclick=()=>file.click();cancel.onclick=()=>{generation++;pending=null;panel.hidden=true;};
 save.onclick=async()=>{if(loading)return;loading=true;save.disabled=true;try{const c=context();download(await api('package-export',{operations:c.value.operations,revision:c.revision,name:'游戏内容包'}));message('内容包已导出，包含素材数据与基础内容指纹。');}catch(e){message(e.message);}finally{loading=false;save.disabled=false;}};
 file.onchange=async()=>{const f=file.files[0];file.value='';if(!f)return;const token=++generation;panel.hidden=false;accept.disabled=true;pending=null;details.replaceChildren();status.textContent='正在读取和校验内容包…';
  try{if(f.size>256*1024*1024)throw Error('内容包超过 256 MB');const data=JSON.parse(await f.text()),captured=key(),c=context();const result=await api('package-preview',{package:data,operations:c.value.operations,revision:c.revision});if(token!==generation)return;if(captured!==key())throw Error('预览期间草稿已变化，请重新导入');render(result);if(result.ok)pending={data,captured};}
  catch(e){if(token===generation)status.textContent='导入失败：'+e.message;}
 };
 accept.onclick=async()=>{if(!pending)return;const token=generation,p=pending;accept.disabled=true;
  try{if(p.captured!==key())throw Error('当前草稿已变化，请重新导入');const c=context();const result=await api('package-preview',{package:p.data,operations:c.value.operations,revision:c.revision});if(token!==generation)return;if(p.captured!==key())throw Error('校验期间草稿已变化，请重新导入');if(!result.ok){pending=null;render(result);return;}apply(result);pending=null;status.textContent=`已将 ${result.added} 项操作加入草稿，可整组撤销；尚未保存。`;message(status.textContent);}
  catch(e){if(token===generation)status.textContent='未加入草稿：'+e.message;}
 };
 return {controls,panel};
}
