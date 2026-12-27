"""Actual Codex creates and assigns a new species with an entry and turn-end ability in an isolated project."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;names=(*studio.studio_species.FILES,'editor/abilities.json');before={n:(original/'assets'/n).read_bytes() for n in names}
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
   prompt='创建特性 AI_FOCUS_GUARD，显示名称 FOCUS，说明 Raises special defense on entry.，登场时自身特防提升三级，每回合结束时自身速度提升两级。随后以 RATTATA 为模板新建 AI_FOCUS_MOUSE，直接在 species.create 的 changes.abilities 中将两个特性槽设置为 AI_FOCUS_GUARD 和 NONE。只生成 ability.create 和 species.create 两个操作，不写文件。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert [op['tool'] for op in job['plan']['operations']]==['ability.create','species.create']
   content.save_batch(job['proposal']['drafts'])
   value=studio.read_record('abilities','AI_FOCUS_GUARD')['value']
   assert value['on_entry']==[{'stat':'sp_def','stages':3}]
   assert value['display']=='FOCUS'
   assert value['on_turn_end']==[{'stat':'speed','stages':2}]
   assert studio.read_record('species','AI_FOCUS_MOUSE')['value']['abilities']==['AI_FOCUS_GUARD','NONE']
   (out/'saved-ability.json').write_text(json.dumps(value))
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex ability and new species creation proposal saved unchanged in isolated assets; new species battle behavior not exercised by this test.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
