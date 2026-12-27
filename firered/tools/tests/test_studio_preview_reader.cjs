const fs=require('node:fs'),assert=require('node:assert/strict');
(async()=>{
 const {createPreviewReader}=await import('data:text/javascript;base64,'+fs.readFileSync('firered/crates/firered-web/web/studio/preview-reader.js').toString('base64'));
 const operations=[{table:'texts',id:'Greeting',value:'old'}],calls=[];let version='A';
 const read=createPreviewReader(async(path,body)=>{calls.push({path,body});return {revision:version,value:'ok'};},operations);
 operations[0].value='changed';await read('authoring-record',{operations:[],table:'texts',id:'Greeting'});
 assert.equal(calls[0].body.operations[0].value,'old');calls[0].body.operations[0].value='mutated request';
 await read('authoring-maps-preview');assert.equal(calls[1].body.operations[0].value,'old');
 version='B';await assert.rejects(()=>read('authoring-records'),/内容已变化/);version='A';const count=calls.length;
 await assert.rejects(()=>read('authoring-events-preview'),/内容已变化/);assert.equal(calls.length,count);
 const missing=createPreviewReader(async()=>({}),[]);await assert.rejects(()=>missing('authoring-record'),/缺少项目版本/);
 const parallel=[];const race=createPreviewReader(()=>new Promise(resolve=>parallel.push(resolve)),[]);
 const one=race('authoring-record'),two=race('authoring-maps-preview');parallel[1]({revision:'B'});await two;parallel[0]({revision:'A'});await assert.rejects(()=>one,/内容已变化/);
 const fresh=createPreviewReader(async()=>({revision:'B'}),[]);await fresh('authoring-record');
 await assert.rejects(()=>fresh('asset?id=old'),/版本化/);await createPreviewReader(async()=>({commands:[]}),[])('animation-preview',{steps:[]});
 console.log('Preview reader: frozen operations, stable revision, concurrent mismatch, poisoned reader and independent retry passed.');
})().catch(e=>{console.error(e);process.exit(1)});
