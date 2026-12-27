"""Compiled NEW GAME menu and save/preview isolation; no global save writes."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
GAME=r'''
#[cfg(test)]mod studio_new_game_runtime {
 use super::*;
 fn out()->std::path::PathBuf{std::env::var("STUDIO_RUNTIME_OUT").unwrap().into()}
 #[test]fn explicit_map_preview_keeps_native_initial_state(){let g=FireRedGame::new("ViridianCity").unwrap();assert_eq!(g.map.name(),"ViridianCity");assert_eq!(g.money,3000);assert!(g.party.is_empty());assert_eq!(g.bag.count("AI_START_SUPPLY"),0);}
 #[test]fn file_load_preserves_saved_state_instead_of_reapplying_new_game(){let mut g=FireRedGame::new("Route1").unwrap();g.teleport(8,8);g.money=777;g.coins=9;g.player_name="SAVED".into();g.party=vec![Mon::new(&g.pokedex,"MAGIKARP",12,&["SPLASH"])];g.bag.slots.clear();assert!(g.bag.add("POTION",9));let path=out().join("isolated-existing-save.json");g.save_to_file(&path).unwrap();let restored=FireRedGame::load_from_file(&path).unwrap();assert_eq!(restored.map.name(),"Route1");assert_eq!(restored.actor.tile(),(8,8));assert_eq!(restored.player_name,"SAVED");assert_eq!(restored.money,777);assert_eq!(restored.coins,9);assert_eq!(restored.party[0].species,"MAGIKARP");assert_eq!(restored.bag.count("POTION"),9);assert_eq!(restored.bag.count("AI_START_SUPPLY"),0);}
}
'''

FEMALE=r'''
#[cfg(test)]mod studio_new_game_runtime_female {
 use super::*;
 #[test]fn female_walking_surf_and_field_poses_match_native_green_pixels(){
  const WALK:&[u8]=include_bytes!("../../../assets/sprites/player_female.bin");const SURF:&[u8]=include_bytes!("../../../assets/sprites/player_female_surf.bin");const FIELD:&[u8]=include_bytes!("../../../assets/sprites/player_female_field_move.bin");
  let walk=SpriteSheet::from_rgba(WALK,144,32,16,32);let surf=SpriteSheet::from_rgba(SURF,48,32,16,32);let field=SpriteSheet::from_rgba(FIELD,80,32,16,32);
  let mut g=FireRedGame::new("Custom_AI_Start").unwrap();g.player_female=true;g.teleport(5,5);let config=dotzuki_engine::render_config::RenderConfig::new(240,160);
  let check=|f:&FrameBuffer,s:&SpriteSheet,frame:usize,flip:bool|{let mut n=0;for y in 0..32{for x in 0..16{let p=s.pixel(frame,if flip{15-x}else{x},y);if p.a>0{let i=((64+y)*240+100+x)*4;assert_eq!(&f.data[i..i+4],&[p.r,p.g,p.b,p.a]);n+=1;}}}assert!(n>80);};
  for direction in[Direction::Down,Direction::Up,Direction::Left,Direction::Right]{g.actor.place(5,5,direction);let mut f=FrameBuffer::new(config.clone(),Rgba::TRANSPARENT);g.draw_player(&mut f, g.actor.px().round() as i32-100,g.actor.py().round() as i32-80);let(frame,flip)=g.player_frame();check(&f,&walk,frame,flip);}
  g.player_riding=true;let mut f=FrameBuffer::new(config.clone(),Rgba::TRANSPARENT);g.draw_player(&mut f,g.actor.px().round() as i32-100,g.actor.py().round() as i32-80);let(frame,flip)=g.ride_frames();check(&f,&surf,frame,flip);g.player_riding=false;
  for toss in[24,20,16,12,8]{let mut f=FrameBuffer::new(config.clone(),Rgba::TRANSPARENT);g.draw_field_move_toss(&mut f,g.actor.px().round() as i32-100,g.actor.py().round() as i32-80,toss);check(&f,&field,((24-toss)/4) as usize,false);}
 }
}
'''

SKIP=r'''
#[cfg(test)]mod studio_new_game_runtime_skip {
 use super::*;
 #[test]fn skip_intro_mints_the_saved_party_stock_and_identity(){let mut g=FireRedGame::new("PalletTown").unwrap();g.start_intro();assert!(g.intro.is_none()&&g.new_game.is_none());assert_eq!(g.map.name(),"Custom_AI_Start");assert_eq!(g.actor.tile(),(3,3));assert_eq!(g.actor.facing(),Direction::Left);assert_eq!(g.player_name,"LEAF");assert_eq!(g.rival_name,"GARY");assert!(g.player_female);assert_eq!(g.money,4321);assert_eq!(g.coins,17);assert_eq!(g.party.len(),1);let m=&g.party[0];assert_eq!(m.species,"AI_START_MON");assert_eq!(m.level,8);assert_eq!(m.moves[0].0,"AI_START_MOVE");assert_eq!(m.held_item.as_deref(),Some("POTION"));assert_eq!(m.ot_name,"LEAF");assert_eq!(m.ot_id,g.trainer_id);assert_eq!(m.ot_female,Some(true));assert_eq!(g.bag.count("AI_START_SUPPLY"),3);assert_eq!(g.bag.count("TM27"),2);assert_eq!(g.bag.count("TM_CASE"),7);assert_eq!(g.pc_items.count("POTION"),5);assert_eq!(g.pc_items.kind,firered_data::items::BagKind::Pc);assert_eq!(g.last_heal,Some(("Custom_AI_Start".into(),3,3)));let mut f=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::TRANSPARENT);g.draw(&mut f);f.save_png(&std::path::PathBuf::from(std::env::var("STUDIO_RUNTIME_OUT").unwrap()).join("new-game-start.png")).unwrap();}
}
'''
TITLE=r'''
#[cfg(test)]mod studio_new_game_runtime {
 use super::*;
 fn input(key:GbButton)->InputState{let mut i=InputState::new();i.begin_frame();i.press(key);i}
 fn settled(status:crate::main_menu::SaveFileStatus)->TitleScreen{let mut g=FireRedGame::new("PalletTown").unwrap();g.money=99;g.story_flags.push("old_game_marker".into());if firered_data::new_game::settings().intro=="native"{assert_eq!(g.vars.get("VAR_0x8005"),99);}let mut t=TitleScreen::new(g);t.startup.run=true;t.startup.init=3;t.menu=Some(crate::main_menu::MainMenu::new(status));for _ in 0..200{t.update(&InputState::new());}t}
 #[test]fn actual_new_game_menu_uses_fresh_state_and_only_then_starts_authored_flow(){let mut t=settled(crate::main_menu::SaveFileStatus::Empty);t.update(&input(GbButton::A));for _ in 0..200{if t.started{break;}t.update(&InputState::new());}assert!(t.started);assert!(!t.game.story_flags.iter().any(|s|s=="old_game_marker"));assert_eq!(t.game.vars.get("VAR_0x8005"),0);if firered_data::new_game::settings().intro=="skip"{assert_eq!(t.game.to_save().map,"Custom_AI_Start");assert_eq!(t.game.money,4321);assert_eq!(t.game.player_name,"LEAF");}else{assert!(t.game.new_game.is_some()||t.game.intro.is_some());assert_eq!(t.game.money,3000);assert!(t.game.party.is_empty());}}
 #[test]fn actual_continue_menu_preserves_saved_content_despite_enabled_startup(){let mut g=FireRedGame::new("Route1").unwrap();g.teleport(8,8);g.money=777;g.coins=9;g.player_name="SAVED".into();g.party=vec![firered_data::Mon::new(firered_data::Pokedex::shared(),"MAGIKARP",12,&["SPLASH"])];let saved=g.to_save();let mut t=settled(crate::main_menu::SaveFileStatus::Ok(Box::new(saved)));t.update(&input(GbButton::A));for _ in 0..200{if t.started{break;}t.update(&InputState::new());}assert!(t.started);assert_eq!(t.game.to_save().map,"Route1");assert_eq!((t.game.to_save().x,t.game.to_save().y),(8,8));assert_eq!(t.game.money,777);assert_eq!(t.game.coins,9);assert_eq!(t.game.player_name,"SAVED");assert_eq!(t.game.party[0].species,"MAGIKARP");}
}
'''

def native_intro_fixture(source):
    start=source.index('    fn new_game_intro_scene_flow()');end=source.index('\n    /// M550:',start);body=source[start:end]
    body=body.replace('fn new_game_intro_scene_flow()','fn studio_new_game_runtime_native_naming_keeps_player_choices_and_derives_moves()').replace('"PalletTown_PlayersHouse_2F", "spawns in the bedroom"','"Custom_AI_Start", "authored destination after native naming"').replace('(6, 6), "CB2_NewGame warp dest"','(3, 3), "authored new-game warp dest"')
    at=body.rfind('\n    }');body=body[:at]+'''
        assert_eq!(g.money,4321);assert_eq!(g.coins,17);assert_eq!(g.party[0].ot_name,"RED");assert_eq!(g.actor.facing(),Direction::Right);assert_eq!(g.vars.get("VAR_0x8004"),23);
        assert_eq!(g.party[0].moves.iter().map(|(n,_)|n.as_str()).collect::<Vec<_>>(),vec!["TACKLE","TAIL_WHIP","QUICK_ATTACK"]);
        assert_eq!(g.bag.count("TM_CASE"),7);assert_eq!(g.pc_items.count("POTION"),5);
        let mut f=fb240();g.draw(&mut f);f.save_png(&std::path::PathBuf::from(std::env::var("STUDIO_RUNTIME_OUT").unwrap()).join("native-intro-start.png")).unwrap();
'''+body[at:]
    return source[:start]+body+source[end:]
