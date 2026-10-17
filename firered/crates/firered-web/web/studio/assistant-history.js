// Per-tab conversation context. Editing drafts and job/proposal recovery have
// separate storage and lifecycles; clearing chat must never clear those.
export const HISTORY_KEY='firered.studio.assistant-history.v1';
export const HISTORY_LIMITS={messages:20,characters:120000,entry:60000};
const clipped='\n[历史内容过长，已省略后续部分]';
export const PLAN_MARKER='\n\n[历史方案操作；不代表已应用或保存，实际状态以当前编辑上下文为准]\n';
export function proposalHistoryContent(proposal,plan){
 const summary=[proposal.summary||'修改方案已就绪。',...(proposal.notes||[])].filter(Boolean).join('\n');
 return summary+(Array.isArray(plan?.operations)?PLAN_MARKER+JSON.stringify({operations:plan.operations}):'');
}
function bounded(messages){
 const out=[];
 for(const value of Array.isArray(messages)?messages:[]){
  if(!value||!['user','assistant'].includes(value.role)||typeof value.content!=='string'||!value.content.trim())continue;
  const entry={role:value.role,content:value.content.length>HISTORY_LIMITS.entry?value.content.slice(0,HISTORY_LIMITS.entry-clipped.length)+clipped:value.content};
  for(const key of ['key','job','state'])if(typeof value[key]==='string'&&value[key].length<=128)entry[key]=value[key];
  const existing=entry.key?out.findIndex(e=>e.key===entry.key):-1;
  if(existing>=0)out[existing]=entry;else out.push(entry);
 }
 while(out.length>HISTORY_LIMITS.messages||out.reduce((n,e)=>n+e.content.length,0)>HISTORY_LIMITS.characters)out.shift();
 return out;
}
export function createAssistantHistory(storage){
 let messages=[],ignored=[],persistent=Boolean(storage);
 let raw;try{raw=storage?.getItem(HISTORY_KEY);}catch{persistent=false;}
 try{const saved=JSON.parse(raw||'null');if(saved?.version===1){messages=bounded(saved.messages);ignored=Array.isArray(saved.ignored_jobs)?saved.ignored_jobs.filter(j=>typeof j==='string'&&j.length<=128).slice(-20):[];}}catch{}
 const persist=()=>{try{storage.setItem(HISTORY_KEY,JSON.stringify({version:1,messages,ignored_jobs:ignored}));persistent=true;}catch{persistent=false;}};
 return {
  entries:()=>messages.map(e=>({...e})),
  context:()=>messages.slice(-10).map(({role,content})=>({role,content})),
  persistent:()=>persistent,
  add(entry){if(entry.job&&ignored.includes(entry.job))return;messages=bounded([...messages,entry]);persist();},
  clear(jobs=[]){messages=[];ignored=[...new Set([...ignored,...jobs.filter(j=>typeof j==='string'&&j.length<=128)])].slice(-20);persist();},
 };
}
