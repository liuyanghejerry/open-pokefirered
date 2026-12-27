"""Actual Codex configures a starter gift and confirmation together."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;names=('scripts/objects.json','text/lines.json');before={n:(original/'assets'/n).read_bytes() for n in names}
 with tempfile.TemporaryDirectory(prefix='studio-ai-starter-') as temp:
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
   prompt='使用 starter.configure 把初始伙伴槽位0改为 PIKACHU、等级9、确认文案 Would you like PIKACHU?$。只生成这一个操作，保留劲敌和其他剧情，不写文件。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==1 and job['plan']['operations'][0]['tool']=='starter.configure'
   content.save_batch(job['proposal']['drafts'])
   root_id='PalletTown_ProfessorOaksLab_EventScript_BulbasaurBall'
   rows=studio.read_record('scripts',root_id)['value']['stmts']
   assert ['setvar',['VAR_TEMP_2','SPECIES_PIKACHU']] in rows[root_id]
   assert ['givemon',['VAR_TEMP_2','9']] in rows['PalletTown_ProfessorOaksLab_EventScript_ChoseStarter']
   assert studio.read_record('texts','PalletTown_ProfessorOaksLab_Text_OakChoosingBulbasaur')['value']=='Would you like PIKACHU?$'
   old=json.loads(before['scripts/objects.json'])['scripts'][root_id]['stmts']
   assert rows['PalletTown_ProfessorOaksLab_EventScript_RivalTakesStarter']==old['PalletTown_ProfessorOaksLab_EventScript_RivalTakesStarter']
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual starter.configure proposal saved unchanged. Pikachu Lv9 and confirmation text applied together; rival-taking branch and source assets unchanged.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
