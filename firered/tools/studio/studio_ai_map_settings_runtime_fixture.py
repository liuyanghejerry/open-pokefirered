"""Execute the unmodified real-Codex map settings/tileset acceptance proposal."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST=r'''
#[cfg(test)]
mod studio_authored_dialogue_runtime {
 use super::*;
 #[test]
 fn real_ai_materials_headers_movement_music_and_dialogue_work_together() {
  use firered_data::maps::GameMap;
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut room=FireRedGame::new("Custom_AI_SettingsRoom").unwrap();
  room.enter_map("Custom_AI_SettingsRoom",2,4);
  let target=GameMap::load("ViridianCity").unwrap();
  assert_eq!(room.map.tileset_keys(),target.tileset_keys());
  assert_eq!(room.map.tile_count(),target.tile_count());
  for i in 0..target.tile_count(){assert_eq!(room.map.tile(i as u16),target.tile(i as u16));}
  for bank in 0..13 {assert_eq!(room.map.palette(bank),target.palette(bank));}
  assert_eq!((room.map.map_width(),room.map.map_height()),(8,8));
  for y in 0..8 {for x in 0..8 {assert_eq!(room.map.block_at(x,y),12289);}}
  assert_eq!(GameMap::map_type(room.map.name()),"MAP_TYPE_INDOOR");
  assert_eq!(GameMap::battle_scene(room.map.name()),"MAP_BATTLE_SCENE_GYM");
  room.play_map_music();
  assert_eq!(room.sfx.current_bgm(),firered_data::sfx::id_of("MUS_ROUTE1"));
  room.set_flag("FLAG_SYS_B_DASH");
  let mut input=InputState::new();
  for _ in 0..4 {input.begin_frame();input.press(GbButton::B);input.press(GbButton::Down);room.update(&input);}
  assert!(!room.actor.is_running(),"new room forbids running despite shoes");
  crate::debug_proto::run_script(&mut room,"step 40\n").unwrap();
  room.party.push(firered_data::Mon::new(&room.pokedex,"CHARMANDER",5,&["SCRATCH","GROWL"]));
  room.got_bike=true;room.bag.add("BICYCLE",1);
  let idx=room.bag.slots.iter().position(|(name,_)|name=="BICYCLE").unwrap();
  assert_eq!(room.use_bag_item_on(idx,0),crate::bag_use::NOT_THE_TIME_MESSAGE);assert!(!room.bike_riding);
  crate::debug_proto::run_script(&mut room,"teleport 3,4\ntap UP\ntap A\nstep 160\n").unwrap();
  assert_eq!(room.dialogue.as_ref().expect("AI-authored NPC dialogue").pages.iter().flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" "),"The map settings work.");
  crate::debug_proto::run_script(&mut room,&format!("shot {}\n",output.join("dialogue.png").display())).unwrap();
  crate::debug_proto::run_script(&mut room,"tap A\nstep 40\n").unwrap();assert!(!room.script_lock);assert!(room.dialogue.is_none());
  let path=output.join("room-save.json");room.save_to_file(&path).unwrap();let restored=FireRedGame::load_from_file(&path).unwrap();
  assert_eq!(restored.map.name(),"Custom_AI_SettingsRoom");assert_eq!(restored.map.tileset_keys(),target.tileset_keys());assert!(!restored.biking_allowed_here());
  let mut field=FireRedGame::new("Custom_AI_SettingsField").unwrap();field.enter_map("Custom_AI_SettingsField",2,4);
  assert_eq!(GameMap::map_type(field.map.name()),"MAP_TYPE_ROUTE");assert_eq!(GameMap::battle_scene(field.map.name()),"MAP_BATTLE_SCENE_NORMAL");
  field.play_map_music();assert_eq!(field.sfx.current_bgm(),firered_data::sfx::id_of("MUS_PALLET"));field.set_flag("FLAG_SYS_B_DASH");
  let mut input=InputState::new();for _ in 0..4 {input.begin_frame();input.press(GbButton::B);input.press(GbButton::Down);field.update(&input);}
  assert!(field.actor.is_running(),"new field permits running");
  crate::debug_proto::run_script(&mut field,"step 40\n").unwrap();field.party.push(firered_data::Mon::new(&field.pokedex,"CHARMANDER",5,&["SCRATCH","GROWL"]));field.got_bike=true;field.bag.add("BICYCLE",1);
  let idx=field.bag.slots.iter().position(|(name,_)|name=="BICYCLE").unwrap();assert!(field.use_bag_item_on(idx,0).is_empty());assert!(field.bike_riding);
  crate::debug_proto::run_script(&mut field,&format!("shot {}\n",output.join("cycling.png").display())).unwrap();
  std::fs::write(output.join("field.json"),serde_json::to_string_pretty(&field.debug_state()).unwrap()).unwrap();
 }
}
'''
