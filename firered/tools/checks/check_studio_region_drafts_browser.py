"""Read-only full backend preview of browser-local map/event/pixel snapshots."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,sys,tempfile
from pathlib import Path
import firered_studio as studio
from check_studio_assistant_script_catalog import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--proposal',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-region-browser-') as temp:
  root=Path(temp)/'firered';(root/'assets').mkdir(parents=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  initial=hashes(root)
  with (out/'server.log').open('w') as log:
   server=subprocess.Popen([sys.executable,'-u','-c',"from studio_server import Handler;from http.server import ThreadingHTTPServer;s=ThreadingHTTPServer(('127.0.0.1',0),Handler);print(s.server_port,flush=True);s.serve_forever()"],cwd=root/'tools',stdout=subprocess.PIPE,stderr=log,text=True)
   try:
    port=int(server.stdout.readline().strip());result=subprocess.run(['node',str(original/'tools/tests/test_studio_region_drafts_browser.cjs')],env={**os.environ,'STUDIO_URL':f'http://127.0.0.1:{port}','STUDIO_REGION_OUTPUT':str(out),'STUDIO_REGION_PROPOSAL':str(a.proposal.resolve())});assert result.returncode==0
   finally:server.terminate();server.wait(timeout=10)
  assert initial==hashes(root)
 assert before==hashes(original)
 report=json.loads((out/'report.json').read_text());report['source_assets_unchanged']=True;report['isolated_backend_assets_unchanged']=True;(out/'report.json').write_text(json.dumps(report,indent=2)+'\n')
if __name__=='__main__':main()
