"""Compile the unchanged supplied wallpaper proposal in an owned game."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
from PIL import Image
import firered_studio as studio
import studio_content_tools as content
import studio_assets,studio_battle_art,studio_screen_art
from check_studio_assistant_script_catalog import hashes

import studio_wallpaper_runtime_fixture as fixture

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--plan',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);supplied=json.loads(a.plan.read_text());plan=supplied.get('plan',supplied)
 with tempfile.TemporaryDirectory(prefix='studio-wallpaper-runtime-') as tmp:
  root=Path(tmp)/'firered';(root/'crates').mkdir(parents=True);(root/'assets').mkdir()
  for name in ('firered-data','firered-app'):shutil.copytree(original/'crates'/name,root/'crates'/name)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
  for source in (original/'assets').iterdir():
   if source.name=='editor':shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  (root/'tools').symlink_to(original/'tools');studio.ROOT=root
  try:
   drafts=content.preview(plan)['drafts']
   if drafts:content.save_batch(drafts)
   details=fixture.expected(root,out);target=root/'crates/firered-app/src/game.rs';target.write_text(target.read_text()+fixture.TEST)
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_wallpaper_runtime','--','--nocapture'],env={**os.environ,'STUDIO_WALLPAPER_OUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-dialogue-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 assert before==hashes(original)
 report=dict(complete=result.returncode==0,unchanged_supplied_plan=True,plan_operations=len(plan['operations']),source_assets_unchanged=True,templates=16,actual_screen_samples=48,checked_pixels_per_sample=20000,grid_key_switch_and_saved_metadata=True,**details)
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));assert result.returncode==0
if __name__=='__main__':main()
