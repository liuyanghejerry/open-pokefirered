"""Actual native ferry menu/script/crossing uses the saved authored port."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
GAME=r'''
#[cfg(test)] mod studio_ferry_ports_runtime {
 use super::*;
 fn tick(g:&mut FireRedGame,button:Option<GbButton>){let mut input=InputState::new();input.begin_frame();if let Some(b)=button{input.press(b)}g.update(&input);}
 #[test] fn saved_destination_name_map_and_coordinates_are_consumed(){
  use firered_data::seagallop as f;
  assert_eq!(f::dock(3),Some(("Studio_AI_FerryHarbor",4,6)));
  assert_eq!(f::destination_name(3),Some("AI HARBOR"));
  assert_eq!(f::dock(0),Some(("VermilionCity",23,32)));assert_eq!(f::destination_name(0),Some("VERMILION"));
  assert_eq!(f::dock(254),None);assert_eq!(f::dock(200),None);
 }
 #[test] fn original_port_script_selects_crosses_and_releases_at_custom_harbor(){
  let mut g=FireRedGame::new("FiveIsland_Harbor").unwrap();g.teleport(8,6);g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F",5);
  g.script_run=Some(ScriptRun{label:"FiveIsland_Harbor_EventScript_Sailor".into(),owner:None,frames:vec![("FiveIsland_Harbor_EventScript_Sailor".into(),0)],last_trainer:None,wait:ScriptWait::None,delay:0});
  for _ in 0..120{if g.script_overlay_kind()==Some("seagallop"){break}let button=g.dialogue.is_some().then_some(GbButton::A);tick(&mut g,button);}
  assert_eq!(g.script_overlay_kind(),Some("seagallop"));assert!(g.seagallop_rows(0).iter().any(|r|r=="AI HARBOR"));
  let output=std::path::PathBuf::from(std::env::var("STUDIO_FERRY_PORT_OUTPUT").unwrap());
  let canvas=||FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39));
  let mut fb=canvas();g.draw(&mut fb);fb.save_png(&output.join("menu.png")).unwrap();
  for _ in 0..3{tick(&mut g,Some(GbButton::Down));tick(&mut g,None);}tick(&mut g,Some(GbButton::A));let mut crossing=false;
  for _ in 0..700{
   if g.map.name()=="Studio_AI_FerryHarbor"{break}
   if matches!(g.script_overlay,Some(ScriptOverlay::Ferry{frame:40})){crossing=true;assert_eq!(g.fade_level,0.0);let mut fb=canvas();g.draw(&mut fb);fb.save_png(&output.join("crossing.png")).unwrap();}
   let button=g.dialogue.is_some().then_some(GbButton::A);tick(&mut g,button);
  }
  assert!(crossing);assert_eq!(g.vars.get("VAR_0x8006"),3);assert_eq!(g.map.name(),"Studio_AI_FerryHarbor");assert_eq!(g.actor.tile(),(4,6));
  for _ in 0..90{tick(&mut g,None);}
  assert!(g.script_overlay.is_none());assert!(g.script_run.is_none());assert!(!g.script_lock);assert_eq!(g.fade_level,0.0);assert!(g.field_fade_in.is_none());
  let mut fb=canvas();g.draw(&mut fb);assert!(fb.data.chunks_exact(4).filter(|c|c[..3]!=[0,0,0]).count()>10000);fb.save_png(&output.join("arrived.png")).unwrap();
 }
}
'''
