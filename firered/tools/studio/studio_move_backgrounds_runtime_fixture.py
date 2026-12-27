"""Saved move backgrounds checked through the native interpreter and battle draw."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from PIL import Image
import studio_assets,studio_battle_art,studio_screen_art

def expected(studio,output):
 seen=set()
 for b in studio_assets.library(studio.ROOT)['tilesets']:
  for slot,ids in b.get('screen_layers',{}).items():
   if slot not in studio_screen_art.MOVE_BACKGROUNDS:continue
   image=Image.new('RGBA',(240,112))
   for key in ids:image.alpha_composite(studio_battle_art.render(b,key))
   (output/(slot+'.rgba')).write_bytes(image.tobytes());seen.add(slot)
 assert seen==set(studio_screen_art.MOVE_BACKGROUNDS),seen

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_move_backgrounds {
 use super::*;
 fn output()->std::path::PathBuf{std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap())}
 fn raw(id:u8)->Vec<u8>{std::fs::read(output().join(format!("move_bg_{id}.rgba"))).unwrap()}
 fn canvas()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK)}
 fn battle()->Battle{
  let d=Pokedex::load();let c=TypeChart::load();let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",12,&["SCRATCH"])],"MAGIKARP",20,17);
  let mut a=InputState::new();for _ in 0..(2*(SEND_OUT_LEN as usize+140)+40){if matches!(b.phase,BattlePhase::Menu){break}a.begin_frame();a.press(GbButton::A);b.update(&d,&c,&a);a.release(GbButton::A);}assert!(matches!(b.phase,BattlePhase::Menu));for _ in 0..32{a.begin_frame();b.update(&d,&c,&a);}
  b.party_tray=None;b
 }
 fn controlled(id:u8,fade:bool)->crate::move_anim::MoveAnim<'static>{
  let commands=serde_json::json!([[if fade{"fadetobg"}else{"changebg"},id],["waitbgfadeout"],["waitbgfadein"],["delay",8],["restorebg"],["waitbgfadeout"],["waitbgfadein"],["end"]]);
  let db=serde_json::json!({"moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":commands}});
  let db=Box::leak(Box::new(serde_json::from_value::<firered_data::move_anims::MoveAnimsDb>(db).unwrap()));
  crate::move_anim::MoveAnim::new(db,"TEST",true,false,0).unwrap()
 }
 fn compare_background(b:&Battle,fb:&FrameBuffer,id:u8,fade:u32)->usize{
  let data=raw(id);let (ex,ey)=firered_data::battle_bg::enemy_pic_origin(&b.enemy.species);let (px,py)=firered_data::battle_bg::player_pic_origin(&b.player.species);let mut n=0;
  for y in 0..112i32{for x in 0..240i32{
   if (ex..ex+64).contains(&x)&&(ey..ey+64).contains(&y)||(px..px+64).contains(&x)&&(py..py+64).contains(&y)||(12..140).contains(&x)&&(14..46).contains(&y)||(126..240).contains(&x)&&(72..112).contains(&y){continue}
   let p=((y*240+x)*4) as usize;let c=if data[p+3]==0{[0x28,0x50,0x88,255]}else{[data[p],data[p+1],data[p+2],255]};let expected=[(c[0] as u32*(16-fade)/16) as u8,(c[1] as u32*(16-fade)/16) as u8,(c[2] as u32*(16-fade)/16) as u8,255];
   assert_eq!(&fb.data[p..p+4],&expected,"background {id},fade {fade},({x},{y})");n+=1;
  }}assert_eq!(n,11440,"all unobscured field pixels checked");n
 }
 #[test] fn all_twenty_seven_saved_backgrounds_reach_native_getter(){
  for id in 0..27{let image=firered_data::battle_bg::move_anim_bg(id).unwrap();assert_eq!((image.width,image.height),(240,112));assert_eq!(image.pixels,raw(id),"background {id}");}
  assert!(firered_data::battle_bg::move_anim_bg(27).is_none());assert!(firered_data::battle_bg::move_anim_bg(255).is_none());
 }
 #[test] fn every_active_background_is_drawn_and_restores_original_battle(){
  for id in 0..27{let mut b=battle();let mut baseline=canvas();b.draw(&mut baseline);let mut anim=controlled(id,false);anim.tick();assert_eq!(anim.bg_state(),(Some(id),0));b.move_anim=Some(anim);let mut fb=canvas();b.draw(&mut fb);
   if id==0{assert_eq!(fb.data,baseline.data,"BG_NONE is interpreter sentinel");}else{compare_background(&b,&fb,id,0);}
   fb.save_png(&output().join(format!("background-{id}.png"))).unwrap();
   for _ in 0..200{let a=b.move_anim.as_mut().unwrap();if a.is_done(){break}a.tick();}
   let a=b.move_anim.as_ref().unwrap();assert!(a.is_done());assert_eq!(a.bg_state(),(None,0));let mut restored=canvas();b.draw(&mut restored);assert_eq!(restored.data,baseline.data,"background {id} restores field without residue");
  }
 }
 #[test] fn fade_to_saved_background_keeps_sixteen_level_dip(){
  let mut b=battle();b.move_anim=Some(controlled(3,true));let mut checked=std::collections::BTreeSet::new();
  for _ in 0..140{b.move_anim.as_mut().unwrap().tick();let (id,level)=b.move_anim.as_ref().unwrap().bg_state();if id==Some(3){let mut fb=canvas();b.draw(&mut fb);compare_background(&b,&fb,3,level);checked.insert(level);}}
  assert!(checked.contains(&0)&&checked.len()>8,"fade levels {checked:?}");
 }
 #[test] fn native_psychic_script_reads_the_saved_psychic_background(){
  let mut b=battle();assert!(b.start_move_anim("PSYCHIC",true,None));let mut found=false;
  for _ in 0..400{b.move_anim.as_mut().unwrap().tick();let a=b.move_anim.as_ref().unwrap();if a.bg_state()==(Some(3),0){let mut fb=canvas();b.draw(&mut fb);let data=raw(3);let mut n=0;
    for y in 0..8{for x in 0..120{let p=(y*240+x)*4;if data[p+3]!=0{assert_eq!(&fb.data[p..p+4],&data[p..p+4]);n+=1;}}}assert!(n>800);fb.save_png(&output().join("native-psychic.png")).unwrap();found=true;break;}
  }assert!(found,"native Psychic reached its background");
 }
}
'''
