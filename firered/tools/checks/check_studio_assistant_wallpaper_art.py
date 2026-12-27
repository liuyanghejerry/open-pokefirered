"""Actual Codex copies/recolors/binds the sixteen native storage wallpaper planes."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;before=(original/'assets/editor/tilesets.json').read_bytes()
 with tempfile.TemporaryDirectory(prefix='studio-wallpaper-art-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   import studio_screen_art as screen
   rows=[]
   for name in screen.WALLPAPER_NAMES:
    slot='storage_wallpaper_'+name;b=screen.create(studio,'ai_'+slot,dict(slot=slot));rows.append(dict(id=b['id'],slot=slot,copy='assets.copy-screen',bind='assets.bind-screen',binding=dict(prefabs=b['source_resource']['prefab_layers'])))
   prompt='为以下十六种存储盒壁纸分别复制原图、改色和绑定。每组依次使用 copy 指定工具、assets.recolor（主调色板索引 1 改为 #2468ac）、bind 指定工具，binding 的内容就是绑定参数。保留其余所有颜色、像素、尺寸、层序和透明区域；不修改盒子名称、宝可梦、整屏存储背景或其他素材。不写文件，只返回这48个操作：'+json.dumps(rows,ensure_ascii=False)
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=assistant.start(prompt,{})
   while job['running']:
    (out/'live-job.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));time.sleep(1);job=assistant.get(job['id'])
   (out/'live-job.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));(out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==48
   for row in rows:
    own=[v for v in job['plan']['operations'] if v['target']==row['id']];assert [v['tool'] for v in own]==[row['copy'],'assets.recolor',row['bind']]
   content.save_batch(job['proposal']['drafts'])
   for row in rows:
    b=content.read_target('assets',row['id'])['value'];assert b['palette'][1]=='#2468ac';native=screen.create(studio,row['id'],dict(slot=row['slot']));native['palette'][1]='#2468ac';assert all(b[k]==native[k] for k in ('palette','tiles','metatiles','prefabs','sprites'));field='screen_layers' if row['copy']=='assets.copy-screen' else 'ui_icons';assert b[field]=={row['slot']:next(iter(row['binding'].values()))}
  finally:studio.ROOT=original
 assert (original/'assets/editor/tilesets.json').read_bytes()==before
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,operations=48,scope='Sixteen storage wallpaper planes copied, recolored and bound by actual Codex; unchanged proposal saved in isolated assets. Runtime separately verified.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
