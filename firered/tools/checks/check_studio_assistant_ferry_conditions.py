"""Actual Codex changes route availability; no source assets are writable fixtures."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes
from test_studio_ferry_conditions import seed_operations,REQUIREMENTS

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);ports={n:(original/'assets/seagallop'/n).read_bytes() for n in ['ports.json','routes.json']}
 with tempfile.TemporaryDirectory(prefix='studio-ai-ferry-conditions-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','seagallop'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   content.save_batch(content.preview(dict(operations=seed_operations()))['drafts']);initial=hashes(root);initial_routes=(root/'assets/seagallop/routes.json').read_bytes()
   prompt='只修改自制渡轮航线。请读取现有11:12与12:11：11:12开放条件为 FLAG_STUDIO_FERRY_OPEN 已设置，FLAG_STUDIO_FERRY_CLOSED 未设置，VAR_STUDIO_FERRY_PROGRESS >= 3，并持有至少1个 ITEM_TRI_PASS。四项同时满足，船票不要消耗。12:11返程始终开放，requirements设为空列表，避免困住玩家。保留两条航线的船号42和原方向。不要改船员脚本或其他内容，不直接写文件，返回整组工具方案。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{})
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root);assert (root/'assets/seagallop/routes.json').read_bytes()==initial_routes
   assert len(job['proposal']['drafts'])==2;assert {(d['table'],d['id']) for d in job['proposal']['drafts']}=={('ferry-routes','11:12'),('ferry-routes','12:11')}
   content.save_batch(job['proposal']['drafts']);rows=studio.table_root('ferry-routes')[3]
   assert rows['11:12']==dict(eastbound=False,number=42,requirements=REQUIREMENTS);assert rows['12:11']==dict(eastbound=True,number=42,requirements=[])
  finally:studio.ROOT=original
 assert before==hashes(original);assert all((original/'assets/seagallop'/n).read_bytes()==v for n,v in ports.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex reads existing routes, configures four conjunctive outgoing requirements and unrestricted return, unchanged proposal saved atomically in isolation.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
