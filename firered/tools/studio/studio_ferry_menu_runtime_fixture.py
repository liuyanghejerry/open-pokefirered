"""Saved retirement/migration plus actual replacement roundtrip and stale operands."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
GAME=r'''
#[cfg(test)] mod studio_ferry_menu_runtime {
 use super::*;
 fn tick(g:&mut FireRedGame,b:Option<GbButton>){let mut i=InputState::new();i.begin_frame();if let Some(b)=b{i.press(b)}g.update(&i);}
 fn picture(g:&mut FireRedGame,name:&str){let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39));g.draw(&mut fb);fb.save_png(&std::path::PathBuf::from(std::env::var("STUDIO_FERRY_PORT_OUTPUT").unwrap()).join(format!("{name}.png"))).unwrap();}
 fn talk(g:&mut FireRedGame){g.actor.set_facing(Direction::Up);tick(g,None);tick(g,Some(GbButton::A));for _ in 0..300{if g.script_overlay_kind()==Some("studio_ferry"){let owner=g.script_run.as_ref().and_then(|r|r.owner).unwrap();assert_eq!(g.npcs[owner].local_id.as_deref(),Some("LOCALID_STUDIO_CAPTAIN"));return}let b=g.dialogue.is_some().then_some(GbButton::A);tick(g,b);}panic!("captain menu did not open");}
 fn finish(g:&mut FireRedGame,map:&str,tile:(i32,i32)){let mut sailed=false;for _ in 0..500{if g.script_overlay_kind()==Some("ferry"){sailed=true;}if g.map.name()==map&&g.script_run.is_none()&&g.script_overlay.is_none(){break}let b=g.dialogue.is_some().then_some(GbButton::A);tick(g,b);}assert!(sailed);assert_eq!(g.map.name(),map);assert_eq!(g.actor.tile(),tile);assert!(!g.script_lock);for _ in 0..30{tick(g,None);}assert_eq!(g.fade_level,0.0);}
 fn native_menu()->FireRedGame{
  let mut g=FireRedGame::new("FiveIsland_Harbor").unwrap();g.teleport(8,6);g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F",5);
  g.script_run=Some(ScriptRun{label:"FiveIsland_Harbor_EventScript_Sailor".into(),owner:None,frames:vec![("FiveIsland_Harbor_EventScript_Sailor".into(),0)],last_trainer:None,wait:ScriptWait::None,delay:0});wait_page(&mut g,0);g
 }
 fn wait_page(g:&mut FireRedGame,page:u8){for _ in 0..300{if matches!(g.script_overlay,Some(ScriptOverlay::Seagallop{page:p,..})if p==page){return}let b=g.dialogue.is_some().then_some(GbButton::A);tick(g,b);}panic!("native ferry page {page} absent");}
 fn choose(g:&mut FireRedGame,row:usize){for _ in 0..row{tick(g,Some(GbButton::Down));tick(g,None);}tick(g,Some(GbButton::A));}
 fn cancelled(g:&mut FireRedGame,map:&str,tile:(i32,i32),result:&str){for _ in 0..300{let b=g.dialogue.is_some().then_some(GbButton::A);tick(g,b);if g.script_run.is_none()&&g.dialogue.is_none(){break}}assert_eq!(g.vars.get(result),127);assert!(g.script_run.is_none());assert!(g.script_overlay.is_none());assert!(!g.script_lock);assert_eq!(g.map.name(),map);assert_eq!(g.actor.tile(),tile);}
 #[test]fn saved_labels_preserve_native_page_navigation_exit_and_b_cancel(){
  assert_eq!(firered_data::seagallop::other_label(),"MORE PORTS");assert_eq!(firered_data::seagallop::exit_label(),"STAY HERE");
  assert_eq!(firered_data::seagallop::selected_destination(0,5,4),254);assert_eq!(firered_data::seagallop::selected_destination(1,5,4),127);
  let mut g=native_menu();assert_eq!(&g.seagallop_rows(0)[4..],&["MORE PORTS".to_owned(),"STAY HERE".to_owned()]);picture(&mut g,"native-page-one");choose(&mut g,4);wait_page(&mut g,1);assert_eq!(&g.seagallop_rows(1)[3..],&["MORE PORTS".to_owned(),"STAY HERE".to_owned()]);picture(&mut g,"native-page-two");choose(&mut g,3);wait_page(&mut g,0);choose(&mut g,5);cancelled(&mut g,"FiveIsland_Harbor",(8,6),"VAR_0x8006");
  let mut g=native_menu();choose(&mut g,4);wait_page(&mut g,1);tick(&mut g,Some(GbButton::B));cancelled(&mut g,"FiveIsland_Harbor",(8,6),"VAR_0x8006");
 }
 #[test]fn native_second_page_destination_still_sails_to_the_same_port(){
  let mut g=native_menu();choose(&mut g,4);wait_page(&mut g,1);assert_eq!(g.seagallop_rows(1)[0],"FOUR ISLAND");choose(&mut g,0);finish(&mut g,"FourIsland_Harbor",(8,5));assert_eq!(g.vars.get("VAR_0x8006"),4);picture(&mut g,"native-arrival");
 }
 #[test]fn custom_menu_uses_shared_exit_without_changing_destination_ids_or_captain_control(){
  let mut g=FireRedGame::new("Studio_AI_FerryNorth").unwrap();g.teleport(4,6);for _ in 0..40{tick(&mut g,None);}talk(&mut g);assert_eq!(g.studio_ferry_destinations(),vec![(12,"SOUTH DOCK")]);picture(&mut g,"custom-menu");choose(&mut g,1);cancelled(&mut g,"Studio_AI_FerryNorth",(4,6),"VAR_RESULT");talk(&mut g);choose(&mut g,0);finish(&mut g,"Studio_AI_FerrySouth",(7,6));assert_eq!(g.vars.get("VAR_0x8006"),12);picture(&mut g,"custom-arrival");
 }
}
'''
