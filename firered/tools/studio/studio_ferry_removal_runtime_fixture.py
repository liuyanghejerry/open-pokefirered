"""Saved retirement/migration plus actual replacement roundtrip and stale operands."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
GAME=r'''
#[cfg(test)] mod studio_ferry_removal_runtime {
 use super::*;
 fn tick(g:&mut FireRedGame,b:Option<GbButton>){let mut i=InputState::new();i.begin_frame();if let Some(b)=b{i.press(b)}g.update(&i);}
 fn picture(g:&mut FireRedGame,name:&str){let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39));g.draw(&mut fb);fb.save_png(&std::path::PathBuf::from(std::env::var("STUDIO_FERRY_PORT_OUTPUT").unwrap()).join(format!("{name}.png"))).unwrap();}
 fn talk(g:&mut FireRedGame){g.actor.set_facing(Direction::Up);tick(g,None);tick(g,Some(GbButton::A));for _ in 0..300{if g.script_overlay_kind()==Some("studio_ferry"){let owner=g.script_run.as_ref().and_then(|r|r.owner).unwrap();assert_eq!(g.npcs[owner].local_id.as_deref(),Some("LOCALID_STUDIO_CAPTAIN"));return}let b=g.dialogue.is_some().then_some(GbButton::A);tick(g,b);}panic!("captain menu did not open");}
 fn finish(g:&mut FireRedGame,map:&str,tile:(i32,i32)){let mut sailed=false;for _ in 0..500{if g.script_overlay_kind()==Some("ferry"){sailed=true;}if g.map.name()==map&&g.script_run.is_none()&&g.script_overlay.is_none(){break}let b=g.dialogue.is_some().then_some(GbButton::A);tick(g,b);}assert!(sailed);assert_eq!(g.map.name(),map);assert_eq!(g.actor.tile(),tile);assert!(!g.script_lock);for _ in 0..30{tick(g,None);}assert_eq!(g.fade_level,0.0);}
 #[test]fn retired_ids_routes_and_original_ports_are_resolved_without_reuse(){
  use firered_data::seagallop as f;
  assert_eq!(f::dock(11),None);assert_eq!(f::destination_name(11),None);assert!(!f::has_authored_route(12,11));
  assert_eq!(f::dock(13),Some(("Studio_AI_FerryEast",4,6)));assert_eq!(f::authored_destinations(12),vec![(13,"EAST DOCK")]);assert_eq!(f::authored_destinations(13),vec![(12,"SOUTH DOCK")]);
  assert!(f::eastbound(12,13));assert!(!f::eastbound(13,12));assert_eq!(f::ferry_number(12,13),43);
  assert_eq!(f::dock(0),Some(("VermilionCity",23,32)));assert_eq!(f::destination_name(0),Some("VERMILION"));
 }
 #[test]fn replacement_captain_and_preserved_captain_complete_roundtrip(){
  let mut g=FireRedGame::new("Studio_AI_FerrySouth").unwrap();g.teleport(7,6);for _ in 0..40{tick(&mut g,None);}talk(&mut g);picture(&mut g,"new-destination-menu");tick(&mut g,Some(GbButton::A));finish(&mut g,"Studio_AI_FerryEast",(4,6));assert_eq!(g.vars.get("VAR_0x8006"),13);picture(&mut g,"new-port-arrival");talk(&mut g);tick(&mut g,Some(GbButton::A));finish(&mut g,"Studio_AI_FerrySouth",(7,6));picture(&mut g,"preserved-port-return");
 }
 #[test]fn old_dynamic_destination_and_unregistered_custom_hop_cancel_without_a_scene(){
  for old_destination in [11,0]{let mut g=FireRedGame::new("Studio_AI_FerrySouth").unwrap();g.teleport(7,6);for _ in 0..40{tick(&mut g,None);}let music=g.sfx.current_bgm();g.vars.set("VAR_TEMP_1",old_destination);g.script_lock=true;
   g.script_run=Some(ScriptRun{label:"Studio_Ferry_LegacyDynamic".into(),owner:None,frames:vec![("Studio_Ferry_LegacyDynamic".into(),0)],last_trainer:None,wait:ScriptWait::None,delay:0});let mut sailed=false;
   for _ in 0..80{tick(&mut g,None);sailed|=g.script_overlay_kind()==Some("ferry");if g.script_run.is_none(){break}}
   assert!(!sailed);assert_eq!(g.vars.get("VAR_RESULT"),127);assert_eq!(g.map.name(),"Studio_AI_FerrySouth");assert_eq!(g.actor.tile(),(7,6));assert!(g.script_run.is_none());assert!(!g.script_lock);assert!(g.script_overlay.is_none());assert_eq!(g.sfx.current_bgm(),music);assert_eq!(g.fade_level,0.0);
  }
 }
}
'''
