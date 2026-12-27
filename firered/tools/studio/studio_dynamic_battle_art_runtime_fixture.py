"""Saved dynamic battle art: independent RGBA/palette expectations and consumers."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from PIL import Image
import studio_assets,studio_ui_art
ELEMENTS=tuple(studio_ui_art.ELEMENTS)
ICONS={slot:studio_ui_art.SLOTS[slot][1:] for slot in [*ELEMENTS,'battle_back_red','battle_back_leaf']}
COLORS={'battle_healthbox_colors':16,'battle_message_colors':32}
def expected(studio,output):
 seen=set();images={}
 for b in studio_assets.library(studio.ROOT)['tilesets']:
  for slot,key in b.get('ui_icons',{}).items():
   if slot not in ICONS:continue
   s=next(s for s in b['sprites'] if s['id']==key);pal=[bytes.fromhex(c[1:])+bytes([255 if i else 0]) for i,c in enumerate(b['palette'])];raw=b''.join(pal[i] for f in s['frames'] for i in f)
   (output/(slot+'.rgba')).write_bytes(raw);images[slot]=raw;seen.add(slot)
  for slot in b.get('ui_tile_banks',{}):
   if slot not in COLORS:continue
   raw=b''.join(bytes.fromhex(c[1:])+b'\xff' for pal in [b['palette'],*b.get('extra_palettes',[])] for c in pal);assert len(raw)==COLORS[slot]*4
   (output/(slot+'.rgba')).write_bytes(raw);seen.add(slot)
 assert seen==set(ICONS)|set(COLORS),seen
 for hp in (0,1,9,20,21,49,50,51,100):
  slot='hp_bar_green' if hp>50 else 'hp_bar_yellow' if hp>20 else 'hp_bar_red';filled=48*hp//100
  if hp and not filled:filled=1
  data=images[slot];img=Image.new('RGBA',(48,8))
  for t in range(6):
   fill=max(0,min(8,filled-t*8));img.paste(Image.frombytes('RGBA',(8,8),data[fill*256:(fill+1)*256]),(t*8,0))
  (output/f'hp-{hp}.rgba').write_bytes(img.tobytes())
 for fill in range(65):
  data=images['exp_bar'];img=Image.new('RGBA',(64,8))
  for t in range(8):
   part=max(0,min(8,fill-t*8));img.paste(Image.frombytes('RGBA',(8,8),data[part*256:(part+1)*256]),(t*8,0))
  (output/f'exp-{fill}.rgba').write_bytes(img.tobytes())
COMMON=r'''
 fn output()->std::path::PathBuf{std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap())}
 fn raw(name:&str)->Vec<u8>{std::fs::read(output().join(format!("{name}.rgba"))).unwrap()}
 fn canvas()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39))}
 fn opaque(fb:&FrameBuffer,art:&[u8],w:usize,h:usize,x0:i32,y0:i32)->usize{
  let mut n=0;for y in 0..h{for x in 0..w{let p=(y*w+x)*4;let (tx,ty)=(x0+x as i32,y0+y as i32);if art[p+3]==0||!(0..240).contains(&tx)||!(0..160).contains(&ty){continue}let o=(ty as usize*240+tx as usize)*4;assert_eq!(&fb.data[o..o+4],&art[p..p+4],"({tx},{ty})");n+=1;}}n
 }
 fn ink_count(fb:&FrameBuffer,rect:(usize,usize,usize,usize))->usize{
  let (x,y,w,h)=rect;(y..y+h).flat_map(|y|(x..x+w).map(move |x|(y*240+x)*4)).filter(|&o|fb.data[o..o+3]==[0x24,0x68,0xac]).count()
 }
'''
BATTLE=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_dynamic_battle {
 use super::*;
'''+COMMON+r'''
 fn settle(b:&mut Battle,d:&Pokedex,c:&TypeChart){
  let mut a=InputState::new();for _ in 0..(2*(SEND_OUT_LEN as usize+140)+40){if matches!(b.phase,BattlePhase::Menu){break}a.begin_frame();a.press(GbButton::A);b.update(d,c,&a);a.release(GbButton::A);}assert!(matches!(b.phase,BattlePhase::Menu));for _ in 0..32{a.begin_frame();b.update(d,c,&a);}
 }
 #[test] fn all_saved_elements_back_frames_and_palette_indices_reach_getters(){
  for name in ["hp_bar_hp_text","hp_bar_green","exp_bar","status_psn","status_par","status_slp","status_frz","status_brn","hp_bar_yellow","hp_bar_red","hp_bar_left_border","ball_party_summary","ball_caught"]{
   let e=firered_data::battle_bg::element(name).unwrap();assert_eq!(e.pixels,raw(name),"{name}");
   // The shared native element drawer assembles the sequential tiles horizontally.
   let mut fb=canvas();blit_element(&mut fb,name,20,20,None);let data=raw(name);
   for t in 0..e.tiles(){assert!(opaque(&fb,&data[t*256..(t+1)*256],8,8,20+t as i32*8,20)>0);}
  }
  for name in ["red","leaf"]{let data=raw(&format!("battle_back_{name}"));for f in 0..5{assert_eq!(firered_data::battle_bg::trainer_back_pic_frame(name,f).unwrap(),&data[f*16384..(f+1)*16384]);}}
  for (name,n,get) in [("battle_healthbox_colors",16,firered_data::battle_bg::healthbox_color as fn(usize)->[u8;3]),("battle_message_colors",32,firered_data::battle_bg::textbox_color)]{let data=raw(name);for i in 0..n{assert_eq!(get(i),data[i*4..i*4+3]);}}
 }
 #[test] fn hp_thresholds_and_every_exp_fill_use_saved_tiles(){
  for hp in [0,1,9,20,21,49,50,51,100]{let mut fb=canvas();draw_hp_bar(&mut fb,20,20,48,hp,100,None,|c|c);assert!(opaque(&fb,&raw(&format!("hp-{hp}")),48,8,20,20)>300);}
  for fill in 0..=64{let mut fb=canvas();draw_exp_bar(&mut fb,20,20,64,fill,None,|c|c);assert!(opaque(&fb,&raw(&format!("exp-{fill}")),64,8,20,20)>400);}
 }
 #[test] fn single_battle_uses_saved_status_bar_and_both_text_palettes(){
  let d=Pokedex::load();let c=TypeChart::load();let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",12,&["SCRATCH"])],"MAGIKARP",20,17);settle(&mut b,&d,&c);
  for hp in [20,50,100]{b.player.hp=hp;b.player.max_hp=100;b.enemy_status=StatusCondition::Poison;let mut fb=canvas();b.draw(&mut fb);let dy=b.bounce_off(false);
   assert!(opaque(&fb,&raw(&format!("hp-{hp}")),48,8,174,89+dy)>300);
   let data=raw("status_psn");for t in 0..3{opaque(&fb,&data[t*256..(t+1)*256],8,8,20+t as i32*8,30);}
   assert!(ink_count(&fb,(20,18,80,12))>10,"healthbox uses saved text ink");assert!(ink_count(&fb,(0,120,116,40))>10,"message uses saved text ink");fb.save_png(&output().join(format!("single-hp-{hp}.png"))).unwrap();
  }
 }
 #[test] fn caught_marker_uses_saved_art_only_for_healthy_wild_opponents(){
  let d=Pokedex::load();let c=TypeChart::load();let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",12,&["SCRATCH"])],"MAGIKARP",20,17);settle(&mut b,&d,&c);
  let mut plain=canvas();b.draw(&mut plain);b.enemy_already_caught=true;let mut caught=canvas();b.draw(&mut caught);assert!(opaque(&caught,&raw("ball_caught"),8,8,20,30)>20);assert_ne!(plain.data,caught.data);caught.save_png(&output().join("single-caught.png")).unwrap();
  b.is_trainer=true;let mut trainer=canvas();b.draw(&mut trainer);for y in 30..38{for x in 20..28{let o=(y*240+x)*4;assert_eq!(&trainer.data[o..o+4],&plain.data[o..o+4]);}}
  b.is_trainer=false;b.enemy_status=StatusCondition::Poison;let mut status=canvas();b.draw(&mut status);let data=raw("status_psn");for t in 0..3{opaque(&status,&data[t*256..(t+1)*256],8,8,20+t as i32*8,30);}
 }
 #[test] fn both_player_avatars_draw_all_five_saved_throw_poses(){
  let d=Pokedex::load();for (female,name) in [(false,"red"),(true,"leaf")]{let art=raw(&format!("battle_back_{name}"));
   for (f,t) in [(0,0),(1,1),(2,21),(3,27),(4,33)]{let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",12,&["SCRATCH"])],"MAGIKARP",20,17);b.player_female=female;b.phase=BattlePhase::Intro;b.frame=120;b.sendout_t=Some(t);let mut fb=canvas();b.draw(&mut fb);
    let x=48-(SEND_OUT_TRAINER_WALK*t.min(SEND_OUT_TRAINER_OUT) as i32/SEND_OUT_TRAINER_OUT as i32);let count=opaque(&fb,&art[f*16384..(f+1)*16384],64,64,x,48);assert!(count>100,"{name}/{f}: {count}");fb.save_png(&output().join(format!("back-{name}-{f}.png"))).unwrap();
   }
  }
 }
}
'''
DOUBLE=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_dynamic_double {
 use super::*;
'''+COMMON+r'''
 #[test] fn doubles_use_saved_hp_tiles_status_and_text_colors(){
  let d=Pokedex::load();let c=TypeChart::load();let party=vec![Mon::new(&d,"CHARMANDER",20,&["SCRATCH"]),Mon::new(&d,"SQUIRTLE",20,&["TACKLE"])];let mut b=DoubleBattle::new_trainer(&d,&party,"YOUNG_COUPLE_GIA_JES","GIA & JES",20,vec![Mon::new(&d,"MEOWTH",20,&["SCRATCH"]),Mon::new(&d,"RATTATA",20,&["TACKLE"])],17);settle_intro(&mut b,&d,&c);for _ in 0..60{b.update_ui(&d,&c,&InputState::new());}
  b.player[1].mon.hp=50;b.player[1].mon.max_hp=100;b.enemy[1].status=StatusCondition::Burn;let mut fb=canvas();b.draw(&mut fb);
  let (x,y)=firered_data::battle_bg::healthbox_origin(firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES[2]);opaque(&fb,&raw("hp-50"),48,8,x+48,y+16);
  let (x,y)=firered_data::battle_bg::healthbox_origin(firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES[3]);let data=raw("status_brn");for t in 0..3{opaque(&fb,&data[t*256..(t+1)*256],8,8,x+8+t as i32*8,y+16);}
  assert!(ink_count(&fb,(0,0,116,60))>10);fb.save_png(&output().join("double.png")).unwrap();
 }
}
'''
GAME=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_dynamic_game {
 use super::*;
 #[test] fn field_wild_safari_and_trainer_entry_copy_saved_player_gender(){
  let mut g=FireRedGame::new("PalletTown").unwrap();g.player_female=true;g.party=vec![firered_data::Mon::new(&g.pokedex,"CHARMANDER",12,&["SCRATCH"])];
  for safari in [false,true]{g.safari_active=safari;g.start_wild_battle("MAGIKARP",20);assert!(g.battle.as_ref().unwrap().player_female);assert_eq!(g.battle.as_ref().unwrap().safari,safari);}
  g.safari_active=false;g.start_trainer_battle("BUG_CATCHER_RICK");assert!(g.battle.as_ref().unwrap().player_female);
 }
}
'''
