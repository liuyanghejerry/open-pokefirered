"""Full Studio map context continues an actual Codex scene with unsaved scripts/text."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,sys,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
from check_studio_linked_runtime import digest

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--base',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=digest(original)
 with tempfile.TemporaryDirectory(prefix='studio-draft-context-') as tmp:
  root=Path(tmp)/'firered';(root/'assets').mkdir(parents=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));shutil.copytree(original/'crates',root/'crates');(root/'docs').symlink_to(original/'docs')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','maps'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   job=json.loads(a.base.read_text());staged=content.preview(job['plan'])['drafts'];context=dict(drafts=staged);extra=content.preview(dict(operations=[dict(tool='text.create',target='Studio_Context_B_Text',args_json=json.dumps(dict(value='New unsaved greeting.$'))),dict(tool='script.dialogue',target='Studio_Context_B',args_json=json.dumps(dict(text='Studio_Context_B_Text')))]),context);staged+=extra['drafts'];(out/'input.json').write_text(json.dumps(dict(drafts=staged)))
  finally:studio.ROOT=original
  with (out/'server.log').open('w') as log:
   server=subprocess.Popen([sys.executable,'-u','-c',"from studio_server import Handler;from http.server import ThreadingHTTPServer;s=ThreadingHTTPServer(('127.0.0.1',0),Handler);print(s.server_port,flush=True);s.serve_forever()"],cwd=root/'tools',stdout=subprocess.PIPE,stderr=log,text=True)
   try:
    port=int(server.stdout.readline().strip());result=subprocess.run(['node',str(original/'tools/tests/test_studio_draft_context_browser.cjs')],env={**os.environ,'STUDIO_URL':f'http://127.0.0.1:{port}','STUDIO_DRAFT_CONTEXT_OUTPUT':str(out)});assert result.returncode==0
   finally:server.terminate();server.wait(timeout=10)
  studio.ROOT=root
  try:
   assert studio.read_record('events','Custom_Mon_Gift')['value']['objects'][0]['script']=='Studio_Context_B';assert studio.read_record('texts','Studio_Context_B_Text')['value']=='Edited beside the map.$'
  finally:studio.ROOT=original
 assert before==digest(original);report=json.loads((out/'report.json').read_text());report['source_assets_unchanged']=True;(out/'report.json').write_text(json.dumps(report,indent=2)+'\n')
if __name__=='__main__':main()
