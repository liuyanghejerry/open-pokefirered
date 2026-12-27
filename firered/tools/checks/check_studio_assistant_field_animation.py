"""Actual Codex edits typed field-move animation settings without source writes."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;before=(original/'assets/editor/field-animation.json').read_bytes()
 with tempfile.TemporaryDirectory(prefix='studio-field-animation-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   changes=dict(toss_frames=8,hold_frames=12,mon_speed=13,scroll_speed=7,mon_stop_x=100,mon_y=64,outdoor_top=24,outdoor_bottom=112,outdoor_center=68,open_x_speed=19,open_y_speed=3,close_y_speed=5,indoor_top=32,indoor_bottom=104,banner_speed=5)
   prompt='请读取 field-animation:overview，把下列秘传技动画配置逐项修改。使用 record.patch 工具，target=field-animation:overview，path为单个字段名。保留其它数据，不写文件，只返回整组工具方案。修改值：'+json.dumps(changes,ensure_ascii=False)
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=assistant.start(prompt,{})
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   operations=job['plan']['operations'];assert all(v['tool']=='record.patch' and v['target']=='field-animation:overview' for v in operations)
   content.save_batch(job['proposal']['drafts']);assert studio.read_record('field-animation','overview')['value']==changes

  finally:studio.ROOT=original
 assert (original/'assets/editor/field-animation.json').read_bytes()==before
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,operations=len(operations),scope='Actual Codex typed field animation patches saved unchanged in owned project; runtime verification separate.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
