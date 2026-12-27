"""Actual full Studio UI saves all local drafts with region/event merge and rollback/retry."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,sys,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
from check_studio_assistant_script_catalog import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--proposal',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-workspace-browser-') as tmp:
  root=Path(tmp)/'firered';(root/'assets').mkdir(parents=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs',):(root/name).symlink_to(original/name)
  shutil.copytree(original/'crates',root/'crates')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','maps'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   source=json.loads(a.proposal.read_text());plan=json.loads(json.dumps(source['plan']));plan['operations'] += [dict(tool='map.create',target='Custom_Workspace_B',args_json=json.dumps(dict(template='PalletTown',width=12,height=10,fill=0x3001))),dict(tool='record.patch',target='maps:Custom_AI_Money',args_json=json.dumps(dict(path=['blocks',43],value=0x303d))),dict(tool='record.patch',target='maps:Custom_Workspace_B',args_json=json.dumps(dict(path=['blocks',52],value=0x303d))),dict(tool='warp.connect',target='Custom_AI_Money',args_json=json.dumps(dict(destination='Custom_Workspace_B',x=3,y=3,dest_x=4,dest_y=4))),dict(tool='region.connect',target='Custom_AI_Money',args_json=json.dumps(dict(target='Custom_Workspace_B',direction='right')))]
   proposal=content.preview(plan);(out/'proposal.json').write_text(json.dumps(proposal,ensure_ascii=False));initial=hashes(root)
  finally:studio.ROOT=original
  script="from studio_server import Handler;from http.server import ThreadingHTTPServer;import studio_regions;r=studio_regions.save\ndef fail_once(*args,**kwargs):\n studio_regions.save=r\n raise OSError('workspace simulated failure')\nstudio_regions.save=fail_once\ns=ThreadingHTTPServer(('127.0.0.1',0),Handler);print(s.server_port,flush=True);s.serve_forever()"
  with (out/'server.log').open('w') as log:
   server=subprocess.Popen([sys.executable,'-u','-c',script],cwd=root/'tools',stdout=subprocess.PIPE,stderr=log,text=True)
   try:
    port=int(server.stdout.readline().strip());result=subprocess.run(['node',str(original/'tools/tests/test_studio_workspace_browser.cjs')],env={**os.environ,'STUDIO_URL':f'http://127.0.0.1:{port}','STUDIO_WORKSPACE_OUTPUT':str(out),'STUDIO_WORKSPACE_PROPOSAL':str(out/'proposal.json')});assert result.returncode==0
   finally:server.terminate();server.wait(timeout=10)
  assert initial!=hashes(root)
  layout=json.loads((root/'assets/editor/map-layouts.json').read_text());events=json.loads(layout['maps']['Custom_AI_Money']['events_json']);assert events['objects'][0]['x']==6 and events['warps'][0]['x']==7
 assert before==hashes(original);report=json.loads((out/'report.json').read_text());report['source_assets_unchanged']=True;(out/'report.json').write_text(json.dumps(report,indent=2)+'\n')
if __name__=='__main__':main()
