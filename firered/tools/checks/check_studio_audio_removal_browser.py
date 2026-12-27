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
 with tempfile.TemporaryDirectory(prefix='studio-audio-browser-') as temp:
  root=Path(temp)/'firered';(root/'assets').mkdir(parents=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('crates','docs'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name=='editor':shutil.copytree(source,root/'assets'/source.name)
   elif source.name in studio.studio_species.FILES:shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:content.save_batch(content.preview(dict(operations=[op('audio.import','MUS_STUDIO_RUNTIME',**args()),op('audio.import','SE_STUDIO_RUNTIME',**args('sfx')),op('audio.import','MUS_STUDIO_KEEP',**args()),op('record.patch','species:PIKACHU',path=['cry'],value='SE_STUDIO_RUNTIME'),op('map.settings','PalletTown',changes={'music':'MUS_STUDIO_RUNTIME'})]))['drafts'])
  finally:studio.ROOT=original
  wav=out/'replacement.wav';wav.write_bytes(base64.b64decode(replacement()));log=open(out/'server.log','w');server=subprocess.Popen([sys.executable,'-u','-c',"from studio_server import Handler;from http.server import ThreadingHTTPServer;s=ThreadingHTTPServer(('127.0.0.1',0),Handler);print(s.server_port,flush=True);s.serve_forever()"],cwd=root/'tools',stdout=subprocess.PIPE,stderr=log,text=True)
  try:
   port=int(server.stdout.readline().strip());result=subprocess.run(['node',str(original/'tools/tests/test_studio_audio_removal_browser.cjs')],env={**os.environ,'STUDIO_URL':f'http://127.0.0.1:{port}','STUDIO_AUDIO_EDIT_OUTPUT':str(out),'STUDIO_AUDIO_REPLACEMENT':str(wav),'STUDIO_AUDIO_PROPOSAL':str(a.proposal.resolve()) if a.proposal else ''});assert result.returncode==0
   assert before==hashes(original)
  finally:server.terminate();server.wait(timeout=10);log.close()
if __name__=='__main__':main()
