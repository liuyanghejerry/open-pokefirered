"""Run native map-entry and save regressions from an owned checkout, never a user save slot."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
TESTS=['save_round_trip_preserves_state','menu_save_and_load_via_input','load_from_file_restores_map','temp_flags_clear_with_every_map_load','the_lab_entry_walk_carries_the_player_eight_tiles','lab_entry_scene_runs_the_onframe_choose_starter','game_stats_count_and_ride_the_save','a_map_script_pins_an_object_and_saves_the_bgm']
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--test',action='append');a=p.parse_args();tests=a.test or TESTS;out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;results={}
 with tempfile.TemporaryDirectory(prefix='studio-native-entry-') as tmp:
  root=Path(tmp);(root/'crates').mkdir()
  for crate in ('firered-data','firered-app'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
  (root/'assets').symlink_to(original/'assets');(root/'tools').symlink_to(original/'tools');manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
  with (out/'test.log').open('w') as log:
   for name in tests:
    result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','--features','audio','game::tests::'+name,'--','--exact','--nocapture'],cwd=root,env={**os.environ,'CARGO_TARGET_DIR':str(original/'target/studio-entry-regression')},stdout=log,stderr=subprocess.STDOUT)
    results[name]=result.returncode==0
    if result.returncode:break
  text=(out/'test.log').read_text();assert text.count('1 passed; 0 failed')==len(tests),text[-3000:]
 report=dict(passed=all(results.values()),tests=results,scope='Native map entry and save/load regression in disposable crates; no user save location used.');(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
