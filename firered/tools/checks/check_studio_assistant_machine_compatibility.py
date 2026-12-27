"""Actual Codex creates a move, species and independently compatible machine in isolation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;names=('pokedex.json','editor/abilities.json','move_anims.json','items.json','trainers.json','item_icons.json',*studio.studio_species.FILES);before={n:(original/'assets'/n).read_bytes() for n in names}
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
   prompt='恰好三个操作，依次：1 move.create AI_TIDE_STRIKE，TACKLE模板，display=TIDE STRIKE，power=45，description=A flowing strike.；2 species.create AI_FISH，MAGIKARP模板，changes.display=ZEN FISH；3 item.create AI_TIDE_MANUAL，TM27模板，changes.display=TIDE MANUAL，teach=AI_TIDE_STRIKE，description=Teaches TIDE STRIKE.，machine_compatibility={mode:list,species:[MAGIKARP,AI_FISH]}。技能机仅名单内宝可梦能学，不沿用TM27的兼容性；消耗行为仍沿用TM27。读取真实工具和模板，保留内部标识与其余字段，不写文件。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==3
   content.save_batch(job['proposal']['drafts'])
   value=studio.read_record('items','AI_TIDE_MANUAL')['value'];assert value['teach']=='AI_TIDE_STRIKE' and value['behavior']=='TM27' and value['machine_compatibility']==dict(mode='list',species=['MAGIKARP','AI_FISH'])
   assert studio.read_record('moves','AI_TIDE_STRIKE')['value']['display']=='TIDE STRIKE'
   assert studio.read_record('species','AI_FISH')['value']['display']=='ZEN FISH'
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex creates linked move/species/machine with an independent compatibility list; unchanged three-operation plan saved in isolation.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
