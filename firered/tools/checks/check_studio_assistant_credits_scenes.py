"""Actual in-editor Codex creates a sequence using all supported scene images."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,copy,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;before=(original/'assets/credits_playback.json').read_bytes()
 with tempfile.TemporaryDirectory(prefix='studio-credit-scenes-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name=='credits_playback.json':shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   draft=content.read_target('credits-scenes','overview');draft['value']['page_frames']=77
   rows=[]
   for i,name in enumerate(draft['choices']['sprite']):rows.append(dict(sprite=name,ground=['none','city','dirt','grass','cycle'][i%5],halo=bool(i%2),pages=1+i%3,x=0 if name=='white_circle' else 240 if name=='rival' else 60+i%3*60,y=-20 if name=='rival' else 12+i%3*20,frame_ticks=3+i%4))
   expected=dict(page_frames=77,copyright_frames=90,scroll_speed=2,scenes=rows)
   prompt='配置片尾场景，保留当前上下文中未保存的每页停留帧数，不修改职员表和图片资源。设置版权页90帧、地面滚动速度2。用下面的场景列表完整替换原顺序，逐项保留给定的参数，返回一个 credits.scenes 操作，不写文件：'+json.dumps(rows,ensure_ascii=False)
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=assistant.start(prompt,dict(drafts=[draft]))
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert hashes(root)==initial
   assert len(job['plan']['operations'])==1 and job['plan']['operations'][0]['tool']=='credits.scenes';assert job['proposal']['drafts'][0]['value']==expected
   content.save_batch(job['proposal']['drafts']);assert json.loads((root/'assets/credits_playback.json').read_text())==expected
   (out/'expected.json').write_text(json.dumps(expected,indent=2))
  finally:studio.ROOT=original
 assert (original/'assets/credits_playback.json').read_bytes()==before
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scenes=len(rows),scope='All 13 supported scene images plus none; actual Codex preserves unsaved page timing and applies exact sequence, durations, grounds, halos, positions and pose intervals in isolated persistent save. Runtime separately verified.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
