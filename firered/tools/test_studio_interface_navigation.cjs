const assert=require('node:assert/strict');
const fs=require('node:fs');
(async()=>{
 const file='firered/crates/firered-web/web/studio/interface-editor.js';
 const source=fs.readFileSync(file,'utf8').replace(/^import .*\n/,'');
 const {interfaceFocus:focus,interfaceButtonEnabled:enabled,interfaceText:text,interfaceListTop:top,interfaceButtonRect:rect}=await import('data:text/javascript;base64,'+Buffer.from(source).toString('base64'));
 const buttons=[[110,90],[10,20],[110,20],[10,90]].map(([x,y])=>({x,y,width:80,height:24}));
 for(const [current,dir,want]of [[1,'right',2],[1,'down',3],[0,'up',2],[0,'left',3],[0,'right',0],[1,'up',1]])assert.equal(focus(buttons,current,dir,'spatial'),want);
 assert.equal(focus(buttons.slice(0,1),0,'down','spatial'),0);
 assert.equal(focus(buttons,3,'down'),0);assert.equal(focus(buttons,0,'left'),3);
 // A farther same-row target wins over a closer diagonal target.
 const uneven=[{x:0,y:0,width:20,height:20},{x:25,y:21,width:20,height:20},{x:100,y:0,width:20,height:20}];
 assert.equal(focus(uneven,0,'right','spatial'),2);
 assert.equal(focus(uneven.slice(0,2),0,'right','spatial'),1);
 buttons[2].disabled=true;assert.equal(focus(buttons,1,'right','spatial'),0);assert.equal(focus(buttons,1,'down','list'),3);
 const flag={condition:{kind:'flag',id:'FLAG_READY',value:true}};assert.equal(enabled(flag),false);assert.equal(enabled(flag,{FLAG_READY:true}),true);
 for(const [op,want]of [['eq',true],['ne',false],['ge',true],['le',true]])assert.equal(enabled({condition:{kind:'var',id:'VAR_PROGRESS',op,value:3}},{},{VAR_PROGRESS:3}),want);
 assert.equal(enabled({condition:{kind:'var',id:'VAR_PROGRESS',op:'ge',value:3}}),false);
 assert.equal(text({text:'COUNT: ',binding:{var:'VAR_COUNT',suffix:' / 9'}},{VAR_COUNT:3}),'COUNT: 3 / 9');assert.equal(text({text:'COUNT: ',binding:{var:'VAR_COUNT',suffix:''}}),'COUNT: 0');assert.equal(text({text:'STATIC'}),'STATIC');
 const layout={x:20,y:20,width:200,row_height:24,rows:3};assert.equal(top(layout,20,18),16);assert.equal(top(layout,20,0,16),0);assert.equal(top(layout,2,1,9),0);assert.equal(rect(buttons[0],15,layout,16),null);assert.deepEqual(rect(buttons[0],18,layout,16),{...buttons[0],x:20,y:68,width:200,height:24});assert.equal(buttons[0].x,110);
 console.log('Spatial grid, edges, single button, irregular alignment, diagonal fallback and legacy wrap passed.');
})().catch(e=>{console.error(e);process.exit(1);});
