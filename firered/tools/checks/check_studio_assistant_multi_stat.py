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
   prompt='创建三个自定义能力变化招式，恰好3个move.create，不写文件。AI_MULTI_SELF 用SWORDS_DANCE模板，effect=EFFECT_STUDIO_STAT、stat_change=[{stat:attack,stages:2},{stat:defense,stages:-1},{stat:speed,stages:1}]，pp=10、accuracy=100；AI_MULTI_SELECTED 用TAIL_WHIP模板，stat_change=[{stat:attack,stages:-2},{stat:speed,stages:-1}]，effect=EFFECT_STUDIO_STAT，target=0,target_user=false,pp=15,accuracy=100；AI_MULTI_SPREAD 用GROWL模板，effect=EFFECT_STUDIO_STAT，stat_change=[{stat:sp_atk,stages:-1},{stat:sp_def,stages:-2}]，pp=20,accuracy=100。三者均保持power=0,secondary_effect_chance=0，其他字段按模板。数组按指定顺序。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==3
   assert all(o['tool']=='move.create' for o in job['plan']['operations'])
   content.save_batch(job['proposal']['drafts'])
   expected={'AI_MULTI_SELF':[('attack',2),('defense',-1),('speed',1)],'AI_MULTI_SELECTED':[('attack',-2),('speed',-1)],'AI_MULTI_SPREAD':[('sp_atk',-1),('sp_def',-2)]}
   for name,changes in expected.items():
    value=studio.read_record('moves',name)['value'];assert value['effect']=='EFFECT_STUDIO_STAT';assert value['stat_change']==[dict(stat=k,stages=n) for k,n in changes]
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex creates three ordered multi-stat moves; unchanged three-operation plan saved in isolation.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
