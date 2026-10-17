import {renderAssetReview} from './asset-review.js';
export function createAssistant({api,context,apply,undo,save,openTarget,importImage,message}){
 const panel=document.createElement('aside');panel.id='assistant-panel';panel.hidden=true;panel.innerHTML=`<div class="assistant-heading"><h2>Codex 内容助手</h2><button id="ai-close">收起</button></div><p id="ai-ready"></p><details><summary>连接与草稿说明</summary><p>使用本机 Codex CLI 登录。ImageGen 需要在本地服务环境设置 OPENAI_API_KEY，可用 FIRERED_IMAGE_MODEL 指定模型，重启服务后生效。也可导入 Codex 会话生成的 PNG 草稿，不需要在网页配置密钥。密钥不填入网页。</p><p>助手读取当前内容及未保存草稿，返回整组可审阅的修改。应用后仍可手工编辑；保存内容、构建试玩分别操作。图像只生成草稿，进入像素编辑器精修后再使用。</p></details><textarea id="ai-prompt" aria-label="助手任务" placeholder="例如：为当前城镇设计池塘与林带，或生成一组 3×3 OW 行走图草稿…"></textarea><label><input id="ai-bundle-vision" type="checkbox">附带当前素材集总览（精灵展示首帧）</label><div class="assistant-actions"><button id="ai-send" class="primary">生成修改方案</button><button id="ai-stop" disabled>停止</button><button id="ai-gallery">图像草稿库</button><button id="ai-history">任务历史</button><button id="ai-image-check">检查 ImageGen 连接</button></div><p id="ai-image-status" role="status"></p><p id="ai-progress" role="status"></p><section id="ai-jobs" hidden aria-label="助手任务历史"></section><section id="ai-proposal"></section><section id="ai-images"></section>`;document.body.append(panel);
 const upload=document.createElement('details');upload.innerHTML=`<summary>导入外部 / Codex 图片草稿</summary><label>PNG 文件<input id="ai-upload-file" type="file" accept="image/png"></label><label>草稿名称<input id="ai-upload-name" value="新图像草稿"></label><label>草稿说明<textarea id="ai-upload-prompt" placeholder="描述角色、方向及需要精修的部分"></textarea></label><label>用途<select id="ai-upload-kind"><option value="ow">OW 角色</option><option value="tile">图块</option><option value="reference">参考图</option></select></label><div class="fields"><label>列数<input id="ai-upload-columns" type="number" min="1" max="16" value="1"></label><label>行数<input id="ai-upload-rows" type="number" min="1" max="16" value="1"></label><label>每帧宽<input id="ai-upload-width" type="number" min="8" max="128" value="16"></label><label>每帧高<input id="ai-upload-height" type="number" min="8" max="128" value="32"></label></div><button id="ai-upload-submit">保存为图片草稿</button>`;panel.querySelector('#ai-images').before(upload);
 const $=id=>panel.querySelector('#ai-'+id);let job=null,proposal=null,receipt=null,history=[],pollTimer=null,polling=false,retries=0;
 const appliedReceipts=new Map();let resultId=null,draftBusy=false,loadingHistory=0,sending=false;
 const pendingKey='firered.studio.assistant-request.v1';
 const jobKey='firered.studio.assistant-job.v1';
 // Full contexts can contain PCM; persist in IndexedDB before dispatch, not sessionStorage.
 function requestStorage(mode,id,value){return new Promise((resolve,reject)=>{
   const req=indexedDB.open('firered-studio-ai-requests',1);
   req.onupgradeneeded=()=>req.result.createObjectStore('requests');
   req.onerror=()=>reject(req.error);
   req.onsuccess=()=>{const db=req.result,tx=db.transaction('requests',mode),store=tx.objectStore('requests');let result;
     const op=mode==='readonly'?store.get(id):value===null?store.delete(id):store.put(value,id);
     op.onsuccess=()=>result=op.result;
     tx.oncomplete=()=>{db.close();resolve(result);};tx.onabort=tx.onerror=()=>{db.close();reject(tx.error||Error('助手请求保存失败'));};
   };
 });}
 async function dispatch(request){
   sending=true;$('send').disabled=true;
   try{
     const d=await api(request.path,request.body);
     if(request.path==='assistant-start')history.push({role:'user',content:request.body.prompt});
     // Commit the returned handle before forgetting the pending request.
     remember(d.id);sessionStorage.removeItem(pendingKey);
     requestStorage('readwrite',request.body.request_id,null).catch(e=>message('请求缓存清理失败：'+e.message));
     sending=false;await startJob(d);
   }catch(e){
     if(e.status>=400&&e.status<500){
       sessionStorage.removeItem(pendingKey);requestStorage('readwrite',request.body.request_id,null).catch(()=>{});
       sending=false;$('send').disabled=false;$('progress').textContent=e.message;
     }else{
       $('progress').textContent='生成请求的响应暂未收到，将恢复同一请求；不会重复调用模型。\n'+e.message;
       setTimeout(()=>dispatch(request),3000);
     }
   }
 }
 async function generate(path,body){
   if(sending||job||draftBusy||polling)throw Error('请先等待当前操作完成或停止任务');
   sending=true;$('send').disabled=true;
   try{
     const request={path,body:{...body,request_id:crypto.randomUUID().replaceAll('-','')},prompt:$('prompt').value,history:history.slice(-10)};
     await requestStorage('readwrite',request.body.request_id,request);
     sessionStorage.setItem(pendingKey,request.body.request_id);
     await dispatch(request);
   }catch(e){sending=false;$('send').disabled=false;throw e;}
 }
 function remember(id){try{sessionStorage.setItem(jobKey,JSON.stringify({id,prompt:$('prompt').value,history:history.slice(-10)}));}catch(e){message('无法保存助手任务恢复信息：'+e.message);}}
 function forget(){try{sessionStorage.removeItem(jobKey);}catch{}}
 const text=(tag,value,parent)=>{const el=document.createElement(tag);el.textContent=value;parent.append(el);return el;};
 const button=(label,parent,fn)=>{const b=text('button',label,parent);b.onclick=async()=>{b.disabled=true;try{await fn();}catch(e){message(e.message);$('progress').textContent=e.message;}finally{b.disabled=false;}};return b;};
 async function ready(){try{const s=await api('assistant-status');$('ready').textContent=`Codex ${s.codex?'CLI 可用':'未安装'} · ImageGen ${s.imagegen?'已配置':'未配置 API 密钥'}`;}catch(e){$('ready').textContent=e.message;}}
 function toggle(){panel.hidden=!panel.hidden;if(!panel.hidden){ready();$('prompt').focus();}}
 $('close').onclick=()=>panel.hidden=true;
 $('image-check').onclick=async()=>{const b=$('image-check');b.disabled=true;$('image-status').textContent='正在检查服务端认证与模型访问，不生成图片…';try{const s=await api('image-check',{});$('image-status').textContent=s.model+' · '+s.message;$('image-status').dataset.state=s.state;await ready();}catch(e){$('image-status').textContent='连接检查失败：'+e.message;}finally{b.disabled=false;}};

 function summarize(d){if(d.table==='project')return `${d.value.operations.length} 项内容操作：${[...new Set(d.value.operations.map(o=>({texts:'对话',scripts:'脚本',trainers:'训练师',events:'地图事件',encounters:'野生遭遇',assets:'像素素材',pokemon:'宝可梦与图鉴'})[o.table]||o.table))].join('、')}`;if(d.table==='maps'){const a=d.before,b=d.value;if(b.source_document)return '洞穴源图层变更';return `${a.width}×${a.height} → ${b.width}×${b.height}；${b.blocks.filter((v,i)=>v!==a.blocks[i]).length} 格改变`;}if(d.table==='assets')return `${d.value.tiles.length} tiles / ${d.value.metatiles.length} metatiles / ${d.value.sprites.length} 精灵`;return '字段修改（展开查看前后值）';}
 function renderMapReview(section,d,links){
  if(d.map_review_warning)text('p',d.map_review_warning,section);
  if(!d.map_reviews?.length)return;
  text('p','地图草稿对比：显示初始 NPC 外观；剧情显隐、遮挡和通行需在试玩中检查。',section);
  for(const review of d.map_reviews){
   const group=text('section','',section);group.className='ai-map-review';text('h4',review.id,group);
   if(review.changes){const c=review.changes;text('p',`变化格数：图块 ${c.tiles} · 碰撞 ${c.collision} · 高度 ${c.elevation} · 新增 ${c.added} · 移除 ${c.removed}`,group);}
   if(review.after)for(const [table,label]of [['maps','编辑此地图'],['events','编辑此地图事件']]){
    const link=button(label,group,()=>openTarget({table,id:review.id,project_map:true}));link.disabled=!receipt;link.title='应用到草稿后可继续编辑';links.push(link);
   }
   const pair=text('div','',group);pair.className='ai-map-pair';
   for(const [key,label] of [['before','修改前'],['after','修改后']]){
    const figure=text('figure','',pair),view=review[key];
    text('figcaption',label+(view?` · ${view.width}×${view.height} 格${view.downsampled?' · 缩略图':''}`:key==='before'?' · 新建地图':' · 地图已删除'),figure);
    if(view){const img=document.createElement('img');img.src=view.image;img.alt=review.id+' '+label;img.loading='lazy';figure.append(img);if(view.missing_npcs?.length)text('p',`${view.missing_npcs.length} 个 NPC 缺少可绘制资源`,figure);}
   }
  }
 }
 function showProposal(p){const importedImages=new Map(),mapLinks=[];proposal=p;const proposalId=resultId;receipt=appliedReceipts.get(proposalId)||null;$('proposal').replaceChildren();text('h3',p.summary||'修改方案',$('proposal'));for(const d of p.drafts){const section=document.createElement('section');section.className='ai-target';text('strong',d.table==='project'?'内容创作':`${d.table} · ${d.id}`,section);text('p',summarize(d),section);renderAssetReview(section,d);renderMapReview(section,d,mapLinks);const details=document.createElement('details');text('summary','查看修改前后',details);text('pre',JSON.stringify({before:d.before,after:d.value},null,2),details);section.append(details);for(const [key,label]of [['before_image','修改前'],['image','修改后预览']])if(d[key]){text('p',label,section);const img=document.createElement('img');img.src=d[key];img.alt=label;section.append(img);}$('proposal').append(section);}
 for(const note of p.notes||[])text('p',note,$('proposal'));
 if(p.drafts.length){const actions=document.createElement('div');actions.className='assistant-actions';const applyButton=button('应用整组到草稿',actions,async()=>{if(draftBusy)return;draftBusy=true;try{receipt=await apply(p.drafts);appliedReceipts.set(proposalId,receipt);for(const link of mapLinks)link.disabled=false;}finally{draftBusy=false;}forget();applyButton.hidden=true;undoButton.hidden=false;saveButton.hidden=false;if(!actions.dataset.links){for(const d of p.drafts)button(d.table==='project'?'打开内容创作':'打开 '+d.id,actions,()=>openTarget(d));actions.dataset.links='1';}$('progress').textContent='已应用到本机草稿；可以继续手工调整。';});const undoButton=button('撤销整组应用',actions,async()=>{if(draftBusy)return;draftBusy=true;try{await undo(appliedReceipts.get(proposalId));appliedReceipts.delete(proposalId);receipt=null;for(const link of mapLinks)link.disabled=true;}finally{draftBusy=false;}undoButton.hidden=saveButton.hidden=true;applyButton.hidden=false;$('progress').textContent='已恢复应用前草稿';});undoButton.hidden=!receipt;applyButton.hidden=!!receipt;const saveButton=button('保存这组当前草稿',actions,async()=>{if(draftBusy)return;draftBusy=true;let saved;try{saved=await save(p.drafts);appliedReceipts.delete(proposalId);receipt=null;}finally{draftBusy=false;}saveButton.hidden=undoButton.hidden=true;$('progress').textContent=saved?.message||'整组已保存；构建试玩后生效';});saveButton.hidden=!receipt;$('proposal').append(actions);}
 if(p.images.length){for(const r of p.images){
  const card=text('section','',$('proposal'));card.className='ai-image-request';const request=structuredClone(r);
  text('h4',r.name,card);text('p',`${r.columns}×${r.rows} 帧，目标每帧 ${r.frame_width}×${r.frame_height} 像素\n${r.prompt}`,card);
  const label=text('label','导入这项任务的 PNG',card),file=document.createElement('input');file.type='file';file.accept='image/png';file.setAttribute('aria-label',r.name+' 对应 PNG');label.append(file);
  const status=text('p','',card);status.setAttribute('role','status');
  const submit=button('按此规格导入草稿',card,async()=>{
   const image=await readPng(file.files[0]);file.disabled=true;
   try{const d=await api('image-import',{request,image});status.textContent='已保存图片草稿，帧规格和描述已保留。';importedImages.set(d.id,d);if(proposal===p)await showImages([...importedImages.values()]);}
   finally{file.disabled=false;}
  });
  submit.disabled=true;file.onchange=()=>{submit.disabled=!file.files.length;status.textContent='';};
 }button('用 ImageGen 生成这些草稿',$('proposal'),async()=>{await generate('image-generate',{requests:p.images});});}

 }
 async function readPng(file){
  if(!file||file.size>8*1024*1024)throw Error('请选择不超过 8MB 的 PNG');
  return new Promise((resolve,reject)=>{const reader=new FileReader();reader.onload=()=>resolve(reader.result);reader.onerror=()=>reject(Error('读取 PNG 失败'));reader.readAsDataURL(file);});
 }
 async function showImages(images){$('images').replaceChildren();for(const d of images){const card=document.createElement('div');card.className='ai-image';text('h3',d.name+' · 草稿',card);const img=document.createElement('img');img.alt=d.name;card.append(img);if(d.image)img.src=d.image;else api('image-draft?id='+encodeURIComponent(d.id)).then(full=>{img.src=full.image;}).catch(e=>{img.alt='预览加载失败：'+e.message;});text('p',`${d.columns}×${d.rows} 帧 · ${d.model}`,card);button('进入像素编辑器精修',card,async()=>{const full=d.image?d:await api('image-draft?id='+encodeURIComponent(d.id));await importImage(full);panel.hidden=true;});$('images').append(card);}}
 async function poll(){
   if(!job||polling)return;
   if(pollTimer)clearTimeout(pollTimer);
   const current=job;polling=true;
   try{
     const d=await api('assistant-job?id='+encodeURIComponent(current));
     if(job!==current)return;
     retries=0;
     $('progress').textContent=[d.error||d.phase,...(d.visual_previews||[]).map(v=>v.kind==='asset_overview'?`本任务附图：${v.id} · ${v.group} 总览 ${v.item_count} 项（缩略图，精灵仅首帧）`:v.kind==='sprite_sheet'?`本任务附图：${v.id} / ${v.item_id} · 全部 ${v.frame_count} 帧（从 0 编号，选中第 ${v.selected_frame+1} 帧）`:v.kind==='map'?`本任务附图：地图 ${v.id} · ${v.width}×${v.height}（提交时编辑画布，含辅助显示）`:v.kind==='scene'?`本任务附图：实际场景 · 第 ${v.frame} 帧 · ${v.width}×${v.height}${v.stale?'（已过期，请核对草稿）':'（提交时运行画面）'}`:`本任务附图：${v.id} / ${v.item_id}${Number.isInteger(v.frame)?` · 第 ${v.frame+1} 帧`:''} · ${v.width}×${v.height}（提交时的草稿）`),...(d.running?(d.diagnostics||[]).slice(-1):[]),d.persistence_error].filter(Boolean).join('\n');
     if(d.running){pollTimer=setTimeout(poll,1000);return;}
     $('send').disabled=false;$('stop').disabled=true;job=null;
     if(d.proposal){
       resultId=current;history.push({role:'assistant',content:d.proposal.summary});showProposal(d.proposal);
     }
     if(d.images)await showImages(d.images);
     if(!d.proposal&&!d.images?.length)forget();
   }catch(e){
     if(job!==current)return;
     if(e.code==='assistant_job_missing'){
       forget();job=null;$('send').disabled=false;$('stop').disabled=true;
       $('progress').textContent=e.message;
     }else{
       retries++;
       $('progress').textContent='暂时无法读取任务状态，将继续连接同一任务；不会重复生成。\n'+e.message;
       pollTimer=setTimeout(poll,Math.min(10000,1000*2**Math.min(retries,4)));
     }
   }finally{polling=false;}
 }
 async function startJob(d){
   if(pollTimer)clearTimeout(pollTimer);
   job=d.id;retries=0;remember(job);
   $('proposal').replaceChildren();$('images').replaceChildren();proposal=null;receipt=null;resultId=d.id;
   $('send').disabled=true;$('stop').disabled=false;
   await poll();
 }
 $('send').onclick=async()=>{const prompt=$('prompt').value.trim();if(!prompt||job||draftBusy||polling||sending)return;$('send').disabled=true;try{const c=await context();if($('bundle-vision').checked){if(c.table!=='assets')throw Error('请在像素素材中打开需要审阅的素材集，或取消素材集总览');c.asset_overview=true;}await generate('assistant-start',{prompt,context:c,history:history.slice(-10)});}catch(e){$('send').disabled=false;$('progress').textContent=e.message;}};
 $('stop').onclick=async()=>{try{if(job)await api('assistant-cancel',{id:job});await poll();}catch(e){$('progress').textContent=e.message;}};
 $('upload-submit').onclick=async()=>{const b=$('upload-submit');b.disabled=true;try{const f=$('upload-file').files[0];const image=await readPng(f);const request={name:$('upload-name').value,prompt:$('upload-prompt').value||`导入草稿：${f.name}`,kind:$('upload-kind').value,columns:Number($('upload-columns').value),rows:Number($('upload-rows').value),frame_width:Number($('upload-width').value),frame_height:Number($('upload-height').value)};const d=await api('image-import',{request,image});await showImages([d]);$('progress').textContent='已保存图片草稿，可进入像素编辑器精修；尚未注册为游戏素材。';upload.open=false;}catch(e){$('progress').textContent=e.message;}finally{b.disabled=false;}};
 async function loadHistory(){const ticket=++loadingHistory,box=$('jobs');box.hidden=false;box.replaceChildren();text('p','正在读取任务历史…',box);
   try{const data=await api('assistant-jobs');if(ticket!==loadingHistory)return;box.replaceChildren();const heading=text('div','',box);heading.className='assistant-actions';text('h3','最近任务',heading);button('刷新任务列表',heading,loadHistory);button('收起任务列表',heading,()=>{loadingHistory++;box.hidden=true;});
     if(!data.jobs.length){text('p','还没有保存的助手任务。',box);return;}
     const list=text('div','',box);list.className='ai-job-list';const labels={running:'运行中',stopping:'正在停止',completed:'已完成',interrupted:'已中断',cancelled:'已取消',failed:'未完成'};
     for(const row of data.jobs){const card=text('article','',list);card.className='ai-job';card.dataset.jobId=row.id;text('strong',row.title,card);text('p',`${row.kind==='imagegen'?'ImageGen':'Codex'} · ${labels[row.state]||row.state} · ${new Date(row.created*1000).toLocaleString()}`,card);text('p',row.phase,card);text('small',row.id.slice(0,8)+(row.image_count?` · ${row.image_count} 张草稿`:''),card);
       button(row.running?'继续跟踪':'查看任务结果',card,async()=>{if(draftBusy||polling||sending)throw Error('请等待当前任务或草稿操作完成');if(job&&job!==row.id)throw Error('当前任务仍在跟踪，请等待完成或先停止');if(job===row.id){$('progress').scrollIntoView({block:'nearest'});return;}history=[];$('prompt').value='';await startJob({id:row.id});box.hidden=true;$('proposal').scrollIntoView({block:'nearest'});});
     }
   }catch(e){if(ticket===loadingHistory){box.replaceChildren();text('p','任务历史暂时无法读取：'+e.message,box);button('重试任务列表',box,loadHistory);}}
 }
 $('history').onclick=loadHistory;
 $('gallery').onclick=async()=>{try{const ds=await api('image-drafts');await showImages(ds);if(!ds.length)$('images').textContent='还没有图像草稿。';}catch(e){$('progress').textContent=e.message;}};
 document.addEventListener('keydown',e=>{if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='j'){e.preventDefault();toggle();}if(e.key==='Escape'&&!panel.hidden)panel.hidden=true;});
 try{
   const pending=sessionStorage.getItem(pendingKey);
   if(pending){
     sending=true;$('send').disabled=true;
     requestStorage('readonly',pending).then(request=>{
       if(!request)throw Error('在途请求缓存缺失，请从任务历史核查结果；请勿重复发起生成。');
       $('prompt').value=request.prompt||'';history=request.history||[];return dispatch(request);
     }).catch(e=>{$('progress').textContent=e.message;});
     return {toggle};
   }
   const saved=JSON.parse(sessionStorage.getItem(jobKey)||'null');
   if(saved&&typeof saved.id==='string'&&saved.id.length<=128){
     $('prompt').value=typeof saved.prompt==='string'?saved.prompt:'';
     history=Array.isArray(saved.history)?saved.history.slice(-10):[];
     startJob({id:saved.id});
   }
 }catch{forget();}
 return {toggle};
}
