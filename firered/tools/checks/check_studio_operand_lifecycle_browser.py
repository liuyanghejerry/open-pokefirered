"""Actual AI scene refined through staged retirement, undo and group save in full Studio."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,copy,json,os,shutil,subprocess,sys,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
from check_studio_linked_runtime import digest

def trainer_plan():return dict(operations=[dict(tool='trainer.create',target='BEN',args_json=json.dumps(dict(template='YOUNGSTER_BEN',name='JACK')))])
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--base',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=digest(original)
 with tempfile.TemporaryDirectory(prefix='studio-operand-lifecycle-') as tmp:
  root=Path(tmp)/'firered';(root/'assets').mkdir(parents=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));shutil.copytree(original/'crates',root/'crates');(root/'docs').symlink_to(original/'docs')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','maps'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in ('items.json','item_icons.json','trainers.json'):shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   job=json.loads(a.base.read_text());content.save_batch(job['proposal']['drafts']);content.save_batch(content.preview(trainer_plan())['drafts']);rows=studio.table_root('trainers')[3];native_index=next(i for i,r in enumerate(rows) if r['id']=='YOUNGSTER_BEN');custom_index=next(i for i,r in enumerate(rows) if r['id']=='BEN');native=content.read_target('trainers',str(native_index));native['value']['name']='RENAMED'
   def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
   plan=dict(operations=[op('record.patch','scripts:Studio_Operand_Gift',path=['stmts','Studio_Operand_Gift',0,1,0],value='ITEM_POTION'),op('record.remove','items:STUDIO_OPERAND_TOKEN'),op('record.remove','trainers:'+str(custom_index))]);proposal=content.preview(plan,dict(drafts=[native]));(out/'input.json').write_text(json.dumps(dict(context=dict(drafts=[native]),proposal=proposal,plan=plan,trainer_fixture=trainer_plan(),native_index=native_index,custom_index=custom_index)));(out/'base.json').write_text(json.dumps(job))
  finally:studio.ROOT=original
  with (out/'server.log').open('w') as log:
   server=subprocess.Popen([sys.executable,'-u','-c',"from studio_server import Handler;from http.server import ThreadingHTTPServer;s=ThreadingHTTPServer(('127.0.0.1',0),Handler);print(s.server_port,flush=True);s.serve_forever()"],cwd=root/'tools',stdout=subprocess.PIPE,stderr=log,text=True)
   try:
    port=int(server.stdout.readline().strip());result=subprocess.run(['node',str(original/'tools/tests/test_studio_operand_lifecycle_browser.cjs')],env={**os.environ,'STUDIO_URL':f'http://127.0.0.1:{port}','STUDIO_OPERAND_LIFECYCLE_OUTPUT':str(out)});assert result.returncode==0
   finally:server.terminate();server.wait(timeout=10)
  studio.ROOT=root
  try:
   rows=studio.table_root('trainers')[3];assert rows[native_index]['name']=='BEN';assert rows[custom_index]['studio_retired'];assert next(i for i in studio.table_root('items')[3] if i['name']=='STUDIO_OPERAND_TOKEN')['studio_retired'];assert studio.read_record('scripts','Studio_Operand_Gift')['value']['stmts']['Studio_Operand_Gift'][0][1][0]=='ITEM_POTION'
  finally:studio.ROOT=original
 assert before==digest(original);report=json.loads((out/'report.json').read_text());report.update(source_assets_unchanged=True,unrelated_native_trainer_edit_not_saved=True);(out/'report.json').write_text(json.dumps(report,indent=2)+'\n')
if __name__=='__main__':main()
