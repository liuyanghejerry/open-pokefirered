"""Saved retirement/migration plus actual replacement roundtrip and stale operands."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
GAME=r'''
#[cfg(test)] mod studio_ferry_conditions_runtime {
 use super::*;
 fn tick(g:&mut FireRedGame,b:Option<GbButton>){let mut i=InputState::new();i.begin_frame();if let Some(b)=b{i.press(b)}g.update(&i);}
 fn picture(g:&mut FireRedGame,name:&str){let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39));g.draw(&mut fb);fb.save_png(&std::path::PathBuf::from(std::env::var("STUDIO_FERRY_PORT_OUTPUT").unwrap()).join(format!("{name}.png"))).unwrap();}
 fn talk(g:&mut FireRedGame){g.actor.set_facing(Direction::Up);tick(g,None);tick(g,Some(GbButton::A));for _ in 0..300{if g.script_overlay_kind()==Some("studio_ferry"){let owner=g.script_run.as_ref().and_then(|r|r.owner).unwrap();assert_eq!(g.npcs[owner].local_id.as_deref(),Some("LOCALID_STUDIO_CAPTAIN"));return}let b=g.dialogue.is_some().then_some(GbButton::A);tick(g,b);}panic!("captain menu did not open");}
 fn finish(g:&mut FireRedGame,map:&str,tile:(i32,i32)){let mut sailed=false;for _ in 0..500{if g.script_overlay_kind()==Some("ferry"){sailed=true;}if g.map.name()==map&&g.script_run.is_none()&&g.script_overlay.is_none(){break}let b=g.dialogue.is_some().then_some(GbButton::A);tick(g,b);}assert!(sailed);assert_eq!(g.map.name(),map);assert_eq!(g.actor.tile(),tile);assert!(!g.script_lock);for _ in 0..30{tick(g,None);}assert_eq!(g.fade_level,0.0);}
 fn ready()->FireRedGame{let mut g=FireRedGame::new("Studio_AI_FerryNorth").unwrap();g.teleport(4,6);for _ in 0..40{tick(&mut g,None);}g.vars.set("VAR_0x8004",11);g.set_flag("FLAG_STUDIO_FERRY_OPEN");g.clear_flag("FLAG_STUDIO_FERRY_CLOSED");g.vars.set("VAR_STUDIO_FERRY_PROGRESS",3);assert!(g.bag.add("TRI_PASS",1));g}
 #[test]fn each_requirement_hides_destination_and_blocks_direct_scene_without_state_mutation(){
  for missing in 0..4 {let mut g=ready();match missing{0=>g.clear_flag("FLAG_STUDIO_FERRY_OPEN"),1=>g.set_flag("FLAG_STUDIO_FERRY_CLOSED"),2=>g.vars.set("VAR_STUDIO_FERRY_PROGRESS",2),_=>{g.bag.take("TRI_PASS");}}
   assert!(g.studio_ferry_destinations().is_empty());talk(&mut g);picture(&mut g,&format!("closed-{missing}"));tick(&mut g,Some(GbButton::A));for _ in 0..240{let b=g.dialogue.is_some().then_some(GbButton::A);tick(&mut g,b);if g.script_run.is_none(){break}}assert_eq!(g.map.name(),"Studio_AI_FerryNorth");assert!(!g.script_lock);
   let music=g.sfx.current_bgm();g.script_run=Some(ScriptRun{label:"Studio_ConditionalDirect".into(),owner:None,frames:vec![("Studio_ConditionalDirect".into(),0)],last_trainer:None,wait:ScriptWait::None,delay:0});let mut sailed=false;
   for _ in 0..80{tick(&mut g,None);sailed|=g.script_overlay_kind()==Some("ferry");if g.script_run.is_none(){break}}
   assert!(!sailed);assert_eq!(g.vars.get("VAR_RESULT"),127);assert_eq!(g.actor.tile(),(4,6));assert!(!g.script_lock);assert!(g.script_overlay.is_none());assert_eq!(g.sfx.current_bgm(),music);assert_eq!(g.fade_level,0.0);
  }
 }
 #[test]fn saved_flags_progress_and_ticket_unlock_actual_captain_roundtrip_without_consumption(){
  let mut g=ready();let saved=g.to_save();let json=serde_json::to_string(&saved).unwrap();let saved=serde_json::from_str(&json).unwrap();g.load_save(&saved);g.vars.set("VAR_0x8004",11);
  assert_eq!(g.studio_ferry_destinations(),vec![(12,"SOUTH DOCK")]);assert_eq!(g.bag.count("TRI_PASS"),1);talk(&mut g);picture(&mut g,"open-menu");tick(&mut g,Some(GbButton::A));finish(&mut g,"Studio_AI_FerrySouth",(7,6));assert_eq!(g.bag.count("TRI_PASS"),1);picture(&mut g,"arrival");
  g.clear_flag("FLAG_STUDIO_FERRY_OPEN");g.set_flag("FLAG_STUDIO_FERRY_CLOSED");g.vars.set("VAR_STUDIO_FERRY_PROGRESS",0);g.bag.take("TRI_PASS");talk(&mut g);assert_eq!(g.studio_ferry_destinations(),vec![(11,"NORTH DOCK")]);tick(&mut g,Some(GbButton::A));finish(&mut g,"Studio_AI_FerryNorth",(4,6));picture(&mut g,"unrestricted-return");
 }
 #[test]fn dropping_ticket_while_menu_open_rechecks_current_requirements(){
  let mut g=ready();talk(&mut g);assert_eq!(g.studio_ferry_destinations().len(),1);g.bag.take("TRI_PASS");tick(&mut g,Some(GbButton::A));for _ in 0..240{let b=g.dialogue.is_some().then_some(GbButton::A);tick(&mut g,b);if g.script_run.is_none(){break}}
  assert_eq!(g.vars.get("VAR_RESULT"),127);assert_eq!(g.map.name(),"Studio_AI_FerryNorth");assert_eq!(g.actor.tile(),(4,6));assert!(!g.script_lock);assert!(g.script_overlay.is_none());
 }
}
'''
