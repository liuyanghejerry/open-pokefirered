"""Compile actual saved title bindings and inspect the startup renderer."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from PIL import Image
import studio_assets,studio_battle_art

def expected(studio,output):
    seen=set()
    for b in studio_assets.library(studio.ROOT)['tilesets']:
        for slot,ids in b.get('title_layers',{}).items():
            image=Image.new('RGBA',(256,160))
            for id in ids:image.alpha_composite(studio_battle_art.render(b,id))
            (output/(slot+'.rgba')).write_bytes(image.tobytes());seen.add(slot)
    assert seen=={'box','logo','field','copyright'},seen

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_title_art {
 use super::*;
 fn output()->std::path::PathBuf{std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap())}
 fn expected(slot:&str)->Vec<u8>{std::fs::read(output().join(format!("{slot}.rgba"))).unwrap()}
 fn frame(s:&Startup)->FrameBuffer{
  let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
  s.draw(&mut fb,&vec![None;240*160],&Slash::new());fb
 }
 #[test] fn saved_layers_decode_and_render_normal_intro(){
  for slot in ["box","logo","field","copyright"]{assert_eq!(firered_data::studio_title_art::layer(slot).unwrap(),expected(slot));}
  let mut g=FireRedGame::new("PalletTown").unwrap();let mut s=Startup::new();let box_art=expected("box");let mut saw_gray=false;
  for i in 0..400 {
   if i==140 { // Existing title timing: boot 1598, full grayscale before window sweep.
    let f=frame(&s);let mut checked=0;
    for y in 0..160 {for x in 0..240 {let p=&box_art[(y*256+x)*4..][..4];if p[3]==0{continue}
     let luminance=((p[0] as u32>>3)*76+(p[1] as u32>>3)*151+(p[2] as u32>>3)*29)>>8;
     let value=match luminance {0..=4=>0,5..=9=>5,10..=14=>11,15..=19=>16,20..=24=>21,25..=29=>27,_=>31};
     let channel=(value<<3)|(value>>2);assert_eq!(f.get_pixel(x as u32,y as u32).unwrap(),Rgba::new(channel,channel,channel,255));checked+=1;
    }}assert!(checked>500);f.save_png(&output().join("grayscale.png")).unwrap();saw_gray=true;
   }
   s.tick(&mut g,false);if s.run{break}
  }
  assert!(saw_gray&&s.run);s.tick(&mut g,false);
  let actual=frame(&s);let mut pixels=vec![0u8;240*160*4];for p in pixels.chunks_exact_mut(4){p[3]=255;}
  for slot in ["field","copyright","box","logo"]{
   let source=expected(slot);
   for y in 0..160 {for x in 0..240 {let p=&source[(y*256+x)*4..][..4];if p[3]==0{continue}
    let dst=&mut pixels[(y*240+x)*4..][..4];for c in 0..3{let v=p[c]>>3;dst[c]=(v<<3)|(v>>2);}dst[3]=255;
   }}
  }
  assert_eq!(actual.data,pixels,"saved title layers composite in the actual settled renderer");
  actual.save_png(&output().join("settled.png")).unwrap();
 }
}
'''
