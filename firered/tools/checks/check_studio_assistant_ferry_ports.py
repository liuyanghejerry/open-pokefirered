"""Real Codex creates a map and reroutes one stable native ferry destination."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);port_before=(original/'assets/seagallop/ports.json').read_bytes()
 with tempfile.TemporaryDirectory(prefix='studio-ai-ferry-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','seagallop'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   initial=hashes(root)
   prompt='把既有渡轮目的地3改成新港口场景，沿用原作编号和船票剧情。恰好两个操作：map.create 创建 Studio_AI_FerryHarbor，template=PalletTown、width=12、height=10、fill=12289；ferry.port 的 target="3"，changes={name:"AI HARBOR",map:"Studio_AI_FerryHarbor",x:4,y:6}。不改其他港口、脚本或素材，不写文件。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{})
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert [op['tool'] for op in job['plan']['operations']]==['map.create','ferry.port']
   content.save_batch(job['proposal']['drafts']);v=studio.read_record('ferry-ports','3')['value'];assert v==dict(name='AI HARBOR',map='Studio_AI_FerryHarbor',x=4,y=6)
   (out/'saved-port.json').write_text(json.dumps(v,indent=2))
  finally:studio.ROOT=original
 assert before==hashes(original);assert (original/'assets/seagallop/ports.json').read_bytes()==port_before
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual unchanged two-operation Codex proposal creates a new map and edits stable ferry port3; saved atomically in isolation, with other native destination identities retained.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
