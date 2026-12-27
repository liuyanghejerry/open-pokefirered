"""Real new-game handoff, storage rendering and continue metadata acceptance."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
GAME=r'''
#[cfg(test)]mod studio_storage_defaults_runtime{
 use super::*;
 #[test]fn configured_boxes_apply_at_handoff_render_and_preserve_player_save(){
  let out=std::path::PathBuf::from(std::env::var("STUDIO_DEFAULT_BOX_OUT").unwrap());let expected:serde_json::Value=serde_json::from_slice(&std::fs::read(out.join("expected.json")).unwrap()).unwrap();let rows=expected["storage_boxes"].as_array().unwrap();
  let mut g=FireRedGame::new("PalletTown").unwrap();assert_eq!(g.pc_boxes[0].name,"BOX1");assert_eq!(g.pc_boxes[1].wallpaper,1,"map preview must ignore authored defaults");
  g.start_intro();assert!(g.new_game.is_none());assert_eq!(g.pc_boxes.len(),14);
  for (i,row) in rows.iter().enumerate(){assert_eq!(g.pc_boxes[i].name,row["name"].as_str().unwrap());assert_eq!(g.pc_boxes[i].wallpaper,row["wallpaper"].as_u64().unwrap()as u8);assert!(g.pc_boxes[i].mons.is_empty());}
  g.party.clear();g.pc_menu=Some(PcMenu::new(PcKind::Bedroom));g.pc_menu.as_mut().unwrap().page=1;
  for index in [0usize,1,13]{g.pc_box_cursor=index;let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut fb);let name=firered_data::wallpapers::NAMES[g.pc_boxes[index].wallpaper as usize];let pixels=std::fs::read(out.join(format!("storage_wallpaper_{name}-0.rgba"))).unwrap();let mut checked=0;
   for y in 0..160{for x in 80..240{if (16..40).contains(&y)||x<116&&(40..60).contains(&y){continue}let i=(y*240+x)*4;assert_eq!(&fb.data[i..i+4],&pixels[i..i+4],"box {index} ({x},{y})");checked+=1;}}assert!(checked>20000);fb.save_png(&out.join(format!("configured-box-{index}.png"))).unwrap();
  }
  g.pc_boxes[1].name="PLAYER".into();g.pc_boxes[1].wallpaper=4;g.pc_boxes[1].mons.push(Mon::new(&g.pokedex,"RATTATA",7,&["TACKLE"]));let path=out.join("owned-player-save.json");g.save_to_file(&path).unwrap();let loaded=FireRedGame::load_from_file(&path).unwrap();assert_eq!(loaded.pc_boxes[1].name,"PLAYER");assert_eq!(loaded.pc_boxes[1].wallpaper,4);assert_eq!(loaded.pc_boxes[1].mons[0].species,"RATTATA");
 }
}
'''
TITLE=r'''
#[cfg(test)]mod studio_storage_defaults_runtime{
 use super::*;
 fn ready(status:crate::main_menu::SaveFileStatus)->TitleScreen{let mut t=TitleScreen::new(FireRedGame::new("PalletTown").unwrap());t.startup.run=true;t.startup.init=3;t.menu=Some(crate::main_menu::MainMenu::new(status));for _ in 0..200{t.update(&InputState::new());}t}
 fn choose(t:&mut TitleScreen){let mut input=InputState::new();input.begin_frame();input.press(GbButton::A);t.update(&input);for _ in 0..200{if t.started{return}t.update(&InputState::new());}panic!("menu did not start");}
 #[test]fn actual_new_game_menu_uses_configured_boxes(){let mut t=ready(crate::main_menu::SaveFileStatus::Empty);choose(&mut t);let cfg=firered_data::new_game::settings();for(i,r)in cfg.storage_boxes.iter().enumerate(){assert_eq!(t.game.pc_boxes[i].name,r.name);assert_eq!(t.game.pc_boxes[i].wallpaper,r.wallpaper);}}
 #[test]fn actual_continue_menu_does_not_reapply_new_game_boxes(){let mut old=FireRedGame::new("Route1").unwrap();old.pc_boxes[1].name="LEGACY".into();old.pc_boxes[1].wallpaper=10;old.pc_boxes[1].mons.push(firered_data::Mon::new(firered_data::Pokedex::shared(),"MAGIKARP",12,&["SPLASH"]));let mut t=ready(crate::main_menu::SaveFileStatus::Ok(Box::new(old.to_save())));choose(&mut t);assert_eq!(t.game.pc_boxes[1].name,"LEGACY");assert_eq!(t.game.pc_boxes[1].wallpaper,10);assert_eq!(t.game.pc_boxes[1].mons[0].species,"MAGIKARP");}
}
'''
