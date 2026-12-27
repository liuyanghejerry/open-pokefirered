"""Saved custom opening portraits reach the scene renderer and palette fades."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from PIL import Image
import studio_assets,studio_battle_art

def expected(studio,output):
    seen=set()
    for b in studio_assets.library(studio.ROOT)['tilesets']:
        for slot,ids in b.get('intro_portraits',{}).items():
            image=Image.new('RGBA',(64,96))
            for id in ids:image.alpha_composite(studio_battle_art.render(b,id))
            (output/(slot+'.rgba')).write_bytes(image.tobytes());seen.add(slot)
    assert seen=={'oak','red','leaf'},seen

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_intro_art {
 use super::*;
 fn output()->std::path::PathBuf{std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap())}
 fn render(scene:&IntroScene,mix:u8,color:crate::fade::FadeColor)->FrameBuffer{
  let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
  scene.draw_intro_standard_box(&mut fb,&[],0,None,(mix,mix),false,color);fb
 }
 #[test] fn saved_portraits_select_gender_keep_transparency_and_follow_fades(){
  use crate::fade::FadeColor;
  let mut scene=IntroScene::new();
  for slot in ["oak","red","leaf"] {
   let raw=std::fs::read(output().join(format!("{slot}.rgba"))).unwrap();
   assert_eq!(firered_data::studio_intro_art::portrait(slot),raw);
   for color in [FadeColor::Black,FadeColor::White] {for mix in [0u8,8,16] {
    scene.page=IntroScene::gender_page_index();let mut background=render(&scene,mix,color);
    scene.page=if slot=="oak"{IntroScene::oak_speech_start()}else{IntroScene::gender_page_index()+1};scene.player_female=slot=="leaf";
    // Gender selection also hides the platform; restore it beneath the portrait.
    scene.draw_intro_platform(&mut background,mix,color);let mut wanted=background.data;
    for y in 0..96 {for x in 0..64 {let src=&raw[(y*64+x)*4..][..4];if src[3]==0{continue}
     let dst=&mut wanted[((y+16)*240+x+88)*4..][..4];
     for c in 0..3{dst[c]=if mix==0{src[c]}else{let start=(src[c]>>3) as i32;let target=if color==FadeColor::White{31}else{0};let v=start+((target-start)*mix as i32>>4);((v<<3)|(v>>2)) as u8};}dst[3]=255;
    }}
    let actual=render(&scene,mix,color);if let Some(i)=actual.data.iter().zip(&wanted).position(|(a,b)|a!=b){panic!("{slot} fade {mix} {color:?}: pixel ({}, {}) channel {}: actual {}, expected {}",i/4%240,i/4/240,i%4,actual.data[i],wanted[i]);}
    if color==FadeColor::Black {actual.save_png(&output().join(format!("{slot}-{mix}.png"))).unwrap();}
   }}
  }
 }
}
'''
