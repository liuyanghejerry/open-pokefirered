"""Actual Codex copies, recolors and binds all three new-game portraits."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;names=('editor/tilesets.json',);before={n:(original/'assets'/n).read_bytes() for n in names}
 with tempfile.TemporaryDirectory(prefix='studio-ai-ui-layout-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in names:shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   initial=hashes(root)
   import studio_ui_tiles
   requests=[]
   for slot in ('party','summary'):
    b=studio_ui_tiles.create(studio,'ai_ui_layout_'+slot,dict(slot=slot))
    requests.append(dict(slot=slot,id=b['id'],tiles=b['source_resource']['tile_order'],layout='bg_map' if slot=='party' else 'page_info_map'))
   prompt='分别复制队伍和详情页界面图块，在指定 layout 的 x=0,y=0 处绘制 2×1 矩形，entries 为 [5121,10242]（含调色板和翻转位），然后绑定完整图块组。每组依次 assets.copy-ui-tiles、assets.paint-ui-layout、assets.bind-ui-tiles，共 6 操作。保留其他像素、配色和布局；不写文件。目标与顺序如下：'+json.dumps(requests,ensure_ascii=False)
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert [op['tool'] for op in job['plan']['operations']]==['assets.copy-ui-tiles','assets.paint-ui-layout','assets.bind-ui-tiles']*2
   content.save_batch(job['proposal']['drafts'])
   for row in requests:
    bundle=content.read_target('assets',row['id'])['value']
    assert bundle['ui_tile_banks']=={row['slot']:row['tiles']}
    assert bundle['ui_tilemaps'][row['slot']][row['layout']][:2]==[5121,10242]
    (out/(row['slot']+'-bundle.json')).write_text(json.dumps(bundle))
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual copy and bind proposal saved unchanged in isolated assets.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
