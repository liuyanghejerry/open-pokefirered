"""Actual Codex edits three native named records; test saves are isolated."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;names=('pokedex.json','editor/abilities.json','move_anims.json','items.json','trainers.json','item_icons.json');before={n:(original/'assets'/n).read_bytes() for n in names}
 with tempfile.TemporaryDirectory(prefix='studio-ai-ability-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in names:shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   initial=hashes(root)
   prompt='读取 species:RATTATA、moves:TACKLE、items:POTION。只将 RATTATA 的 base_speed 改为73，TACKLE 的 power 改为36，POTION 的 price 改为301。使用名称标识作为 target，返回恰好三个 record.patch 操作，保留其他字段，不写文件。'
   context={'drafts':[]}
   for table,name,field,value in [('species','RATTATA','base_hp',31),('moves','TACKLE','accuracy',94),('items','POTION','heal',21)]:
    key=next(r['id'] for r in studio.records(table) if r['content_id']==name)
    d=content.read_target(table,key);d['value'][field]=value;context['drafts'].append(d)
   prompt+=' 当前上下文的手工草稿使用数字编号，RATTATA base_hp=31、TACKLE accuracy=94、POTION heal=21；完整保留这些未保存字段，仍然用名称 target 返回三项操作。'
   (out/'context.json').write_text(json.dumps(context,ensure_ascii=False,indent=2))
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,context);phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==3
   fields=[('species','RATTATA','base_speed',73),('moves','TACKLE','power',36),('items','POTION','price',301)]
   expected={}
   for table,key,field,value in fields:
    record=studio.read_record(table,key)['value'];record[field]=value;expected[table]=record
   expected['species']['base_hp']=31;expected['moves']['accuracy']=94;expected['items']['heal']=21
   content.save_batch(job['proposal']['drafts'])
   for table,key,field,value in fields:assert studio.read_record(table,key)['value']==expected[table]
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex named operations preserve three unsaved manual numeric-context edits; unchanged proposal saved in isolation.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
