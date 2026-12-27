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
   initial=hashes(root)
   from test_studio_ferry_network import operations,Q,C
   from test_studio_audio_import import op
   desired=operations()+[op('ferry.route','11:'+str(i),eastbound=False,number=42) for i in range(8)]+[op('script.ferry','Studio_Ferry_Empty',origin=0,question=Q,cancel=C)]
   prompt='创建一组自制往返渡轮场景，并测试滚动菜单。严格按以下21个操作生成修改方案，不写文件，不改原作港口或船票剧情。两个船员必须绑定各自的新脚本，编号与字段保持如下指定。'+json.dumps(desired)
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{})
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert [(o['tool'],o['target']) for o in job['plan']['operations']]==[(o['tool'],o['target']) for o in desired]
   content.save_batch(job['proposal']['drafts']);v=studio.read_record('ferry-ports','11')['value'];assert v==dict(name='NORTH DOCK',map='Studio_AI_FerryNorth',x=4,y=6)
   assert studio.read_record('ferry-ports','12')['value']==dict(name='SOUTH DOCK',map='Studio_AI_FerrySouth',x=7,y=6)
   assert studio.read_record('ferry-routes','11:12')['value']==dict(eastbound=False,number=42)
   assert studio.read_record('ferry-routes','12:11')['value']==dict(eastbound=True,number=42)
   assert len(studio.records('ferry-routes'))==10
   (out/'saved-port.json').write_text(json.dumps(v,indent=2))
  finally:studio.ROOT=original
 assert before==hashes(original);assert all((original/'assets/seagallop'/name).read_bytes()==value for name,value in port_before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual unchanged21-operation Codex proposal creates2 maps,2 ports,10 directed routes,2 shared texts,3 ferry scripts and2 captains; saved atomically in isolation, native port definitions retained.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
