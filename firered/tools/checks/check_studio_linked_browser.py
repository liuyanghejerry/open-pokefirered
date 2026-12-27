"""Full Studio: apply and save a real Codex linked scene, preserving unrelated drafts."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,sys,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
from check_studio_linked_runtime import digest

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--ai',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=digest(original)
 with tempfile.TemporaryDirectory(prefix='studio-linked-browser-') as tmp:
  root=Path(tmp)/'firered';(root/'assets').mkdir(parents=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));shutil.copytree(original/'crates',root/'crates');(root/'docs').symlink_to(original/'docs')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','maps'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in (*studio.studio_species.FILES,'items.json','move_anims.json','trainers.json','item_icons.json'):shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   context=json.loads((a.ai/'context.json').read_text());job=json.loads((a.ai/'result.json').read_text());native=content.read_target('items','POTION');original_potion=native['value'].copy();native['value']['heal']=99
   unrelated=content.preview(dict(operations=[dict(tool='item.create',target='UNRELATED_LINK_ITEM',args_json=json.dumps(dict(template='POTION')))]))['drafts'];context['drafts']+=unrelated+[native]
   proposal=content.preview(job['plan'],context);assert {(d['table'],d['id']) for d in proposal['drafts']}=={(d['table'],d['id']) for d in job['proposal']['drafts']}
   (out/'input.json').write_text(json.dumps(dict(context=context,proposal=proposal)))
  finally:studio.ROOT=original
  with (out/'server.log').open('w') as log:
   server=subprocess.Popen([sys.executable,'-u','-c',"from studio_server import Handler;from http.server import ThreadingHTTPServer;s=ThreadingHTTPServer(('127.0.0.1',0),Handler);print(s.server_port,flush=True);s.serve_forever()"],cwd=root/'tools',stdout=subprocess.PIPE,stderr=log,text=True)
   try:
    port=int(server.stdout.readline().strip());result=subprocess.run(['node',str(original/'tools/tests/test_studio_linked_browser.cjs')],env={**os.environ,'STUDIO_URL':f'http://127.0.0.1:{port}','STUDIO_LINK_OUTPUT':str(out),'STUDIO_LINK_INPUT':str(out/'input.json')});assert result.returncode==0
   finally:server.terminate();server.wait(timeout=10)
  studio.ROOT=root
  try:
   assert studio.read_record('items','POTION')['value']==original_potion
   assert 'UNRELATED_LINK_ITEM' not in {r['name'] for r in studio.table_root('items')[3]}
   assert studio.read_record('map-bindings','Custom_Linked_Scene')['value']['on_resume']=='Studio_Link_Entry'
   assert next(t for t in studio.table_root('trainers')[3] if t['id']=='STUDIO_LINK_TRAINER')['party'][0]['moves']==['STUDIO_LINK_MOVE']
  finally:studio.ROOT=original
 assert before==digest(original);report=json.loads((out/'report.json').read_text());report.update(source_assets_unchanged=True,unrelated_native_item_unchanged=True);(out/'report.json').write_text(json.dumps(report,indent=2)+'\n')
if __name__=='__main__':main()
