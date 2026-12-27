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
   import studio_ui_tiles as tiles
   rows=[]
   for slot,(_,count) in tiles.FIELD_STREAKS.items():
    bank=tiles.create(studio,'probe',dict(slot=slot));ink=next(p for tile in bank['tiles'] for p in tile['pixels'] if p)
    rows.append(dict(id='ai_'+slot,slot=slot,count=count,ink=ink,entries=[0,1025,2050,3075,3,2050,1025,0]))
   prompt='为以下两组室内外秘传技横幅创建图块与布局草稿。每组依次做4个操作：assets.copy-ui-tiles（slot），assets.recolor（palette_index=0，指定ink索引改为#2468ac），assets.paint-ui-layout（slot，layout=banner，x=4,y=2,width=4,height=2，entries按该行给出的8项原样写入），assets.bind-ui-tiles（slot，tiles为tile_0至tile_(count-1)原生顺序）。共8个操作。保留其他颜色、像素和布局。不要写文件，只返回整组工具方案。行参数：'+json.dumps(rows,ensure_ascii=False)
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=assistant.start(prompt,{})
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert len(job['plan']['operations'])==8
   for row in rows:
    own=[v for v in job['plan']['operations'] if v['target']==row['id']]
    assert [v['tool'] for v in own]==['assets.copy-ui-tiles','assets.recolor','assets.paint-ui-layout','assets.bind-ui-tiles']
   content.save_batch(job['proposal']['drafts'])
   for row in rows:
    bank=content.read_target('assets',row['id'])['value'];assert bank['palette'][row['ink']]=='#2468ac'
    assert bank['ui_tile_banks'][row['slot']]==['tile_'+str(i) for i in range(row['count'])]
    reference=tiles.native_layout(studio,row['slot'],'banner');actual=bank['ui_tilemaps'][row['slot']]['banner']
    for y in range(10):
     for x in range(32):assert actual[y*32+x]==(row['entries'][(y-2)*4+x-4] if 4<=x<8 and 2<=y<4 else reference[y*32+x])

  finally:studio.ROOT=original
 assert (original/'assets/editor/tilesets.json').read_bytes()==before
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,operations=8,scope='Actual Codex copies/recolors/paints/binds both full field-move tile banks and 32x10 layouts; exact proposal saved in isolation. Runtime checked separately.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
