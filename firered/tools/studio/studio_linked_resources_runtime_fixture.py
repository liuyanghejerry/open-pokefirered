"""Runtime proof for the exact linked-art workspace submitted by the browser."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def test():
 import studio_ow
 from studio_linked_resource_fixture import BUNDLE
 return TEST.replace('@PORTRAIT@',studio_ow.name(BUNDLE,'portrait')).replace('@OW@',studio_ow.name(BUNDLE,'ow'))
TEST=r'''
#[cfg(test)] mod studio_linked_resources_runtime {
 use super::*;
 #[test] fn authored_pixels_and_linked_trainer_execute(){
  let mut g=FireRedGame::new("Custom_Linked_Art").unwrap();
  let portrait=firered_data::battle_bg::trainer_pic("@PORTRAIT@").expect("authored portrait");
  assert!(portrait.pixels.chunks_exact(4).all(|p|p==[255,0,255,255]));
  let icons=firered_data::IconDb::load(&g.pokedex);
  assert!(icons.front("STUDIO_PREVIEW_MON").unwrap().chunks_exact(4).all(|p|p==[0,255,0,255]));
  let items=firered_data::ItemDb::load();let item=items.icon("STUDIO_PREVIEW_ITEM").unwrap();
  for y in 0..24 {for x in 0..24 {assert_eq!(item.pixel(x,y),Some([0,0,255,255]));}}
  let ow=firered_data::maps::SpriteSheet::npc("@OW@").unwrap();
  assert_eq!(ow.frame_size(),(16,32));
  for y in 0..32 {for x in 0..16 {assert_eq!(ow.pixel(0,x,y),dotzuki_engine::render::Rgba::new(255,255,0,255));}}
  g.party=vec![firered_data::Mon::new(&g.pokedex,"PIKACHU",30,&["THUNDER_SHOCK"])];
  crate::debug_proto::run_script(&mut g,"teleport 5,5\ntap UP\ntap A\nstep 160\n").unwrap();
  assert!(g.dialogue.as_ref().unwrap().text().contains("Preview battle"));
  for _ in 0..1500 {if g.battle.as_ref().is_some_and(|b|b.debug_phase_is_menu()){break;}crate::debug_proto::run_script(&mut g,"tap A\nstep 2\n").unwrap();}
  let b=g.battle.as_ref().expect("linked NPC starts battle");assert!(b.debug_phase_is_menu());
  assert_eq!(b.enemy.species,"STUDIO_PREVIEW_MON");assert_eq!(b.enemy.level,6);assert_eq!(b.enemy.held_item.as_deref(),Some("STUDIO_PREVIEW_ITEM"));
  let out=std::path::PathBuf::from(std::env::var("STUDIO_RUNTIME_OUT").unwrap());
  crate::debug_proto::run_script(&mut g,&format!("shot {}\n",out.join("battle.png").display())).unwrap();
 }
}
'''
