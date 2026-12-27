"""Actual Codex copies/recolors/binds the dynamic battle elements, palettes and back sheets."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;before=(original/'assets/editor/tilesets.json').read_bytes()
 with tempfile.TemporaryDirectory(prefix='studio-dynamic-battle-art-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   import studio_ui_art as icons,studio_ui_tiles as tiles
   rows=[]
   for slot in ('battle_healthbox_colors','battle_message_colors'):
    b=tiles.create(studio,'ai_'+slot,dict(slot=slot));rows.append(dict(id=b['id'],slot=slot,copy='assets.copy-ui-tiles',bind='assets.bind-ui-tiles',binding=dict(tiles=b['source_resource']['tile_order'])))
   for slot in [*icons.ELEMENTS,'battle_back_red','battle_back_leaf']:rows.append(dict(id='ai_'+slot,slot=slot,copy='assets.copy-ui-icons',bind='assets.bind-ui-icons',binding=dict(sprite=slot)))
   prompt='为以下17组战斗小图块、主角背面动画和原生配色分别复制、改色和绑定。每组按 copy 指定工具、assets.recolor（主调色板索引 1 改为 #2468ac）、bind 指定工具；binding 内容是绑定参数。额外对 ai_battle_message_colors 使用 assets.recolor 将 palette_index=1 的 colors={"2":"#ac2468"} 修改。保留其余全部颜色、像素、尺寸、帧序和图块编号。不写文件，只返回这52个操作：'+json.dumps(rows,ensure_ascii=False)
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=assistant.start(prompt,{})
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==52
   for row in rows:
    own=[v for v in job['plan']['operations'] if v['target']==row['id']];assert own[0]['tool']==row['copy'];assert any(v['tool']==row['bind'] for v in own);assert sum(v['tool']=='assets.recolor' for v in own)==(2 if row['slot']=='battle_message_colors' else 1)
   content.save_batch(job['proposal']['drafts'])
   for row in rows:
    b=content.read_target('assets',row['id'])['value'];assert b['palette'][1]=='#2468ac';field='ui_tile_banks' if row['copy']=='assets.copy-ui-tiles' else 'ui_icons';assert b[field]=={row['slot']:next(iter(row['binding'].values()))}
   assert content.read_target('assets','ai_battle_message_colors')['value']['extra_palettes'][0][2]=='#ac2468'
  finally:studio.ROOT=original
 assert (original/'assets/editor/tilesets.json').read_bytes()==before
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,operations=52,scope='Seventeen dynamic battle sources copied, recolored and bound by actual Codex; unchanged proposal saved in isolated assets; both message palette banks edited. Runtime verification is separate.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
