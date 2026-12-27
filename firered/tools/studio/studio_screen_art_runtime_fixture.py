"""Saved menu artwork checked against independent Python prefab composition."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from PIL import Image
import studio_assets,studio_battle_art,studio_screen_art

def expected(studio,output):
    seen=set()
    for b in studio_assets.library(studio.ROOT)['tilesets']:
        for slot,ids in b.get('screen_layers',{}).items():
            _,w,h=studio_screen_art.SLOTS[slot];image=Image.new('RGBA',(w,h))
            for id in ids:image.alpha_composite(studio_battle_art.render(b,id))
            (output/(slot+'.rgba')).write_bytes(image.tobytes());seen.add(slot)
    assert {'berry_pouch_bg','berry_pouch_sprite','bag_bg','bag_sprite','item_pc_bg'}<=seen,seen

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_screen_art {
 use super::*;
 use dotzuki_engine::render::Rgba;
 #[test] fn saved_berry_art_reaches_the_real_screen_renderer(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let bg=std::fs::read(output.join("berry_pouch_bg.rgba")).unwrap();
  let pouch=std::fs::read(output.join("berry_pouch_sprite.rgba")).unwrap();
  assert_eq!(firered_data::berry_pouch::bg(),bg);assert_eq!(firered_data::berry_pouch::pouch(),pouch);
  let rows=vec![("ORAN_BERRY".into(),2)];
  let screen=PouchScreen{rows:&rows,cursor:0,description:"Test berry.",menu:None,message:None,quantity:None,yes_no:None};
  let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
  draw(&mut fb,&screen,0,12);
  let mut background_checked=0;let mut sprite_checked=0;
  for y in 0..160 {for x in 0..240 {
   let offset=(y*240+x)*4;
   if (8..72).contains(&x)&&(44..108).contains(&y){
    let p=((y-44)*64+x-8)*4;
    if pouch[p+3]!=0{assert_eq!(&fb.data[offset..offset+4],&pouch[p..p+4],"pouch ({x},{y})");sprite_checked+=1;continue}
   }
   // CreateBerryPouchItemIcon centers a 32x32 OBJ at (24,147); its 24x24
   // image begins at the OBJ top-left (8,131), without a four-pixel inset.
   if (8..32).contains(&x)&&(131..155).contains(&y){continue}
   if (8..80).contains(&x)&&(8..24).contains(&y)||(88..232).contains(&x)&&(8..120).contains(&y)||(40..240).contains(&x)&&(128..160).contains(&y){continue}
   assert_eq!(&fb.data[offset..offset+4],&bg[offset..offset+4],"background ({x},{y})");background_checked+=1;
  }}
  assert!(sprite_checked>200&&background_checked>10000);
  fb.save_png(&output.join("berry-pouch.png")).unwrap();
 }
 #[test] fn saved_bag_art_reaches_the_shared_field_and_battle_page(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let bg=std::fs::read(output.join("bag_bg.rgba")).unwrap();let bag_art=std::fs::read(output.join("bag_sprite.rgba")).unwrap();
  assert_eq!(firered_data::battle_bg::bag_bg(),bg);assert_eq!(firered_data::battle_bg::bag_male(),bag_art);
  let bag=firered_data::Bag::starter();let items=firered_data::ItemDb::shared();
  for pocket in 0..5 {
   let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
   crate::battle::draw_bag_page(&mut fb,&bag,items,pocket,0);
   let mut bg_checked=0;let mut sprite_checked=0;
   for y in 0..160 {for x in 0..240 {
    let o=(y*240+x)*4;
    if (70..84).contains(&x)&&(62..82).contains(&y){continue}
    if (8..72).contains(&x)&&(36..100).contains(&y){let p=((y-36)*64+x-8)*4;if bag_art[p+3]!=0{assert_eq!(&fb.data[o..o+4],&bag_art[p..p+4]);sprite_checked+=1;continue}}
    if x>=88&&y<112||x>=20&&x<88&&y<28||x>=40&&y>=112||(8..40).contains(&x)&&(124..156).contains(&y){continue}
    if bg[o+3]==0{continue}assert_eq!(&fb.data[o..o+4],&bg[o..o+4],"bag background ({x},{y})");bg_checked+=1;
   }}
   assert!(bg_checked>5000&&sprite_checked>200);
   if pocket==0{fb.save_png(&output.join("bag-page.png")).unwrap();}
  }
 }

}
'''

GAME_TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_item_pc_art {
 use super::*;
 #[test] fn saved_item_pc_background_reaches_withdraw_and_deposit(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());let bg=std::fs::read(output.join("item_pc_bg.rgba")).unwrap();assert_eq!(firered_data::battle_bg::item_pc_bg(),bg);
  let mut g=FireRedGame::new("PalletTown_PlayersHouse_2F").unwrap();
  for flag in ["oak_intro_seen","pika_intro_seen","starter_chosen"]{g.story_flags.push(flag.into());}
  g.player_name="RED".into();g.rival_name="BLUE".into();g.bag=firered_data::Bag::starter();
  g.pc_menu=Some(PcMenu::new(PcKind::Bedroom));
  for page in [3,4]{
   g.pc_menu.as_mut().unwrap().page=page;let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut fb);
   let mut checked=0;
   for y in 0..160{for x in 0..240{
    if (8..88).contains(&x)&&(8..40).contains(&y)||(56..208).contains(&x)&&(8..104).contains(&y)||(40..240).contains(&x)&&y>=112||(8..40).contains(&x)&&(124..156).contains(&y)||(120..136).contains(&x)&&(y<16||(96..112).contains(&y)){continue}
    let o=(y*240+x)*4;assert_eq!(&fb.data[o..o+4],&bg[o..o+4],"PC page {page} ({x},{y})");checked+=1;
   }}assert!(checked>10000);fb.save_png(&output.join(format!("item-pc-{page}.png"))).unwrap();
  }
 }
}
'''
