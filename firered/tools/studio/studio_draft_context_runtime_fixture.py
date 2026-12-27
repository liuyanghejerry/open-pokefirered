"""The exact map-panel submitted binding and inline text run in the engine."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST=r'''
#[cfg(test)]mod studio_draft_context_runtime {
 use super::*;
 #[test]fn saved_map_binding_uses_inline_text_and_preserves_the_old_gift(){
  let mut g=FireRedGame::new("Custom_Mon_Gift").unwrap();let before=g.party.len();crate::debug_proto::run_script(&mut g,"teleport 5,5\ntap UP\ntap A\nstep 160\n").unwrap();assert!(g.dialogue.as_ref().unwrap().text().contains("Edited beside the map"));assert_eq!(g.party.len(),before);assert!(firered_data::object_scripts::get("Studio_Mon_Gift").is_some());
  crate::debug_proto::run_script(&mut g,"tap A\nstep 60\n").unwrap();assert!(!g.script_lock);let path=std::path::PathBuf::from(std::env::var("STUDIO_RUNTIME_OUT").unwrap()).join("context-save.json");g.save_to_file(&path).unwrap();let mut g=FireRedGame::load_from_file(&path).unwrap();crate::debug_proto::run_script(&mut g,"teleport 5,5\ntap UP\ntap A\nstep 160\n").unwrap();assert!(g.dialogue.as_ref().unwrap().text().contains("Edited beside the map"));assert_eq!(g.party.len(),before);
 }
}
'''
