const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');const assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch(),context=await browser.newContext(),a=await context.newPage(),b=await context.newPage();try{
 const key='firered.studio.draft.v1.texts.RelatedTest';for(const p of [a,b])await p.goto('http://127.0.0.1:8080/studio/');
 await a.evaluate(async key=>{const s=await import('/studio/project-draft.js');await s.readEditorDraft(key);await s.writeEditorDraft(key,{revision:'fixture',value:{text:'Initial',large:'x'.repeat(1100000)},history:{undo:[{text:'Before',large:'x'.repeat(1100000)}],redo:[]}});},key);
 const open=p=>p.evaluate(async()=>{const {relatedEditor}=await import('/studio/related.js');document.body.replaceChildren(relatedEditor({table:'texts',id:'RelatedTest',label:'测试对话',revision:'fixture',path:['text'],value:{text:'Source',large:''}},async(path,data)=>{window.sent=data;return new Promise(resolve=>window.finishSave=resolve);},()=>window.callback=true));});
 for(const p of [a,b]){await open(p);await p.waitForFunction(()=>!document.querySelector('.related-editor').inert);assert.equal(await p.getByLabel('备用文本（脚本对话见下方关联内容）',{exact:true}).inputValue(),'Initial');}
 const field=p=>p.getByLabel('备用文本（脚本对话见下方关联内容）',{exact:true});
 await field(a).fill('Page A');await field(a).blur();await a.waitForFunction(()=>!document.querySelector('.related-editor button').disabled);
 await field(b).fill('Page B');await field(b).blur();await b.getByText(/草稿未持久化/).waitFor();assert.equal(await b.getByRole('button',{name:'保存测试对话',exact:true}).isDisabled(),true);
 const read=()=>a.evaluate(async key=>(await import('/studio/project-draft.js')).readEditorDraft(key,{observe:false}),key);assert.equal((await read()).value.text,'Page A');
 await b.screenshot({path:'/tmp/studio-related-conflict.png'});
 const download=b.waitForEvent('download');await b.getByRole('button',{name:'导出关联草稿'}).click();const exported=JSON.parse(require('node:fs').readFileSync(await(await download).path(),'utf8'));assert.equal(exported.value.text,'Page B');
 await a.getByRole('button',{name:'保存测试对话',exact:true}).click();await a.waitForFunction(()=>!!window.sent);await field(a).fill('After submit');await field(a).blur();await a.evaluate(()=>finishSave({revision:'saved-fixture'}));await a.getByText(/新草稿已保留/).waitFor();
 assert.equal((await read()).value.text,'After submit');assert.equal(await a.evaluate(()=>sent.value.text),'Page A');assert.equal(await a.evaluate(()=>!!window.callback),false);
 await a.getByRole('button',{name:'撤销关联修改'}).click();await a.waitForFunction(()=>!document.querySelector('.related-editor button').disabled);assert.equal((await read()).value.text,'Page A');
 await a.evaluate(()=>{window.sent=null;});await a.getByRole('button',{name:'保存测试对话',exact:true}).click();await a.waitForFunction(()=>!!window.sent);await a.evaluate(()=>finishSave({revision:'saved-fixture'}));await a.getByText('关联内容已保存',{exact:true}).waitFor();assert.equal(await read(),null);assert.equal(await a.evaluate(()=>callback),true);
 console.log('Related editor: IndexedDB/history restoration, real field edits, stale-tab rejection/export, in-flight edit preserved, undo and normal save cleanup/callback verified; fixture API, no source writes.');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
