"""Round-trip actual NPC interactions plus scroll, cancel and empty graph paths."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
GAME=r'''
#[cfg(test)] mod studio_ferry_network_runtime {
 use super::*;
 fn tick(g:&mut FireRedGame,button:Option<GbButton>){let mut input=InputState::new();input.begin_frame();if let Some(b)=button{input.press(b)}g.update(&input);}
 fn output()->std::path::PathBuf{std::env::var("STUDIO_FERRY_PORT_OUTPUT").unwrap().into()}
 fn picture(g:&mut FireRedGame,name:&str){let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39));g.draw(&mut fb);fb.save_png(&output().join(format!("{name}.png"))).unwrap();}
 fn wait_menu(g:&mut FireRedGame){for _ in 0..300{if g.script_overlay_kind()==Some("studio_ferry"){return}let a=g.dialogue.is_some().then_some(GbButton::A);tick(g,a);}panic!("menu did not open: map={}, lock={}",g.map.name(),g.script_lock);}
 fn talk(g:&mut FireRedGame){g.actor.set_facing(Direction::Up);tick(g,None);tick(g,Some(GbButton::A));wait_menu(g);let owner=g.script_run.as_ref().and_then(|r|r.owner).expect("captain owns the interaction");assert_eq!(g.npcs[owner].local_id.as_deref(),Some("LOCALID_STUDIO_CAPTAIN"));}
 fn finish(g:&mut FireRedGame,map:&str,tile:(i32,i32)){
  let mut crossing=false;
  for _ in 0..500{if g.script_overlay_kind()==Some("ferry"){crossing=true;}if g.map.name()==map&&g.script_run.is_none()&&g.script_overlay.is_none(){break}let a=g.dialogue.is_some().then_some(GbButton::A);tick(g,a);}
  assert!(crossing);assert_eq!(g.map.name(),map);assert_eq!(g.actor.tile(),tile);assert!(!g.script_lock);
  for _ in 0..30{tick(g,None);}assert_eq!(g.fade_level,0.0);
 }
 #[test]fn edited_graph_selects_ids_and_overrides_pairwise_direction_and_number(){
  use firered_data::seagallop as f;
  assert_eq!(f::dock(11),Some(("Studio_AI_FerryNorth",4,6)));assert_eq!(f::dock(12),Some(("Studio_AI_FerrySouth",7,6)));
  assert_eq!(f::authored_destinations(11).len(),9);assert_eq!(f::authored_destinations(12),vec![(11,"NORTH DOCK")]);assert!(f::authored_destinations(0).is_empty());
  assert!(!f::eastbound(11,12));assert!(f::eastbound(12,11));assert_eq!(f::ferry_number(11,12),42);assert_eq!(f::ferry_number(12,11),42);
  assert!(f::eastbound(0,126));assert_eq!(f::dock(127),None);
 }
 #[test]fn both_real_captains_scroll_select_and_return_control_after_round_trip(){
  let mut g=FireRedGame::new("Studio_AI_FerryNorth").unwrap();g.teleport(4,6);for _ in 0..40{tick(&mut g,None);}
  talk(&mut g);for _ in 0..8{tick(&mut g,Some(GbButton::Down));tick(&mut g,None);}
  assert!(matches!(g.script_overlay,Some(ScriptOverlay::StudioFerry{cursor:8,top:1})));picture(&mut g,"outbound-menu");
  tick(&mut g,Some(GbButton::A));finish(&mut g,"Studio_AI_FerrySouth",(7,6));assert_eq!(g.vars.get("VAR_0x8006"),12);picture(&mut g,"south-arrival");
  talk(&mut g);picture(&mut g,"return-menu");tick(&mut g,Some(GbButton::A));finish(&mut g,"Studio_AI_FerryNorth",(4,6));assert_eq!(g.vars.get("VAR_0x8006"),11);picture(&mut g,"north-return");
 }
 #[test]fn cancel_exit_and_no_routes_do_not_travel_or_leave_a_lock(){
  for exit_row in [false,true]{let mut g=FireRedGame::new("Studio_AI_FerrySouth").unwrap();g.teleport(7,6);for _ in 0..40{tick(&mut g,None);}talk(&mut g);
   if exit_row{tick(&mut g,Some(GbButton::Down));tick(&mut g,None);tick(&mut g,Some(GbButton::A));}else{tick(&mut g,Some(GbButton::B));}
   for _ in 0..240{let a=g.dialogue.is_some().then_some(GbButton::A);tick(&mut g,a);if g.script_run.is_none()&&g.dialogue.is_none(){break}}
   assert_eq!(g.map.name(),"Studio_AI_FerrySouth");assert_eq!(g.actor.tile(),(7,6));assert!(!g.script_lock);assert!(g.script_overlay.is_none());
  }
  let mut g=FireRedGame::new("VermilionCity").unwrap();g.teleport(23,32);g.script_run=Some(ScriptRun{label:"Studio_Ferry_Empty".into(),owner:None,frames:vec![("Studio_Ferry_Empty".into(),0)],last_trainer:None,wait:ScriptWait::None,delay:0});wait_menu(&mut g);picture(&mut g,"empty-menu");tick(&mut g,Some(GbButton::A));
  for _ in 0..240{let a=g.dialogue.is_some().then_some(GbButton::A);tick(&mut g,a);if g.script_run.is_none()&&g.dialogue.is_none(){break}}
  assert_eq!(g.map.name(),"VermilionCity");assert_eq!(g.actor.tile(),(23,32));assert!(!g.script_lock);assert!(g.script_overlay.is_none());
 }
}
'''
