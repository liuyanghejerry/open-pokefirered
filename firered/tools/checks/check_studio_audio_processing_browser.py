"""Isolated real server/browser check for authored audio editing."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,os,shutil,subprocess,sys,tempfile,json
from pathlib import Path
import firered_studio as studio,studio_content_tools as content
from test_studio_audio_import import args,op
from check_studio_assistant_audio_edit import replacement
from check_studio_assistant_world import hashes
import base64

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--proposal',type=Path);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=True);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-audio-processing-browser-') as temp:
  root=Path(temp)/'firered';(root/'assets').mkdir(parents=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('crates','docs'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name=='editor':shutil.copytree(source,root/'assets'/source.name)
   elif source.name in studio.studio_species.FILES:shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:content.save_batch(content.preview(dict(operations=[op('audio.import','MUS_STUDIO_RUNTIME',**args()),op('audio.import','SE_STUDIO_RUNTIME',**args('sfx')),op('record.patch','species:PIKACHU',path=['cry'],value='SE_STUDIO_RUNTIME'),op('map.settings','PalletTown',changes={'music':'MUS_STUDIO_RUNTIME'})]))['drafts'])
  finally:studio.ROOT=original
  wav=out/'replacement.wav';wav.write_bytes(base64.b64decode(replacement()));log=open(out/'server.log','w');server=subprocess.Popen([sys.executable,'-u','-c',"from studio_server import Handler;from http.server import ThreadingHTTPServer;s=ThreadingHTTPServer(('127.0.0.1',0),Handler);print(s.server_port,flush=True);s.serve_forever()"],cwd=root/'tools',stdout=subprocess.PIPE,stderr=log,text=True)
  try:
   port=int(server.stdout.readline().strip());result=subprocess.run(['node',str(original/'tools/tests/test_studio_audio_processing_browser.cjs')],env={**os.environ,'STUDIO_URL':f'http://127.0.0.1:{port}','STUDIO_AUDIO_EDIT_OUTPUT':str(out),'STUDIO_AUDIO_REPLACEMENT':str(wav),'STUDIO_AUDIO_PROPOSAL':str(a.proposal.resolve()) if a.proposal else ''});assert result.returncode==0
   # A legitimate replacement carries old and new PCM in its review draft.
   # Verify a >4 MiB JSON save, which the old general API limit rejected.
   import io,wave,struct
   from urllib.request import build_opener,ProxyHandler,Request
   http=build_opener(ProxyHandler({}));base=f'http://127.0.0.1:{port}'
   def post(endpoint,value):
    raw=json.dumps(value).encode();response=http.open(Request(base+'/api/studio/'+endpoint,data=raw,headers={'Content-Type':'application/json'}),timeout=30);return json.load(response),len(raw)
   def pcm(value):
    out_wav=io.BytesIO()
    with wave.open(out_wav,'wb') as writer:writer.setnchannels(1);writer.setsampwidth(2);writer.setframerate(12000);writer.writeframes(struct.pack('<h',value)*800000)
    return base64.b64encode(out_wav.getvalue()).decode()
   first,_=post('content-preview',dict(plan=dict(operations=[op('audio.import','MUS_STUDIO_LARGE',kind='bgm',wav_base64=pcm(1200),loop_start_frame=0)])));post('content-save',dict(drafts=first['drafts']))
   second,_=post('content-preview',dict(plan=dict(operations=[op('audio.replace','MUS_STUDIO_LARGE',wav_base64=pcm(-1200),loop_start_frame=10)])));_,size=post('content-save',dict(drafts=second['drafts']));assert size>4*1024*1024
   record=json.load(http.open(base+'/api/studio/content?table=audio&id=MUS_STUDIO_LARGE'));assert record['value']['frames']==800000 and record['value']['loop_start_frame']==10
   p=out/'report.json';report=json.loads(p.read_text());report['large_replacement_save_bytes']=size;report['large_pcm_frames']=800000;p.write_text(json.dumps(report,indent=2)+'\n');assert before==hashes(original)
  finally:server.terminate();server.wait(timeout=10);log.close()
if __name__=='__main__':main()
