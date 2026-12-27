"""Actual Codex copies/recolors/binds the native field-effect frames with preserved palette indices."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;before=(original/'assets/editor/tilesets.json').read_bytes()
 with tempfile.TemporaryDirectory(prefix='studio-field-art-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   import studio_ui_art as icons
   rows=[dict(id='ai_'+slot,slot=slot,copy='assets.copy-ui-icons',bind='assets.bind-ui-icons',binding=dict(sprite=slot)) for slot in icons.SLOTS if slot.startswith('field_')]
   for row in rows:
    b=icons.create(studio,'probe',dict(slot=row['slot']));row['ink']=next(i for f in b['sprites'][0]['frames'] for i in f if i)
   assert len(rows)==8
   prompt='为以下8组场景特效原图（治疗显示屏、发光精灵球、草丛、尘土、室内外秘传技条纹图块和表情）分别复制、改色和绑定。每组使用 copy 指定工具、assets.recolor（主调色板中该行 ink 指定的索引改为 #2468ac）、bind 指定工具；binding 为绑定参数。保留其余颜色、像素、尺寸及帧序。不写文件，只返回这24个操作：'+json.dumps(rows,ensure_ascii=False)
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=assistant.start(prompt,{})
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==24
   for row in rows:
    own=[v for v in job['plan']['operations'] if v['target']==row['id']];assert own[0]['tool']==row['copy'];assert any(v['tool']==row['bind'] for v in own);assert sum(v['tool']=='assets.recolor' for v in own)==1
   content.save_batch(job['proposal']['drafts'])
   for row in rows:
    b=content.read_target('assets',row['id'])['value'];assert b['palette'][row['ink']]=='#2468ac';field='ui_tile_banks' if row['copy']=='assets.copy-ui-tiles' else 'ui_icons';assert b[field]=={row['slot']:next(iter(row['binding'].values()))}
  finally:studio.ROOT=original
 assert (original/'assets/editor/tilesets.json').read_bytes()==before
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,operations=24,scope='Eight field-effect sources copied, visible native ink recolored and bound by actual Codex; unchanged proposal saved in isolated assets. Runtime verification is separate.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
