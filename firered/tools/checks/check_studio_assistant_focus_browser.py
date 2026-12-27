"""Exercise pending linked art through the real UI in an owned disposable game."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,sys,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_linked_resource_fixture as fixture
from check_studio_linked_runtime import digest

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--replay',type=Path);p.add_argument('--browser-script',default='test_studio_assistant_focus_browser.cjs');p.add_argument('--plan',type=Path);p.add_argument('--own-johto',action='store_true');a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=digest(original)
 with tempfile.TemporaryDirectory(prefix='studio-linked-resources-') as tmp:
  root=Path(tmp)/'firered';(root/'assets').mkdir(parents=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));shutil.copytree(original/'crates',root/'crates');(root/'docs').symlink_to(original/'docs')
  for source in (original/'assets').iterdir():
   target=root/'assets'/source.name
   if source.name in ('editor','scripts','text','maps') or (a.own_johto and source.name=='johto'):shutil.copytree(source,target)
   elif source.name in (*studio.studio_species.FILES,'items.json','item_icons.json','move_anims.json','trainers.json','credits.json','credits_timeline.json','credits_playback.json'):shutil.copy2(source,target)
   else:target.symlink_to(source)
  studio.ROOT=root
  try:
   plan=json.loads(a.plan.read_text()) if a.plan else fixture.plan();proposal=content.preview(plan);(out/'input.json').write_text(json.dumps(dict(drafts=proposal['drafts'],proposal=proposal)))
  finally:studio.ROOT=original
  with (out/'server.log').open('w') as log:
   server=subprocess.Popen([sys.executable,'-u','-c',"from studio_server import Handler;from http.server import ThreadingHTTPServer;s=ThreadingHTTPServer(('127.0.0.1',0),Handler);print(s.server_port,flush=True);s.serve_forever()"],cwd=root/'tools',stdout=subprocess.PIPE,stderr=log,text=True)
   try:
    port=int(server.stdout.readline().strip());result=subprocess.run(['node',str(original/'tools'/a.browser_script)],env={**os.environ,'STUDIO_URL':f'http://127.0.0.1:{port}','STUDIO_FOCUS_OUTPUT':str(out),**({'STUDIO_FOCUS_REPLAY':str(a.replay.resolve())} if a.replay else {})});assert result.returncode==0
   finally:server.terminate();server.wait(timeout=10)
 assert before==digest(original);report=json.loads((out/'report.json').read_text());report['source_assets_unchanged']=True;(out/'report.json').write_text(json.dumps(report,indent=2)+'\n')
if __name__=='__main__':main()
