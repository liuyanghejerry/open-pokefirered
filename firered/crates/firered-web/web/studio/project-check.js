// The browser and Codex CLI consume the same read-only diagnostic report.
export function createProjectCheck({api,context,openIssue}) {
 const section=document.createElement('section');section.className='project-check';section.hidden=true;
 let result=null,resultContext=null,sequence=0,page=0;
 const el=(tag,text)=>{const e=document.createElement(tag);if(text!==undefined)e.textContent=text;return e;};
 const heading=el('h2','项目检查'),status=el('p'),controls=el('div'),list=el('div'),summary=el('p'),coverage=el('p');
 list.className='project-issues';status.setAttribute('role','status');const severity=el('select');severity.setAttribute('aria-label','检查严重程度');
 for(const [value,label] of [['','全部问题'],['error','确定错误'],['warning','需要核查']]){const o=el('option',label);o.value=value;severity.append(o);}
 const search=el('input');search.placeholder='地图、记录标识或问题';search.setAttribute('aria-label','筛选项目问题');
 const refresh=el('button','重新检查'),download=el('button','导出检查报告'),close=el('button','收起检查');
 const prev=el('button','上一页'),next=el('button','下一页'),paging=el('span');controls.append(severity,search,refresh,download,close);
 section.append(heading,status,controls,summary,coverage,list,prev,paging,next);
 close.onclick=()=>section.hidden=true;refresh.onclick=run;download.disabled=true;
 download.onclick=()=>{if(!result)return;const url=URL.createObjectURL(new Blob([JSON.stringify(result,null,2)],{type:'application/json'}));const a=el('a');a.href=url;a.download='studio-project-check.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);};
 function render(){
  if(!result)return;const term=search.value.toLowerCase();const rows=result.issues.filter(i=>(!severity.value||i.severity===severity.value)&&`${i.table} ${i.id} ${i.code} ${i.path.join('.')} ${i.message}`.toLowerCase().includes(term));
  const pages=Math.max(1,Math.ceil(rows.length/50));page=Math.min(page,pages-1);list.replaceChildren();
  for(const i of rows.slice(page*50,(page+1)*50)){const row=el('article');row.className='project-issue';row.dataset.severity=i.severity;row.append(el('strong',`${i.severity==='error'?'错误':'核查'} · ${i.table} / ${i.id}`),el('p',i.message),el('code',i.path.join(' → ')||'完整记录'));if(openIssue&&['events','scripts','texts','trainers','rematches'].includes(i.table)){
    const open=el('button','打开对应内容');open.onclick=async()=>{
     if(JSON.stringify(context())!==JSON.stringify(resultContext)){status.textContent='报告已过期，请重新检查后再定位内容。';return;}
     open.disabled=true;try{await openIssue(i);}catch(e){status.textContent='无法定位：'+e.message;}finally{open.disabled=false;}
    };row.append(open);
   }list.append(row);}
  if(!rows.length)list.append(el('p','当前筛选没有问题。仍需构建和实际试玩。'));
  paging.textContent=` ${page+1} / ${pages} 页 · ${rows.length} 项 `;prev.disabled=page===0;next.disabled=page===pages-1;
 }
 severity.onchange=search.oninput=()=>{page=0;render();};prev.onclick=()=>{page--;render();};next.onclick=()=>{page++;render();};
 async function run(){
  const token=++sequence,snapshot=context();section.hidden=false;status.textContent='正在检查已保存项目与已加入的内容草稿…';refresh.disabled=true;
  try{const data=await api('project-check',{operations:snapshot.value.operations,revision:snapshot.revision});if(token!==sequence)return;
   if(JSON.stringify(context())!==JSON.stringify(snapshot)){status.textContent='检查期间草稿发生变化，请重新检查。';return;}
   result=data;resultContext=snapshot;page=0;download.disabled=false;status.textContent=data.draft_error?'草稿未通过投影校验；以下为草稿错误及已保存项目的检查结果。':data.includes_draft?'检查包含已加入的内容草稿；未保存到项目。':'检查已保存项目。未加入草稿的表单、地图或素材修改不在本次范围内。';
   summary.textContent=`${data.counts.error} 项确定错误 · ${data.counts.warning} 项需要核查 · ${data.checked.maps} 张地图 · ${data.checked.scripts} 个脚本 · ${data.checked.rematches??0} 组再战`;
   coverage.textContent=`跳过的动态或未转换内容：${Object.entries(data.skipped).map(([key,n])=>`${({dynamic_warps:'动态出口',dynamic_connections:'动态连接',unconverted_scripts:'未转换脚本',dynamic_texts:'动态文本'})[key]||key} ${n}`).join('、')}。${data.limitations.join(' ')}`;render();
  }catch(e){if(token===sequence)status.textContent='检查失败：'+e.message;}
  finally{if(token===sequence)refresh.disabled=false;}
 }
 return {element:section,run,invalidate(){if(!section.hidden){++sequence;refresh.disabled=false;status.textContent='草稿已改变，下面是之前的报告，请重新检查。';}}};
}
