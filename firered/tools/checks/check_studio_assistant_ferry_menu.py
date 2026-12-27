"""Actual Codex changes route availability; no source assets are writable fixtures."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes
from test_studio_ferry_menu import LABELS

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);ports={n:(original/'assets/seagallop'/n).read_bytes() for n in ['ports.json','routes.json','destinations.json']}
 with tempfile.TemporaryDirectory(prefix='studio-ai-ferry-conditions-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','seagallop'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   initial=hashes(root);initial_routes=(root/'assets/seagallop/destinations.json').read_bytes()
   prompt='请读取 ferry-menu:overview，将 other 文案改为 MORE PORTS，exit 文案改为 STAY HERE。只改这两个显示字符串，保留其他字段和所有港口、航线与剧情；不直接写文件，返回可审阅的整组工具方案。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{})
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root);assert (root/'assets/seagallop/destinations.json').read_bytes()==initial_routes
   assert len(job['proposal']['drafts'])==1;assert {(d['table'],d['id']) for d in job['proposal']['drafts']}=={('ferry-menu','overview')}
   content.save_batch(job['proposal']['drafts']);assert studio.read_record('ferry-menu','overview')['value']==LABELS
   before_doc=json.loads(initial_routes);after_doc=json.loads((root/'assets/seagallop/destinations.json').read_text());assert {k:v for k,v in before_doc.items() if k not in LABELS}=={k:v for k,v in after_doc.items() if k not in LABELS}
  finally:studio.ROOT=original
 assert before==hashes(original);assert all((original/'assets/seagallop'/n).read_bytes()==v for n,v in ports.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Codex reads shared ferry menu, changes only OTHER/EXIT captions, unchanged proposal saved atomically in isolation with all source metadata and port/route bytes preserved.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
if __name__=='__main__':main()
