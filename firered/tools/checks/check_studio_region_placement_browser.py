"""Unplaced real Codex map draft: manual placement, focus, undo and workspace save in full Studio."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,sys,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_regions as regions
from check_studio_assistant_script_catalog import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--proposal',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-region-placement-') as tmp:
  root=Path(tmp)/'firered';(root/'assets').mkdir(parents=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));shutil.copytree(original/'crates',root/'crates');(root/'docs').symlink_to(original/'docs')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','maps'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   native=regions.read()['value'];proposal=content.preview(json.loads(a.proposal.read_text())['plan']);(out/'proposal.json').write_text(json.dumps(proposal,ensure_ascii=False));initial=hashes(root)
  finally:studio.ROOT=original
  with (out/'server.log').open('w') as log:
   server=subprocess.Popen([sys.executable,'-u','-c',"from studio_server import Handler;from http.server import ThreadingHTTPServer;s=ThreadingHTTPServer(('127.0.0.1',0),Handler);print(s.server_port,flush=True);s.serve_forever()"],cwd=root/'tools',stdout=subprocess.PIPE,stderr=log,text=True)
   try:
    port=int(server.stdout.readline().strip());result=subprocess.run(['node',str(original/'tools/tests/test_studio_region_placement_browser.cjs')],env={**os.environ,'STUDIO_URL':f'http://127.0.0.1:{port}','STUDIO_REGION_OUTPUT':str(out),'STUDIO_REGION_PROPOSAL':str(out/'proposal.json')});assert result.returncode==0
   finally:server.terminate();server.wait(timeout=10)
  assert initial!=hashes(root)
  studio.ROOT=root
  try:
   saved=regions.read()['value'];assert saved['links']==native['links'];assert sum('Custom_AI_Placed' in r['positions'] for r in saved['regions'])==1
   assert next(r for r in saved['regions'] if r['id']=='johto')['positions']['Custom_AI_Placed']==dict(x=4000,y=-20)
   for r in native['regions']:
    after=next(v for v in saved['regions'] if v['id']==r['id']);assert all(after['positions'][name]==pos for name,pos in r['positions'].items())
  finally:studio.ROOT=original
 assert before==hashes(original);report=json.loads((out/'report.json').read_text());report['source_assets_unchanged']=True;report['native_positions_and_links_preserved']=True;(out/'report.json').write_text(json.dumps(report,indent=2)+'\n')
if __name__=='__main__':main()
