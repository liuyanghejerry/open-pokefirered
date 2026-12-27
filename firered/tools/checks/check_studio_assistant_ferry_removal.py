"""Real Codex creates a map and reroutes one stable native ferry destination."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);port_before={name:(original/'assets/seagallop'/name).read_bytes() for name in ['ports.json','routes.json']}
 with tempfile.TemporaryDirectory(prefix='studio-ai-ferry-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','seagallop'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   from test_studio_ferry_removal import seed_operations,operations
   content.save_batch(content.preview(dict(operations=seed_operations()))['drafts'])
   (out/'seed-plan.json').write_text(json.dumps(dict(operations=seed_operations()),indent=2))
   initial=hashes(root);initial_ports={name:(root/'assets/seagallop'/name).read_bytes() for name in ['ports.json','routes.json']}
   desired=operations()
   prompt='迁移自制渡轮网络并删除旧港口。严格使用以下11个操作，不写文件，不改原作港口。保留12号港口与其船员，删除11号港口并永久保留其编号；新建13号港口与往返航线、船员，旧11号港口的地图、脚本及两条航线一起删除。'+json.dumps(desired)
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{})
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root);assert all((root/'assets/seagallop'/name).read_bytes()==value for name,value in initial_ports.items())
   assert [(o['tool'],o['target']) for o in job['plan']['operations']]==[(o['tool'],o['target']) for o in desired]
   content.save_batch(job['proposal']['drafts']);assert studio.studio_ferry_ports.retired(studio)==[11]
   assert studio.read_record('ferry-ports','11')['value'] is None
   assert studio.read_record('ferry-ports','13')['value']==dict(name='EAST DOCK',map='Studio_AI_FerryEast',x=4,y=6)
   assert 'Studio_AI_FerryNorth' not in studio.map_registry();assert 'Studio_AI_FerryEast' in studio.map_registry()
   assert set(studio.table_root('ferry-routes')[3])=={'12:13','13:12'}
  finally:studio.ROOT=original
 assert before==hashes(original);assert all((original/'assets/seagallop'/name).read_bytes()==value for name,value in port_before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual unchanged11-operation Codex proposal migrates old port11 to new13, creates return routes/captain, deletes old port/routes/script/map and reserves11. Saved atomically in isolation; native ports and12 preserved.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
