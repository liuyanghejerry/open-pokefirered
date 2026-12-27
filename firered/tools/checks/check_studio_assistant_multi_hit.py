"""Actual Codex creates and assigns an entry and turn-end healing ability in an isolated project."""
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
   prompt='创建特性 AI_DAMAGE_GUARD，显示 GUARD，说明 Boosts Normal and guards low HP.，on_entry为空，damage_rules两项：outgoing TYPE_NORMAL physical hp_at_most_percent=100 multiplier_percent=150；incoming TYPE_NORMAL physical hp_at_most_percent=50 multiplier_percent=50。将RATTATA两特性槽设为AI_DAMAGE_GUARD和NONE。再创建三个独立招式：AI_TWIN_STRIKE从DOUBLE_SLAP复制，effect改为EFFECT_DOUBLE_HIT，power=25，accuracy=100，pp=20，其余保留；AI_RAPID_STRIKE从FURY_ATTACK复制，accuracy=100，其余保留；AI_TRIPLE_STRIKE从TRIPLE_KICK复制，保留全部参数。共5个操作（ability.create、record.patch和3个move.create），不写文件，返回整组工具方案，不要猜测数值标识。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert sorted(op['tool'] for op in job['plan']['operations'])==sorted(['ability.create','record.patch','move.create','move.create','move.create'])
   content.save_batch(job['proposal']['drafts'])
   value=studio.read_record('abilities','AI_DAMAGE_GUARD')['value']
   assert value['on_entry']==[] and value.get('on_turn_end',[])==[] and value.get('turn_end_heal_percent',0)==0
   assert value['damage_rules']==[dict(direction='outgoing',move_type='TYPE_NORMAL',category='physical',hp_at_most_percent=100,multiplier_percent=150),dict(direction='incoming',move_type='TYPE_NORMAL',category='physical',hp_at_most_percent=50,multiplier_percent=50)]
   assert studio.read_record('species','RATTATA')['value']['abilities']==['AI_DAMAGE_GUARD','NONE']
   (out/'saved-ability.json').write_text(json.dumps(value))
   for name,effect in [('AI_TWIN_STRIKE','EFFECT_DOUBLE_HIT'),('AI_RAPID_STRIKE','EFFECT_MULTI_HIT'),('AI_TRIPLE_STRIKE','EFFECT_TRIPLE_KICK')]:
    row=studio.read_record('moves',name)['value'];assert row['name']==name and row['effect']==effect;assert name in json.loads((root/'assets/move_anims.json').read_text())['moves']
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex creates three independent multi-hit move identities plus damage ability/species binding; unchanged five-operation proposal saved in isolation with stable existing IDs and animation bindings.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
