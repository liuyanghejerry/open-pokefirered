"""Actual Codex copies/recolors/binds the egg/shards and the shared hatch/trade backdrop."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;before=(original/'assets/editor/tilesets.json').read_bytes()
 with tempfile.TemporaryDirectory(prefix='studio-hatch-art-') as temp:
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
   for slot,color in [('hatch_egg','#2468ac'),('hatch_shards','#b84c70')]:
    b=icons.create(studio,'probe',dict(slot=slot));ink=next(i for f in b['sprites'][0]['frames'] for i in f if i)
    rows.append(dict(id='ai_'+slot,slot=slot,copy='assets.copy-ui-icons',bind='assets.bind-ui-icons',binding=dict(sprite=slot),ink=ink,color=color,palette_index=0))
   b=tiles.create(studio,'probe',dict(slot='hatch_trade'))
   rows.append(dict(id='ai_hatch_trade',slot='hatch_trade',copy='assets.copy-ui-tiles',bind='assets.bind-ui-tiles',binding=dict(tiles=b['source_resource']['tile_order']),ink=1,color='#4078b0',palette_index=3))
   prompt='分别复制、改色并绑定以下3组孵蛋及交换素材。每组用 copy、assets.recolor、bind 三个工具。改色按行中 palette_index、ink、color，binding 是绑定参数。再给 ai_hatch_trade 使用两次 assets.paint-ui-layout：slot=hatch_trade、layout=shadow，第一次 x=0,y=0,width=3,height=1,entries=[13330,14354,15378]（图块18的水平、垂直、双翻转，调色板3）；第二次 x=63,y=31,width=1,height=1,entries=[15519]（最右下角图块159双翻转，调色板3）。保留其他图块、像素、索引、帧序及颜色，不写文件，只返回11个操作：'+json.dumps(rows,ensure_ascii=False)
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=assistant.start(prompt,{})
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==11
   for row in rows:
    own=[v for v in job['plan']['operations'] if v['target']==row['id']];assert own[0]['tool']==row['copy'];assert any(v['tool']==row['bind'] for v in own);assert sum(v['tool']=='assets.recolor' for v in own)==1
   content.save_batch(job['proposal']['drafts'])
   for row in rows:
    b=content.read_target('assets',row['id'])['value'];assert ([b['palette'],*b['extra_palettes']][row['palette_index']] if row['copy']=='assets.copy-ui-tiles' else b['palette'])[row['ink']]==row['color'];field='ui_tile_banks' if row['copy']=='assets.copy-ui-tiles' else 'ui_icons';assert b[field]=={row['slot']:next(iter(row['binding'].values()))}
   b=content.read_target('assets','ai_hatch_trade')['value'];assert b['ui_tilemaps']['hatch_trade']['shadow'][:3]==[13330,14354,15378];assert b['ui_tilemaps']['hatch_trade']['shadow'][-1]==15519
  finally:studio.ROOT=original
 assert (original/'assets/editor/tilesets.json').read_bytes()==before
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,operations=11,scope='Three hatch/trade sources copied, visible native ink recolored and bound by actual Codex; unchanged proposal saved in isolated assets. Two native-numbered layout edits cover flips and the far corner. Runtime verification is separate.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
