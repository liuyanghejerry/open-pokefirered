"""Live isolated Studio, with no mocked saves or authoritative asset changes."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,sys,tempfile
from pathlib import Path
import firered_studio as studio
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--proposal',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-ability-damage-browser-') as temp:
  root=Path(temp)/'firered';(root/'assets').mkdir(parents=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  (root/'crates').symlink_to(original/'crates');(root/'docs').symlink_to(original/'docs')
  for source in (original/'assets').iterdir():
   if source.name=='editor':shutil.copytree(source,root/'assets'/source.name)
   elif source.name=='pokedex.json':shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  with (out/'server.log').open('w') as log:
   server=subprocess.Popen([sys.executable,'-u','-c',"from studio_server import Handler;from http.server import ThreadingHTTPServer;s=ThreadingHTTPServer(('127.0.0.1',0),Handler);print(s.server_port,flush=True);s.serve_forever()"],cwd=root/'tools',stdout=subprocess.PIPE,stderr=log,text=True)
   try:
    port=int(server.stdout.readline().strip());result=subprocess.run(['node',str(original/'tools/tests/test_studio_ability_damage_browser.cjs')],env={**os.environ,'STUDIO_URL':f'http://127.0.0.1:{port}','STUDIO_DAMAGE_OUTPUT':str(out),'STUDIO_DAMAGE_PROPOSAL':str(a.proposal.resolve())});assert result.returncode==0
   finally:server.terminate();server.wait(timeout=10)
 assert before==hashes(original)
if __name__=='__main__':main()
