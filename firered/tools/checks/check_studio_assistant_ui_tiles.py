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
 with tempfile.TemporaryDirectory(prefix='studio-ai-ui-tiles-') as temp:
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
    b=studio_ui_tiles.create(studio,'ai_ui_tiles_'+slot,dict(slot=slot))
    requests.append(dict(slot=slot,id=b['id'],tiles=b['source_resource']['tile_order']))
   prompt='为队伍页和宝可梦详情页各创建独立可编辑界面图块副本。每组依次调用 assets.copy-ui-tiles、assets.recolor（主调色板索引 1 改为 #2468ac）、assets.bind-ui-tiles。完整保留图块编号列表、其他调色板和像素，不写文件，只生成 6 个操作。目标和完整编号如下：'+json.dumps(requests,ensure_ascii=False)
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert [op['tool'] for op in job['plan']['operations']]==['assets.copy-ui-tiles','assets.recolor','assets.bind-ui-tiles']*2
   content.save_batch(job['proposal']['drafts'])
   for row in requests:
    bundle=content.read_target('assets',row['id'])['value']
    assert bundle['ui_tile_banks']=={row['slot']:row['tiles']}
    assert bundle['palette'][1]=='#2468ac'
    (out/(row['slot']+'-bundle.json')).write_text(json.dumps(bundle))
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual copy and bind proposal saved unchanged in isolated assets.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
