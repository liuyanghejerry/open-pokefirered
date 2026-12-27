"""Saved icon plans exercised through runtime getters and icon draw functions."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_assets,studio_ui_art

def expected(studio,output):
 seen=set()
 for b in studio_assets.library(studio.ROOT)['tilesets']:
  for slot,key in b.get('ui_icons',{}).items():
   s=next(s for s in b['sprites'] if s['id']==key)
   colors=[bytes.fromhex(c[1:])+bytes([255 if i else 0]) for i,c in enumerate(b['palette'])]
   (output/(slot+'.rgba')).write_bytes(b''.join(colors[i] for f in s['frames'] for i in f));seen.add(slot)
 assert {'party_ball','held_item','status','types','caught','keypad'}<=seen

COMMON=r'''
 fn output()->std::path::PathBuf{std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap())}
 fn frame()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39))}
 fn compare(fb:&FrameBuffer,raw:&[u8],w:usize,h:usize){
  for y in 0..160usize {for x in 0..240usize {
   let mut wanted=[19,29,39,255];
   if x>=20&&x<20+w&&y>=20&&y<20+h{
    let p=&raw[((y-20)*w+x-20)*4..][..4];if p[3]!=0{wanted.copy_from_slice(p);}
   }
   let i=(y*240+x)*4;assert_eq!(&fb.data[i..i+4],&wanted,"pixel {x},{y}");
  }}
 }
'''
PARTY=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_ui_party {
 use super::*;
'''+COMMON+r'''
 #[test] fn saved_party_icons_render_every_frame(){
  for (slot,raw,w,h,n,cols) in [
   ("party_ball",pm::pokeball(),32,32,2,1),
   ("held_item",pm::hold_icons(),8,8,2,1),
   ("status",pm::status_icons(),32,8,8,1)]{
   let expected=std::fs::read(output().join(format!("{slot}.rgba"))).unwrap();
   for f in 0..n{
    let mut fb=frame();blit_frame(&mut fb,raw,w as i32,h as i32,cols,f,20+w as i32/2,20+h as i32/2);
    compare(&fb,&expected[f*w*h*4..(f+1)*w*h*4],w,h);
    fb.save_png(&output().join(format!("{slot}-{f}.png"))).unwrap();
   }
  }
 }
}
'''
SUMMARY=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_ui_summary {
 use super::*;
'''+COMMON+r'''
 #[test] fn saved_types_and_keypad_render_every_frame(){
  for (slot,w,h,n) in [("types",32,12,18),("keypad",8,12,6)]{
   let raw=std::fs::read(output().join(format!("{slot}.rgba"))).unwrap();
   for f in 0..n{
    let mut fb=frame();
    if slot=="types"{draw_type_chip(&mut fb,f as u8,20,20);}else{draw_keypad(&mut fb,f,20,20);}
    compare(&fb,&raw[f*w*h*4..(f+1)*w*h*4],w,h);
    fb.save_png(&output().join(format!("{slot}-{f}.png"))).unwrap();
   }
  }
  let caught=std::fs::read(output().join("caught.rgba")).unwrap();
  assert_eq!(firered_data::summary::caught_icon(),caught);
 }
}
'''

DEX=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_ui_dex {
 use super::*;
 #[test] fn saved_caught_marker_is_drawn_in_numerical_list(){
  let out=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let raw=std::fs::read(out.join("caught.rgba")).unwrap();
  let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
  let rows=vec!["BULBASAUR".to_string()];
  draw_dex_numerical_list(&mut fb,0,&rows,&rows,&rows,"NUMERICAL MODE",0);
  let mut checked=0;
  for y in 0..12 {for x in 0..12 {let p=&raw[(y*12+x)*4..][..4];if p[3]==0{continue}
   let i=((18+y)*240+56+x)*4;assert_eq!(&fb.data[i..i+4],p);checked+=1;
  }}assert!(checked>20);
  fb.save_png(&out.join("caught-list.png")).unwrap();
 }
}
'''
