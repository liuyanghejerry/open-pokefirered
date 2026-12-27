const assert=require('node:assert/strict');
const fs=require('node:fs');
(async()=>{
 const source=fs.readFileSync(require('node:path').join(require('node:path').dirname(__dirname),'../crates/firered-web/src/web_audio.js'),'utf8');
 const audio=await import('data:text/javascript;base64,'+Buffer.from(source).toString('base64'));
 for(const kind of ['cry','sfx','music']){
  const key=`preview-${kind}:1:12`;
  audio.register(key,new Int16Array([1,-1]),2,8000);audio.retain_buffer(key);audio.retain_buffer(key);
  audio.release_buffer(key);assert(audio.has_buffer(key),'other owner retains '+kind);
  audio.release_buffer(key);assert(!audio.has_buffer(key),'last owner releases '+kind);
  audio.release_buffer(key);assert(!audio.has_buffer(key),'repeat release is harmless');
 }
 audio.register('song:12',new Int16Array([1]),1,8000);audio.retain_buffer('song:12');audio.release_buffer('song:12');assert(audio.has_buffer('song:12'));
 console.log('Owned cry/sound/music cache refcounts and native cache preservation passed.');
})().catch(e=>{console.error(e);process.exit(1)});
