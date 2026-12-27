"""Independent saved-art expectations and actual battle/evolution UI consumers."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from PIL import Image
import studio_assets,studio_battle_art
SCREENS={'battle_textbox':(240,160),'evolution_bg':(240,160)}
ICONS={'healthbox_opponent':(128,32,1),'healthbox_player':(128,64,1),'healthbox_doubles_player':(128,32,1),'healthbox_doubles_opponent':(128,32,1),'healthbox_safari':(128,64,1),'party_summary_bar':(128,8,1),'bag_swap':(16,16,2),'red_arrow':(16,16,1),'scroll_arrow':(16,16,4),'enemy_mon_shadow':(32,8,1)}
def expected(studio,output):
 seen=set()
 for b in studio_assets.library(studio.ROOT)['tilesets']:
  for slot,ids in b.get('screen_layers',{}).items():
   if slot not in SCREENS:continue
   image=Image.new('RGBA',SCREENS[slot])
   for key in ids:image.alpha_composite(studio_battle_art.render(b,key))
   (output/(slot+'.rgba')).write_bytes(image.tobytes());seen.add(slot)
  for slot,key in b.get('ui_icons',{}).items():
   if slot not in ICONS:continue
   s=next(s for s in b['sprites'] if s['id']==key);pal=[bytes.fromhex(c[1:])+bytes([255 if i else 0]) for i,c in enumerate(b['palette'])]
   (output/(slot+'.rgba')).write_bytes(b''.join(pal[i] for f in s['frames'] for i in f));seen.add(slot)
 assert seen==set(SCREENS)|set(ICONS),seen
COMMON=r'''
 fn output()->std::path::PathBuf{std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap())}
 fn raw(name:&str)->Vec<u8>{std::fs::read(output().join(format!("{name}.rgba"))).unwrap()}
 fn canvas()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39))}
 fn top_border(fb:&FrameBuffer,name:&str,x0:i32,y0:i32){
  let art=raw(name);let mut count=0;
  for y in 0..5usize{for x in 0..128usize{let (tx,ty)=(x0+x as i32,y0+y as i32);if !(0..240).contains(&tx)||!(0..160).contains(&ty){continue}
   let p=(y*128+x)*4;if art[p+3]==0{continue}let o=(ty as usize*240+tx as usize)*4;
   assert_eq!(&fb.data[o..o+4],&art[p..p+4],"{name} ({tx},{ty})");count+=1;
  }}assert!(count>80,"{name}: only {count} border pixels checked");
 }
 fn isolated(fb:&FrameBuffer,art:&[u8],w:usize,h:usize,flip:bool){
  for y in 0..160usize{for x in 0..240usize{
   let mut wanted=[19,29,39,255];
   if (20..20+w).contains(&x)&&(20..20+h).contains(&y){let sx=if flip{w-1-(x-20)}else{x-20};let p=((y-20)*w+sx)*4;if art[p+3]!=0{wanted.copy_from_slice(&art[p..p+4]);}}
   let o=(y*240+x)*4;assert_eq!(&fb.data[o..o+4],&wanted,"isolated ({x},{y})");
  }}
 }
'''
BATTLE=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_battle_ui {
 use super::*;
'''+COMMON+r'''
 fn settle(b:&mut Battle,d:&Pokedex,c:&TypeChart){
  let mut a=InputState::new();for _ in 0..(2*(SEND_OUT_LEN as usize+140)+40){if matches!(b.phase,BattlePhase::Menu){break}a.begin_frame();a.press(GbButton::A);b.update(d,c,&a);a.release(GbButton::A);}
  assert!(matches!(b.phase,BattlePhase::Menu));for _ in 0..32{a.begin_frame();b.update(d,c,&a);}
 }
 #[test] fn saved_battle_interface_getters_keep_every_native_frame(){
  for (slot,get) in [("healthbox_opponent",firered_data::battle_bg::healthbox_opponent as fn()->&'static [u8]),("healthbox_player",firered_data::battle_bg::healthbox_player),("healthbox_doubles_player",firered_data::battle_bg::healthbox_doubles_player),("healthbox_doubles_opponent",firered_data::battle_bg::healthbox_doubles_opponent),("healthbox_safari",firered_data::battle_bg::healthbox_safari),("party_summary_bar",firered_data::battle_bg::party_summary_bar),("red_arrow",firered_data::battle_bg::red_arrow),("enemy_mon_shadow",firered_data::battle_bg::enemy_mon_shadow),("battle_textbox",firered_data::battle_bg::textbox_frame),("evolution_bg",firered_data::battle_bg::evolution_terrain)]{assert_eq!(get(),raw(slot),"{slot}");}
  let swap=raw("bag_swap");for f in 0..2{assert_eq!(firered_data::battle_bg::bag_swap(f),&swap[f*1024..(f+1)*1024]);}
  let arrows=raw("scroll_arrow");for f in 0..4{assert_eq!(firered_data::battle_bg::scroll_arrow(f),&arrows[f*1024..(f+1)*1024]);}
 }
 #[test] fn saved_single_and_safari_healthboxes_and_shadow_reach_full_battle_draw(){
  let d=Pokedex::load();let c=TypeChart::load();let party=vec![Mon::new(&d,"CHARMANDER",12,&["SCRATCH"])];
  let mut b=Battle::new(&d,party.clone(),"MAGNETON",20,17);settle(&mut b,&d,&c);let mut fb=canvas();b.draw(&mut fb);
  top_border(&fb,"healthbox_opponent",12,14);top_border(&fb,"healthbox_player",126,PLAYER_BOX.1+b.bounce_off(false));
  assert!(firered_data::battle_bg::mon_coords("MAGNETON").1>0);let shadow=raw("enemy_mon_shadow");let mut checked=0;
  for y in 0..8{for x in 0..32{let p=(y*32+x)*4;if shadow[p+3]==0{continue}let o=((65+y)*240+160+x)*4;assert_eq!(&fb.data[o..o+4],&shadow[p..p+4]);checked+=1;}}assert!(checked>20);
  // The top edge of the message panel remains visible above the action menu.
  let text=raw("battle_textbox");let mut panel=0;for y in 112..118{for x in 0..96{let p=(y*240+x)*4;if text[p+3]!=0{assert_eq!(&fb.data[p..p+4],&text[p..p+4]);panel+=1;}}}assert!(panel>100);
  fb.save_png(&output().join("single.png")).unwrap();
  let mut safari=Battle::new_safari(&d,party,"NIDORAN_F",22,3,[31;6]);settle(&mut safari,&d,&c);let mut fb=canvas();safari.draw(&mut fb);top_border(&fb,"healthbox_safari",126,56);fb.save_png(&output().join("safari.png")).unwrap();
 }
 #[test] fn saved_scroll_arrows_and_party_tray_use_real_shared_drawers(){
  let arrows=raw("scroll_arrow");for f in 0..4{let mut fb=canvas();draw_scroll_arrow(&mut fb,20,20,f,0,1);isolated(&fb,&arrows[f*1024..(f+1)*1024],16,16,false);}
  let mut tray=PartyTray::new(vec![],vec![]);tray.t=100;let mut fb=canvas();draw_party_tray(&mut fb,&tray,false,None);let art=raw("party_summary_bar");let mut count=0;
  for y in 0..8{for x in 0..104{let p=(y*128+x)*4;if art[p+3]==0{continue}let o=((96+y)*240+136+x)*4;assert_eq!(&fb.data[o..o+4],&art[p..p+4]);count+=1;}}assert!(count>100);fb.save_png(&output().join("party-tray.png")).unwrap();
 }
}
'''
DOUBLE=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_double_ui {
 use super::*;
'''+COMMON+r'''
 #[test] fn saved_doubles_art_reaches_all_four_settled_healthboxes(){
  let d=Pokedex::load();let c=TypeChart::load();let party=vec![Mon::new(&d,"CHARMANDER",20,&["SCRATCH"]),Mon::new(&d,"SQUIRTLE",20,&["TACKLE"])];
  let mut b=DoubleBattle::new_trainer(&d,&party,"YOUNG_COUPLE_GIA_JES","GIA & JES",20,vec![Mon::new(&d,"MEOWTH",20,&["SCRATCH"]),Mon::new(&d,"RATTATA",20,&["TACKLE"])],17);settle_intro(&mut b,&d,&c);
  let input=InputState::new();for _ in 0..60{b.update_ui(&d,&c,&input);}
  let mut fb=canvas();b.draw(&mut fb);
  let centers=firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES;
  for (slot,center) in centers.into_iter().enumerate(){let (x,y)=firered_data::battle_bg::healthbox_origin(center);let y=y+if slot==0{b.bounce_off(false)}else{0};top_border(&fb,if slot%2==0{"healthbox_doubles_player"}else{"healthbox_doubles_opponent"},x,y);}
  fb.save_png(&output().join("double.png")).unwrap();
 }
}
'''
GAME=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_game_ui {
 use super::*;
'''+COMMON+r'''
 #[test] fn saved_red_arrow_and_swap_frames_support_mirroring(){
  let red=raw("red_arrow");let mut fb=canvas();blit_red_arrow(&mut fb,20,20);isolated(&fb,&red,16,16,false);
  let swap=raw("bag_swap");for f in 0..2{for flip in [false,true]{let mut fb=canvas();blit_swap_line(&mut fb,f,flip,20,20);isolated(&fb,&swap[f*1024..(f+1)*1024],16,16,flip);}}
 }
 #[test] fn saved_evolution_background_and_textbox_reach_scene_draw(){
  let g=FireRedGame::new("PalletTown").unwrap();let mut ev=EvolutionScene::new(0,"CHARMANDER".into(),"CHARMELEON".into(),false,None,None);ev.phase=EVO_INTRO_MSG;let mut fb=canvas();g.draw_evolution(&mut fb,&ev);
  let bg=raw("evolution_bg");for y in 0..110{for x in 0..240{if (88..152).contains(&x)&&(32..96).contains(&y){continue}let o=(y*240+x)*4;assert_eq!(&fb.data[o..o+4],&bg[o..o+4]);}}
  let text=raw("battle_textbox");for y in 112..160{for x in 0..240{let o=(y*240+x)*4;if text[o+3]!=0{assert_eq!(&fb.data[o..o+4],&text[o..o+4]);}}}
  fb.save_png(&output().join("evolution.png")).unwrap();
 }
}
'''
