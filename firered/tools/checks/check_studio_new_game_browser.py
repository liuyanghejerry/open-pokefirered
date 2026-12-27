"""Manual and actual Codex new-game configuration authoring against an isolated backend."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,sys,tempfile
from pathlib import Path
import firered_studio as studio
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--proposal',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);captions={n:(original/'assets'/n).read_bytes() for n in ['pokedex.json','move_anims.json','editor/abilities.json','items.json','trainers.json','item_icons.json','prizes.json','scripts/objects.json','text/lines.json','editor/new-game.json','editor/map-layouts.json','editor/tilesets.json',*studio.studio_species.FILES]}
 with tempfile.TemporaryDirectory(prefix='studio-ferry-browser-') as temp:
  root=Path(temp)/'firered';(root/'assets').mkdir(parents=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in (*studio.studio_species.FILES,'move_anims.json','items.json','trainers.json','item_icons.json','prizes.json'):shutil.copy2(source,root/'assets'/source.name)
   elif source.name=='heal_locations.json':shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  with (out/'server.log').open('w') as log:
   server=subprocess.Popen([sys.executable,'-u','-c',"from studio_server import Handler;from http.server import ThreadingHTTPServer;s=ThreadingHTTPServer(('127.0.0.1',0),Handler);print(s.server_port,flush=True);s.serve_forever()"],cwd=root/'tools',stdout=subprocess.PIPE,stderr=log,text=True)
   try:
    port=int(server.stdout.readline().strip());result=subprocess.run(['node',str(original/'tools/tests/test_studio_new_game_browser.cjs')],env={**os.environ,'STUDIO_URL':f'http://127.0.0.1:{port}','STUDIO_FERRY_OUTPUT':str(out),'STUDIO_FERRY_PROPOSAL':str(a.proposal.resolve())});assert result.returncode==0
   finally:server.terminate();server.wait(timeout=10)
 assert before==hashes(original);assert all((original/'assets'/n).read_bytes()==v for n,v in captions.items())
if __name__=='__main__':main()
