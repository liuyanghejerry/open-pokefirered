"""Actual Codex converts a sprite frame and stamps the prefab."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--ground',action='store_true');args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
 original=studio.ROOT;names=('editor/tilesets.json','editor/map-layouts.json');before={n:(original/'assets'/n).read_bytes() for n in names}
 with tempfile.TemporaryDirectory(prefix='studio-ai-sprite-prefab-') as temp:
  repo=Path(temp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  for name in ('docs','crates'):(root/name).symlink_to(original/name)
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in names:shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   from test_studio_sprite_prefab import bundle as fixture_bundle
   import studio_assets
   source=fixture_bundle()
   if args.ground:
    source['extra_palettes']=[['#000000','#778899']+['#000000']*14]
    source['tiles']=[dict(id='ground',name='Ground',palette_index=1,pixels=[1]*64)]
    source['metatiles']=[dict(id='grass',name='Grass',tiles=[dict(tile='ground',flip_x=True)]*4+[None]*4,layer=0,collision=0,elevation=3,behavior=0)]
    source['sprites'][0]['frames'][0]=[0 if i%3==0 else ink for i,ink in enumerate(source['sprites'][0]['frames'][0])]
   studio_assets.save(root,source,'new')
   (out/'source-bundle.json').write_text(json.dumps(source))
   initial=hashes(root)
   prompt='使用已有素材集 sprite_prefab_test 中的 tree 精灵第0帧生成 tree_map 预制件，碰撞3、高度3、普通层0。将素材集挂载到 PalletTown，再把预制件放到 x=4,y=8。严格用 assets.sprite-to-prefab、map.mount、map.stamp 三个操作，不修改其他内容，不写文件。'
   if args.ground:prompt+=' 转换时使用素材集内 grass 元瓦片作为 ground，使精灵透明部分透出底层地面。'
   (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
   assert not job.get('error'),job.get('error');assert initial==hashes(root)
   assert [op['tool'] for op in job['plan']['operations']]==['assets.sprite-to-prefab','map.mount','map.stamp']
   content.save_batch(job['proposal']['drafts'])
   bundle=content.read_target('assets','sprite_prefab_test')['value']
   assert bundle['sprites']==source['sprites']
   if args.ground:
    assert json.loads(job['plan']['operations'][0]['args_json'])['ground']=='grass'
    m=next(m for m in bundle['metatiles'] if m['id']==bundle['prefabs'][0]['cells'][0]);assert all(p and p['tile']=='ground' for p in m['tiles'][:4])
   assert bundle['prefabs'][0]['width']==2 and bundle['prefabs'][0]['height']==3
   blocks=studio.read_map('PalletTown')['blocks'];width=studio.read_map('PalletTown')['width']
   assert (blocks[8*width+4]>>10)&3==3
   (out/'converted-bundle.json').write_text(json.dumps(bundle))
  finally:studio.ROOT=original
 assert all((original/'assets'/n).read_bytes()==raw for n,raw in before.items())
 report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual sprite conversion, mount and stamp proposal saved unchanged in isolated assets.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
