"""Actual Codex creates and assigns an incoming/outgoing hit-trigger ability in isolation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;names=('pokedex.json','editor/abilities.json','move_anims.json');before={n:(original/'assets'/n).read_bytes() for n in names}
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
   prompt='创建自定义特性 AI_HEAL_ALL，display=RECOVERY，description=Restores HP at each trigger.，on_entry=[]，entry_heal_percent=15，turn_end_heal_percent=5，damage_taken_heal_percent=25，damage_dealt_heal_percent=10。没有能力变化或伤害倍率；为受伤回复配置damage_taken_filter={chance_percent:100,contact:any,move_type:ANY,category:any,hp_at_most_percent:50}。另创建AI_HEAL_TAKEN，只配置damage_taken_heal_percent=25；AI_HEAL_DEALT只配置damage_dealt_heal_percent=10；AI_HEAL_ENTRY只配置entry_heal_percent=15；三个都display=RECOVERY，description=Restores HP at chosen trigger.，on_entry=[]，不添加其他效果或条件。将RATTATA的两特性槽设为AI_HEAL_ALL和NONE。共5个操作，4个ability.create和1个record.patch。不要写文件，返回整组工具方案。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert sorted(op['tool'] for op in job['plan']['operations'])==['ability.create']*4+['record.patch']
   content.save_batch(job['proposal']['drafts'])
   value=studio.read_record('abilities','AI_HEAL_ALL')['value']
   assert value['on_entry']==[] and value.get('on_damage_taken',[])==[]
   for field,percent in [('entry_heal_percent',15),('turn_end_heal_percent',5),('damage_taken_heal_percent',25),('damage_dealt_heal_percent',10)]:assert value[field]==percent
   assert value['damage_taken_filter']==dict(chance_percent=100,contact='any',move_type='ANY',category='any',hp_at_most_percent=50)
   for key,field,percent in [('TAKEN','damage_taken_heal_percent',25),('DEALT','damage_dealt_heal_percent',10),('ENTRY','entry_heal_percent',15)]:
    v=studio.read_record('abilities','AI_HEAL_'+key)['value'];assert v[field]==percent and v['on_entry']==[]
   assert studio.read_record('species','RATTATA')['value']['abilities']==['AI_HEAL_ALL','NONE']
   (out/'saved-ability.json').write_text(json.dumps(value))
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex creates four healing-only ability definitions and one species assignment; exact five-operation proposal saved in isolation.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
