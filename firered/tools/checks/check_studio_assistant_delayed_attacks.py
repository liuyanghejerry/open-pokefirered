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
   prompt='创建特性AI_FUTURE_FOCUS，display=FUTURE，description=Reacts to delayed move hits.，on_entry=[]，on_damage_taken=[{stat:sp_def,stages:1}]，on_damage_dealt=[{stat:sp_atk,stages:1}]，两个damage_taken_filter与damage_dealt_filter都为{chance_percent:100,contact:non_contact,move_type:ANY,category:any,hp_at_most_percent:100}，无其他效果。把RATTATA和MAGIKARP特性都设为AI_FUTURE_FOCUS与NONE。新建AI_FUTURE_SIGHT从FUTURE_SIGHT复制、AI_DOOM_DESIRE从DOOM_DESIRE复制，两者只改accuracy为100，其余全部保留。共5操作：ability.create、两项record.patch、两项move.create。返回整组工具方案，不写文件。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert sorted(op['tool'] for op in job['plan']['operations'])==['ability.create','move.create','move.create','record.patch','record.patch']
   content.save_batch(job['proposal']['drafts'])
   value=studio.read_record('abilities','AI_FUTURE_FOCUS')['value']
   assert value['on_entry']==[] and value.get('on_turn_end',[])==[] and value.get('turn_end_heal_percent',0)==0 and value.get('damage_rules',[])==[]
   assert value['on_damage_taken']==[dict(stat='sp_def',stages=1)] and value['on_damage_dealt']==[dict(stat='sp_atk',stages=1)]
   assert value['damage_taken_filter']==dict(chance_percent=100,contact='non_contact',move_type='ANY',category='any',hp_at_most_percent=100)
   assert value['damage_dealt_filter']==dict(chance_percent=100,contact='non_contact',move_type='ANY',category='any',hp_at_most_percent=100)
   for name in ('RATTATA','MAGIKARP'):assert studio.read_record('species',name)['value']['abilities']==['AI_FUTURE_FOCUS','NONE']
   for name in ('AI_FUTURE_SIGHT','AI_DOOM_DESIRE'):
    move=studio.read_record('moves',name)['value'];assert move['effect']=='EFFECT_FUTURE_SIGHT' and move['accuracy']==100
   (out/'saved-ability.json').write_text(json.dumps(value))
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex creates delayed attack aliases, a filtered hit ability and species bindings; unchanged five-operation proposal saved in isolation.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
