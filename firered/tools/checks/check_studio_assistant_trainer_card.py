"""Actual Codex edits and binds all trainer-card star variants."""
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
   for slot in studio_ui_tiles.CARD_SLOTS:
    b=studio_ui_tiles.create(studio,'ai_ui_layout_'+slot,dict(slot=slot))
    requests.append(dict(slot=slot,id=b['id'],tiles=b['source_resource']['tile_order'],layout='front'))
   prompt='为五种训练师卡分别复制图块、把主调色板索引 1 改成 #d04080、在 front 的 x=0,y=0 绘制 2×1 矩形 entries=[5121,10242]、绑定完整图块组。每组依次 assets.copy-ui-tiles、assets.recolor、assets.paint-ui-layout、assets.bind-ui-tiles，共 20 操作。不修改其他内容，不写文件。每组绑定的 tiles 均为 tile_0 至 tile_223 按编号升序的完整列表。目标如下：'+json.dumps([{k:v for k,v in row.items() if k!='tiles'} for row in requests],ensure_ascii=False)
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert [op['tool'] for op in job['plan']['operations']]==['assets.copy-ui-tiles','assets.recolor','assets.paint-ui-layout','assets.bind-ui-tiles']*5
   content.save_batch(job['proposal']['drafts'])
   for row in requests:
    bundle=content.read_target('assets',row['id'])['value']
    assert bundle['palette'][1]=='#d04080'
    assert bundle['ui_tile_banks']=={row['slot']:row['tiles']}
    assert bundle['ui_tilemaps'][row['slot']][row['layout']][:2]==[5121,10242]
    (out/(row['slot']+'-bundle.json')).write_text(json.dumps(bundle))
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual copy and bind proposal saved unchanged in isolated assets.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
