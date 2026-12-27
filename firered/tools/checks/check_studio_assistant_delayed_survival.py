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
   prompt='新建道具AI_FUTURE_BAND，从FOCUS_BAND复制，只把display改为FUTURE BAND，description改为May survive a hit at 1 HP.，保留效果与其他字段。把训练师MAGMA_GRUNT_M队伍第一只的携带道具改为该道具，保留其他内容。新建特性AI_SURVIVAL_FOCUS，display=SURVIVAL，description=Stats change after real HP loss.，on_entry=[]，on_damage_taken=[{stat:defense,stages:1}]，on_damage_dealt=[{stat:attack,stages:1}]，无筛选或其他效果；将RATTATA和MAGIKARP的特性设为AI_SURVIVAL_FOCUS与NONE。新建AI_SURVIVE_FUTURE从FUTURE_SIGHT复制和AI_SURVIVE_DOOM从DOOM_DESIRE复制，只改accuracy为100。共7操作：item.create、ability.create、两项move.create、三项record.patch。读取实际记录与字段后返回整组方案，不写文件。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert sorted(op['tool'] for op in job['plan']['operations'])==['ability.create','item.create','move.create','move.create','record.patch','record.patch','record.patch']
   content.save_batch(job['proposal']['drafts'])
   value=studio.read_record('abilities','AI_SURVIVAL_FOCUS')['value']
   assert value['on_entry']==[] and value.get('on_turn_end',[])==[] and value.get('turn_end_heal_percent',0)==0 and value.get('damage_rules',[])==[]
   assert value['on_damage_taken']==[dict(stat='defense',stages=1)] and value['on_damage_dealt']==[dict(stat='attack',stages=1)]
   assert not value.get('damage_taken_filter') and not value.get('damage_dealt_filter')
   item=studio.read_record('items','AI_FUTURE_BAND')['value'];assert item['behavior']=='FOCUS_BAND' and item['display']=='FUTURE BAND'
   trainer=studio.read_record('trainers','MAGMA_GRUNT_M')['value'];assert trainer['party'][0]['held_item']=='AI_FUTURE_BAND'
   for name in ('RATTATA','MAGIKARP'):assert studio.read_record('species',name)['value']['abilities']==['AI_SURVIVAL_FOCUS','NONE']
   for name in ('AI_SURVIVE_FUTURE','AI_SURVIVE_DOOM'):
    move=studio.read_record('moves',name)['value'];assert move['effect']=='EFFECT_FUTURE_SIGHT' and move['accuracy']==100
   (out/'saved-ability.json').write_text(json.dumps(value))
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex creates delayed aliases, a custom Focus Band with trainer held binding and hit ability/species bindings; unchanged seven-operation proposal saved in isolation.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
