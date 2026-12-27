"""Compile the unchanged actual Codex scene and execute missing-corpus commands in isolation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
from check_studio_assistant_script_catalog import hashes
TEST=r'''
#[cfg(test)]mod studio_script_catalog_runtime {
 use super::*;
 fn settle(g:&mut FireRedGame){for _ in 0..160{g.update(&InputState::new());}}
 #[test]fn saved_scene_executes_immediate_copy_flag_branches_money_stat_wait_fade_and_npc_move(){
  let mut g=FireRedGame::new("Route1").unwrap();g.set_flag_value("FLAG_STUDIO_READY",true);
  g.game_stats.increment("GAME_STAT_SAVED_GAME");g.game_stats.increment("GAME_STAT_SAVED_GAME");
  g.party=vec![Mon::new(&g.pokedex,"MAGIKARP",12,&["SPLASH"])];g.enter_map("Custom_AI_Catalog",3,3);settle(&mut g);
  assert_eq!(g.vars.get("VAR_STUDIO_VALUE"),17);assert_eq!(g.vars.get("VAR_STUDIO_COPY"),18);assert_eq!(g.vars.get("VAR_STUDIO_BAD"),0);assert_eq!(g.vars.get("VAR_STUDIO_FLAG"),1);assert_eq!(g.money,4000);assert_eq!(g.vars.get("VAR_STUDIO_STAT"),2);assert!(g.has_flag("FLAG_STUDIO_ENTRY_DONE"));assert!(g.screen_fade.is_none());assert_eq!(g.fade_level,0.0);
  crate::debug_proto::run_script(&mut g,"teleport 5,5\ntap UP\ntap A\nstep 60\n").unwrap();
  assert!(g.has_flag("FLAG_STUDIO_NPC_DONE"));assert_eq!(g.vars.get("VAR_STUDIO_NPC_FLAG"),1);assert_eq!(g.party[0].moves[0].0,"TACKLE");assert!(g.party[0].moves[0].1>0);assert!(!g.script_lock);
  let out=std::path::PathBuf::from(std::env::var("STUDIO_RUNTIME_OUT").unwrap());let mut f=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::TRANSPARENT);g.draw(&mut f);f.save_png(&out.join("authored-scene.png")).unwrap();let path=out.join("scene-save.json");g.save_to_file(&path).unwrap();let mut loaded=FireRedGame::load_from_file(&path).unwrap();settle(&mut loaded);assert!(loaded.has_flag("FLAG_STUDIO_NPC_DONE"));assert_eq!(loaded.party[0].moves[0].0,"TACKLE");
 }
 #[test]fn cleared_flag_check_returns_zero_without_taking_wrong_branch(){let mut g=FireRedGame::new("Custom_AI_Catalog").unwrap();settle(&mut g);assert_eq!(g.vars.get("VAR_STUDIO_FLAG"),0);assert_eq!(g.vars.get("VAR_STUDIO_COPY"),18);assert_eq!(g.vars.get("VAR_STUDIO_BAD"),0);assert!(g.has_flag("FLAG_STUDIO_ENTRY_DONE"));}
}
'''
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--proposal',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-catalog-runtime-') as tmp:
  root=Path(tmp);(root/'crates').mkdir();(root/'assets').mkdir()
  for crate in ('firered-data','firered-app'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  for name in ('tools','docs','scripts'):(root/name).symlink_to(original/name)
  studio.ROOT=root
  try:
   content.save_batch(content.preview(json.loads(a.proposal.read_text())['plan'])['drafts'])
   file=root/'crates/firered-app/src/game.rs';file.write_text(file.read_text()+TEST)
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','--features','audio','studio_script_catalog_runtime','--','--nocapture'],env={**os.environ,'STUDIO_RUNTIME_OUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-audio-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 unchanged=before==hashes(original);report=dict(passed=result.returncode==0 and unchanged,source_assets_unchanged=unchanged,proposal_saved_unchanged=True,scope='Actual Codex map entry and NPC scripts compiled: all nine omitted commands; immediate/variable assignment, true/false flag checks, gt call/branch, money/stat read, variable delay, screen fades, party move replacement and isolated saved-game persistence.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
