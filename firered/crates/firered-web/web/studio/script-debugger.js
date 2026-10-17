import {flowView} from './script-flow.js';
export function createScriptDebugger({frame, host}) {
  let session='', serial=0, timer=null, connected=false, busy=false, points=[];
  const pending=new Map();
  let sourceEntry=null, sourceLoad=0, lastData=null;
  const el=(tag,text)=>{const n=document.createElement(tag);if(text)n.textContent=text;return n;};
  const title=el('h2','剧情运行调试');
  const status=el('p','打开试玩后，点击连接。只调试已构建的游戏内容。');status.role='status';
  const controls=el('div');controls.className='debug-controls';
  const watch=el('input');watch.placeholder='VAR_RESULT, FLAG_…';watch.setAttribute('aria-label','监视变量与开关');
  const entry=el('input');entry.setAttribute('aria-label','断点入口脚本');entry.placeholder='入口脚本';
  const label=el('input');label.setAttribute('aria-label','断点标签');label.placeholder='标签（留空同入口）';
  const index=el('input');index.type='number';index.min='1';index.value='1';index.setAttribute('aria-label','断点指令序号');
  const list=el('div'), state=el('pre'), history=el('ol');
  const source=el('details'), sourceBody=el('div');
  source.className='debug-source';source.append(el('summary','当前构建脚本 / 流程图'),sourceBody);
  function highlight(data){
    const pos=data?.active?.entry===sourceEntry?data.active.stack.at(-1):null;
    for(const n of sourceBody.querySelectorAll('[data-debug-label]'))
      n.classList.toggle('debug-current',!!pos&&n.dataset.debugLabel===pos[0]&&Number(n.dataset.debugIndex)===pos[1]);
    for(const n of sourceBody.querySelectorAll('.script-flow-node'))
      n.classList.toggle('debug-current',!!pos&&n.dataset.label===pos[0]);
  }
  async function showSource(root, position=null){
    source.open=true;
    if(sourceEntry!==root){
      const ticket=++sourceLoad,sessionAtStart=session;
      sourceEntry=null;
      sourceBody.textContent='读取当前游戏构建中的脚本…';
      const record=await request({cmd:'get_script_source',entry:root});
      if(ticket!==sourceLoad||sessionAtStart!==session)return;
      sourceEntry=root;sourceBody.replaceChildren(el('p','这是试玩中实际执行的已构建版本。修改编辑表单后需保存并构建才能生效。'));
      sourceBody.append(flowView({record,entry:root,readOnly:true,onSelect:(label,index)=>locate(label,index)}));
      for(const [name,rows] of Object.entries(record.stmts)){
        const box=el('section');box.append(el('h3',name));
        rows.forEach(([cmd,args],i)=>{
          const line=el('div');line.dataset.debugLabel=name;line.dataset.debugIndex=i;line.className='debug-source-line';
          line.append(el('code',`${i+1}. ${cmd} ${args.join(' ')}`),button('此处设断点',async()=>{
            const point=[root,name,i];
            if(!points.some(p=>JSON.stringify(p)===JSON.stringify(point)))await setPoints([...points,point]);
          }));box.append(line);
        });sourceBody.append(box);
      }
    }
    highlight(lastData);
    if(position)locate(...position);
  }
  function locate(label,index){
    for(const n of sourceBody.querySelectorAll('[data-debug-label]'))
      n.classList.toggle('debug-selected',n.dataset.debugLabel===label&&Number(n.dataset.debugIndex)===index);
    const row=[...sourceBody.querySelectorAll('[data-debug-label]')].find(n=>n.dataset.debugLabel===label&&Number(n.dataset.debugIndex)===index);
    row?.scrollIntoView({block:'nearest'});
  }
  state.className='debug-state';history.className='debug-history';
  function button(text,action){const b=el('button',text);b.onclick=async()=>{b.disabled=true;try{await action();}catch(e){status.textContent=e.message;}finally{b.disabled=false;}};return b;}
  function request(request) {
    if(!session) return Promise.reject(Error('请先打开试玩'));
    const id=String(++serial);
    return new Promise((resolve,reject)=>{
      const timeout=setTimeout(()=>{pending.delete(id);reject(Error('试玩未响应，请等待加载完成或刷新试玩'));},4000);
      pending.set(id,{resolve,reject,timeout});
      frame.contentWindow.postMessage({type:'firered-script-debug',session,id,request},location.origin);
    });
  }
  window.addEventListener('message',e=>{
    const d=e.data;
    if(e.origin!==location.origin||e.source!==frame.contentWindow||d?.session!==session||d?.type!=='firered-script-debug-result')return;
    const p=pending.get(d.id);if(!p)return;pending.delete(d.id);clearTimeout(p.timeout);
    if(d.error)p.reject(Error(d.error));else p.resolve(d.data);
  });
  function render(data) {
    lastData=data;highlight(data);
    status.textContent=data.advance_pending==='over'?'正在步过（游戏等待条件仍有效）':data.advance_pending==='out'?'正在步出（游戏等待条件仍有效）':data.step_pending?'单步等待中':data.paused?'脚本已暂停':data.active?'脚本运行中':'已连接 · 暂无活动脚本';
    const active=data.active;
    const lines=active ? ['入口：'+active.entry, ...active.stack.map(([name,pc],i)=>`调用层 ${i+1}：${name} · 第 ${pc+1} 条`),
      active.delay ? `延时剩余：${active.delay} 帧` : active.waiting ? '等待游戏事件完成' : '下一条指令就绪'] : ['暂无活动脚本'];
    lines.push('', '监视值', ...Object.entries(data.watch||{}).map(([name,value])=>`${name} = ${value}`));
    state.textContent=lines.join('\n');
    history.replaceChildren();
    for(const row of (data.entries||[]).slice(-40).reverse()){
      const at=row.before_stack?.at(-1);
      const item=el('li',`#${row.sequence} ${at?.[0]||row.entry} : ${(at?.[1]??0)+1} · ${row.command||'退栈'} ${(row.args||[]).join(' ')} → ${row.result}${row.branch_taken===null?'':row.branch_taken?' · 条件成立':' · 条件不成立'}`);
      const changes=Object.entries(row.after||{}).filter(([k,v])=>v!==row.before?.[k]);
      if(changes.length)item.append(el('div',changes.map(([k,v])=>`${k}: ${row.before[k]} → ${v}`).join('；')));
      if(at)item.append(button('查看执行指令',()=>showSource(row.entry,at)));
      history.append(item);
    }
  }
  async function poll(){if(!connected||busy)return;busy=true;try{render(await request({cmd:'get_script_trace'}));}catch(e){connected=false;status.textContent=e.message;}finally{busy=false;}}
  function startPoll(){clearInterval(timer);timer=setInterval(poll,500);}
  async function connect(){
    render(await request({cmd:'script_trace',enabled:true,watch:watch.value.split(/[\s,，]+/).filter(Boolean)}));
    render(await request({cmd:'script_breakpoints',points}));
    connected=true;startPoll();
  }
  controls.append(button('连接 / 更新监视',connect),watch,button('定位当前指令',async()=>{
    const data=await request({cmd:'get_script_trace'});render(data);
    if(!data.active)throw Error('暂无活动脚本，可从执行历史查看');
    await showSource(data.active.entry,data.active.stack.at(-1));
  }));
  for(const [name,action] of [['暂停','pause'],['单步','step'],['步过','step_over'],['步出','step_out'],['继续','continue']])
    controls.append(button(name,async()=>render(await request({cmd:'script_control',action}))));
  async function setPoints(next){const data=await request({cmd:'script_breakpoints',points:next});points=next;render(data);drawPoints();}
  function drawPoints(){list.replaceChildren();points.forEach((p,i)=>{const row=el('div',`${p[0]} / ${p[1]} · 第 ${p[2]+1} 条 `);row.append(button('移除断点',()=>setPoints(points.filter((_,j)=>i!==j))));list.append(row);});}
  const breakbar=el('div');breakbar.className='debug-controls';
  breakbar.append(entry,label,index,button('添加断点',async()=>{
    const root=entry.value.trim(),target=label.value.trim()||root,pc=Number(index.value)-1;
    if(!root||!Number.isInteger(pc)||pc<0)throw Error('填写入口脚本与有效指令序号');
    const point=[root,target,pc];
    if(points.some(p=>JSON.stringify(p)===JSON.stringify(point)))return;
    await setPoints([...points,point]);
  }));
  host.append(title,status,controls,breakbar,list,state,source,history);
  return {
    reset(){
      clearInterval(timer);connected=false;busy=false;
      for(const p of pending.values()){clearTimeout(p.timeout);p.reject(Error('试玩已刷新'));}pending.clear();
      sourceLoad++;sourceEntry=null;lastData=null;sourceBody.replaceChildren();source.open=false;
      session=crypto.randomUUID();state.textContent='';history.replaceChildren();status.textContent='等待试玩加载，完成后点击连接。';
      return session;
    },
    async close(){
      connected=false;clearInterval(timer);
      try{if(session)await request({cmd:'script_control',action:'detach'});}
      catch(e){status.textContent=e.message;frame.src='about:blank';session='';}
    },
    reopen(){status.textContent='点击连接以开始调试。';}
  };
}
