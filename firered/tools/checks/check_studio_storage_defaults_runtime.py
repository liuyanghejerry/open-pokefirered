"""Compile the unchanged supplied storage-default proposal in an owned game."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
from PIL import Image
import firered_studio as studio
import studio_content_tools as content
import studio_assets,studio_battle_art,studio_screen_art
from check_studio_assistant_script_catalog import hashes

import studio_wallpaper_runtime_fixture as pictures
import studio_storage_defaults_runtime_fixture as fixture

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--submitted',type=Path,required=True);p.add_argument('--native-intro',action='store_true');a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);supplied=json.loads(a.submitted.read_text());drafts=supplied['drafts']
 with tempfile.TemporaryDirectory(prefix='studio-wallpaper-runtime-') as tmp:
  root=Path(tmp)/'firered';(root/'crates').mkdir(parents=True);(root/'assets').mkdir()
  for name in ('firered-data','firered-app'):shutil.copytree(original/'crates'/name,root/'crates'/name)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
  for source in (original/'assets').iterdir():
   if source.name=='editor':shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  (root/'tools').symlink_to(original/'tools');studio.ROOT=root
  try:
   content.save_batch(drafts);pictures.expected(root,out);expected=studio.read_record('new-game','overview')['value'];assert expected==drafts[0]['value'];(out/'expected.json').write_text(json.dumps(expected,indent=2))
   if a.native_intro:
    row=studio.read_record('new-game','overview');row['value']['intro']='native';studio.save_record('new-game','overview',row['value'],row['revision']);(out/'derived-native-config.json').write_text(json.dumps(row['value'],indent=2))
    candidates=[p for p in (root/'crates/firered-app/src/game/tests').glob('*.rs') if '    fn new_game_intro_scene_flow()' in p.read_text()]
    assert len(candidates)==1, 'Cannot locate the native intro regression'
    target=candidates[0];source=target.read_text();start=source.index('    fn new_game_intro_scene_flow()');end=source.index('\n    /// M550:',start);body=source[start:end].replace('fn new_game_intro_scene_flow()','fn studio_storage_defaults_runtime_native_intro_naming_and_boxes()');at=body.rfind('\n    }');body=body[:at]+'''
        for (i,row) in firered_data::new_game::settings().storage_boxes.iter().enumerate(){assert_eq!(g.pc_boxes[i].name,row.name);assert_eq!(g.pc_boxes[i].wallpaper,row.wallpaper);assert_eq!(g2.pc_boxes[i].name,row.name);assert_eq!(g2.pc_boxes[i].wallpaper,row.wallpaper);}
'''+body[at:];target.write_text(source[:start]+body+source[end:])
   else:
    for filename,test in [('game.rs',fixture.GAME),('title.rs',fixture.TITLE)]:
     target=root/'crates/firered-app/src'/filename;target.write_text(target.read_text()+test)
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_storage_defaults_runtime','--','--nocapture'],env={**os.environ,'STUDIO_DEFAULT_BOX_OUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-dialogue-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 assert before==hashes(original)
 report=dict(complete=result.returncode==0,submitted_drafts_saved_unchanged=True,derived_intro_native=a.native_intro,source_assets_unchanged=True,boxes=14,actual_menu_new_game_and_continue=not a.native_intro,native_intro_naming_handoff=a.native_intro,player_save_metadata_preserved=True,explicit_preview_native_defaults=not a.native_intro,configured_wallpaper_samples=0 if a.native_intro else 3)
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));assert result.returncode==0
if __name__=='__main__':main()
