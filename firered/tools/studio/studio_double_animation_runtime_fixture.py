"""Actual saved AI backgrounds exercised by the doubles animation connection."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from studio_move_backgrounds_runtime_fixture import expected

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_double_animation {
 use super::*;
 use animation::{AnimationCue,ActiveAnimation};
 use crate::move_anim::MoveAnim;
 fn output()->std::path::PathBuf{std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap())}
 fn raw(id:u8)->Vec<u8>{std::fs::read(output().join(format!("move_bg_{id}.rgba"))).unwrap()}
 fn canvas()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK)}
 fn session()->DoubleBattle{
  let d=Pokedex::load();let c=TypeChart::load();let p=vec![Mon::new(&d,"CHARMANDER",30,&["PSYCHIC"]),Mon::new(&d,"SQUIRTLE",30,&["SPLASH"])];
  let mut b=DoubleBattle::new_trainer(&d,&p,"YOUNG_COUPLE_GIA_JES","GIA & JES",20,vec![Mon::new(&d,"MEOWTH",30,&["SPLASH"]),Mon::new(&d,"RATTATA",30,&["SPLASH"])],17);settle_intro(&mut b,&d,&c);for _ in 0..160{b.update_ui(&d,&c,&InputState::new());}
  for side in [&mut b.player,&mut b.enemy]{for actor in side{actor.mon.hp=1000;actor.mon.max_hp=1000;}}
  b.player[0].mon.speed=999;b.party_tray=None;b
 }
 fn cue(b:&DoubleBattle,attacker:usize,target:usize)->AnimationCue{
  AnimationCue{page:0,move_name:"TEST".into(),attacker,target,mons:[b.player[0].mon.clone(),b.enemy[0].mon.clone(),b.player[1].mon.clone(),b.enemy[1].mon.clone()],turn:0,target_resolved:true,hit_result:None}
 }
 fn controlled(cue:AnimationCue,id:u8,fade:bool)->ActiveAnimation{
  let commands=serde_json::json!([[if fade{"fadetobg"}else{"changebg"},id],["waitbgfadeout"],["waitbgfadein"],["delay",8],["restorebg"],["waitbgfadeout"],["waitbgfadein"],["end"]]);
  let db=serde_json::json!({"moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":commands}});
  let db=Box::leak(Box::new(serde_json::from_value::<firered_data::move_anims::MoveAnimsDb>(db).unwrap()));let mut player=MoveAnim::new(db,"TEST",cue.attacker%2==0,cue.target%2==0,0).unwrap();player.set_doubles(cue.attacker,cue.target,std::array::from_fn(|i|cue.mons[i].species.clone()));ActiveAnimation{cue,player}
 }
 fn field_pixels(b:&DoubleBattle,fb:&FrameBuffer,id:u8,fade:u32)->usize{
  let data=raw(id);let mut blocked=Vec::new();
  for slot in 0..4 {
   let mon=if slot%2==0{&b.player[slot/2].mon}else{&b.enemy[slot/2].mon};
   let (x,y)=if slot%2==0{firered_data::battle_bg::player_pic_origin_doubles(&mon.species,slot>=2)}else{firered_data::battle_bg::enemy_pic_origin_doubles(&mon.species,slot>=2)};
   blocked.push((x,y-2,64,66));
   let (x,y)=firered_data::battle_bg::healthbox_origin(firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES[slot]);blocked.push((x,y,128,32));
  }
  let mut checked=0;for y in 0..112i32{for x in 0..240i32{
   if blocked.iter().any(|&(ox,oy,w,h)|(ox..ox+w).contains(&x)&&(oy..oy+h).contains(&y)){continue}
   let p=((y*240+x)*4) as usize;let source=if data[p+3]==0{[0x28,0x50,0x88]}else{[data[p],data[p+1],data[p+2]]};let color=[(source[0] as u32*(16-fade)/16) as u8,(source[1] as u32*(16-fade)/16) as u8,(source[2] as u32*(16-fade)/16) as u8,255];assert_eq!(&fb.data[p..p+4],&color,"background {id}/{fade} ({x},{y})");checked+=1;
  }}assert!(checked>0);checked
 }
 #[test] fn all_saved_effect_backgrounds_work_with_both_sides_and_right_slots(){
  for id in 1..27{for (attacker,target) in [(0,3),(2,1),(1,2),(3,0)]{
   let mut b=session();b.phase=DPhase::Resolve;b.messages=vec!["Proof".into()];b.bounce_t=None;let mut baseline=canvas();b.draw(&mut baseline);let mut active=controlled(cue(&b,attacker,target),id,false);active.player.tick();b.active_animation=Some(active);b.animation_started=true;
   let mut fb=canvas();b.draw(&mut fb);let checked=field_pixels(&b,&fb,id,0);
   if attacker==0{fb.save_png(&output().join(format!("double-bg-{id}.png"))).unwrap();if id==3{std::fs::write(output().join("field-pixels.txt"),checked.to_string()).unwrap();}}
   for _ in 0..200{if !b.tick_move_animation(){break}}
   assert!(b.active_animation.is_none());let mut restored=canvas();b.draw(&mut restored);assert_eq!(restored.data,baseline.data,"{id}/{attacker}/{target} exact field restoration");
  }}
 }
 #[test] fn double_background_fade_preserves_hud_and_all_four_actors(){
  let mut b=session();b.phase=DPhase::Resolve;b.messages=vec!["Proof".into()];b.bounce_t=None;b.active_animation=Some(controlled(cue(&b,2,3),3,true));b.animation_started=true;let mut levels=std::collections::BTreeSet::new();
  let mut baseline=canvas();let active=b.active_animation.take();b.draw(&mut baseline);b.active_animation=active;
  for _ in 0..140{if !b.tick_move_animation(){break}let (id,level)=b.active_animation.as_ref().unwrap().player.bg_state();if id==Some(3){let mut fb=canvas();b.draw(&mut fb);field_pixels(&b,&fb,3,level);levels.insert(level);
    for y in 116..160{for x in 0..240{let p=(y*240+x)*4;assert_eq!(&fb.data[p..p+4],&baseline.data[p..p+4],"HUD remains outside background fade");}}
  }}assert!(levels.contains(&0)&&levels.len()>8,"{levels:?}");
 }
 #[test] fn real_player_enemy_and_partner_target_psychic_turns_use_saved_background(){
  let d=Pokedex::load();let c=TypeChart::load();
  for (actor,side,target) in [(0,Side::Enemy,1),(1,Side::Player,0),(1,Side::Enemy,0)]{
   let mut b=session();b.player[actor].mon.moves=vec![("PSYCHIC".into(),10)];b.player[actor].mon.speed=999;let other=1-actor;b.player[other].mon.moves=vec![("SPLASH".into(),10)];
   if actor==0{b.choose_action_at(&d,&c,0,"PSYCHIC",side,target);b.choose_action(&d,&c,1,"SPLASH",0);}else{b.choose_action(&d,&c,0,"SPLASH",0);b.choose_action_at(&d,&c,1,"PSYCHIC",side,target);}
   while !b.animation_cues.iter().any(|v|v.page==0&&v.move_name=="PSYCHIC"){assert!(b.page());}
   eprintln!("actor={actor} side={side:?} target={target}, cues={:?}, messages={:?}",b.animation_cues.iter().map(|c|(c.page,c.move_name.clone(),c.attacker,c.target,c.hit_result)).collect::<Vec<_>>(),b.messages);
   let mut shown=false;let mut sounds=0;for _ in 0..500{b.update_ui(&d,&c,&InputState::new());sounds+=b.take_sfx_requests().iter().filter(|v|v.source==crate::sfx::SfxSource::MoveAnim).count();if let Some(a)=&b.active_animation{if !shown && a.player.bg_state()==(Some(3),0){assert_eq!((a.cue.attacker,a.cue.target),(actor*2,target*2+usize::from(side==Side::Enemy)));let mut fb=canvas();b.draw(&mut fb);let data=raw(3);for y in 0..3{for x in 0..100{let p=(y*240+x)*4;if data[p+3]!=0{assert_eq!(&fb.data[p..p+4],&data[p..p+4]);}}}fb.save_png(&output().join(format!("real-player-{actor}-target-{:?}-{target}.png",side))).unwrap();shown=true;}}if shown&&sounds>0{break}}
   assert!(shown&&sounds>0,"actor={actor},side={side:?},target={target},shown={shown},sounds={sounds}");
  }
  // Native enemy action selection also queues its own animation and physical target.
  let mut b=session();b.enemy[1].mon.moves=vec![("PSYCHIC".into(),10)];b.enemy[1].mon.speed=2000;b.player[0].mon.speed=10;b.player[0].mon.moves=vec![("SPLASH".into(),10)];b.choose_action(&d,&c,0,"SPLASH",0);b.choose_action(&d,&c,1,"SPLASH",0);
  let first=b.animation_cues.iter().find(|v|v.move_name=="PSYCHIC").unwrap();assert_eq!(first.attacker,3);while !b.animation_cues.iter().any(|v|v.page==0&&v.attacker==3&&v.move_name=="PSYCHIC"){assert!(b.page());}
  let mut shown=false;for _ in 0..500{b.update_ui(&d,&c,&InputState::new());if b.active_animation.as_ref().is_some_and(|a|a.player.bg_state()==(Some(3),0)){let mut fb=canvas();b.draw(&mut fb);fb.save_png(&output().join("real-enemy.png")).unwrap();shown=true;break}}assert!(shown);
 }
}
'''

GAME=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_double_animation_setting {
 use super::*;
 #[test] fn game_double_entry_propagates_both_animation_settings(){
  for enabled in [false,true]{
   let mut g=FireRedGame::new("PalletTown").unwrap();g.battle_anim=enabled;
   g.party=vec![firered_data::Mon::new(&g.pokedex,"CHARMANDER",30,&["SCRATCH"]),firered_data::Mon::new(&g.pokedex,"SQUIRTLE",30,&["TACKLE"])];
   g.start_trainer_battle("YOUNG_COUPLE_GIA_JES");assert_eq!(g.double_battle.as_ref().expect("native double trainer").anim_on,enabled);
  }
 }
}
'''
