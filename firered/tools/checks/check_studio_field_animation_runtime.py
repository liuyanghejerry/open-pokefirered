"""Compile saved field animation settings in an owned disposable game."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
from check_studio_assistant_script_catalog import hashes

import studio_field_animation_runtime_fixture as fixture

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--plan',type=Path);p.add_argument('--mode',choices=['native','authored','edge','minimal'],default='authored');a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);supplied=json.loads(a.plan.read_text()) if a.plan else dict(operations=[]);plan=supplied.get('plan',supplied)
 with tempfile.TemporaryDirectory(prefix='studio-field-animation-runtime-') as tmp:
  root=Path(tmp)/'firered';(root/'crates').mkdir(parents=True);(root/'assets').mkdir()
  for name in ('firered-data','firered-app'):shutil.copytree(original/'crates'/name,root/'crates'/name)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
  for source in (original/'assets').iterdir():
   if source.name=='editor':shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  (root/'tools').symlink_to(original/'tools');studio.ROOT=root
  try:
   drafts=content.preview(plan if a.mode=='authored' else dict(operations=[]))['drafts']
   if drafts:content.save_batch(drafts)
   if a.mode=='edge':
    r=studio.read_record('field-animation','overview');v=r['value'];v.update(toss_frames=180,hold_frames=0,scroll_speed=0,mon_speed=64,open_x_speed=64,open_y_speed=32,close_y_speed=32,banner_speed=32,outdoor_top=79,outdoor_center=79,outdoor_bottom=80,indoor_top=0,indoor_bottom=1);studio.save_record('field-animation','overview',v,r['revision'])
   if a.mode=='minimal':
    r=studio.read_record('field-animation','overview');v=r['value'];v.update(toss_frames=0,hold_frames=0,scroll_speed=0,mon_speed=1,mon_stop_x=176,mon_y=96,open_x_speed=1,open_y_speed=1,close_y_speed=1,banner_speed=1,outdoor_top=0,outdoor_center=0,outdoor_bottom=159,indoor_top=0,indoor_bottom=159);studio.save_record('field-animation','overview',v,r['revision'])
   config=fixture.expected(root,out);target=root/'crates/firered-app/src/game.rs';target.write_text(target.read_text()+fixture.TEST)
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_field_animation_runtime','--','--nocapture'],env={**os.environ,'STUDIO_FIELD_ANIMATION_OUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-dialogue-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 assert before==hashes(original)
 report=dict(passed=result.returncode==0,mode=a.mode,supplied_plan_unchanged=a.mode=='authored',source_assets_unchanged=True,config=config,scope='Actual saved config: exact derived stage durations, selected party member, five-pose toss drawing, overlay completion, full window/streak pixels, Teleport/Dig handoff. Edge/minimal modes deliberately change saved config for zero/large timing guards.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));assert result.returncode==0
if __name__=='__main__':main()
