"""Independent saved RGBA expectations for ball/particle runtime consumers."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_assets
from studio_ui_art import BALLS

def expected(studio, output):
    seen = set()
    for bundle in studio_assets.library(studio.ROOT)['tilesets']:
        for slot, key in bundle.get('ui_icons', {}).items():
            if not slot.startswith('battle_ball_'):
                continue
            sprite = next(s for s in bundle['sprites'] if s['id'] == key)
            colors = [bytes.fromhex(c[1:]) + bytes([255 if i else 0])
                      for i, c in enumerate(bundle['palette'])]
            raw = b''.join(colors[i] for frame in sprite['frames'] for i in frame)
            (output / (slot + '.rgba')).write_bytes(raw)
            seen.add(slot)
    assert seen == {'battle_ball_' + n for n in (*BALLS, 'particles')}, seen

BALL = r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_ball_art {
 use super::*;
 use dotzuki_engine::{render::{FrameBuffer,Rgba},render_config::RenderConfig};
 fn out()->std::path::PathBuf {std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into()}
 fn raw(name:&str)->Vec<u8>{std::fs::read(out().join(format!("battle_ball_{name}.rgba"))).unwrap()}
 fn canvas()->FrameBuffer{FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(19,29,39))}
 fn kinds()->[BallKind;12]{[BallKind::Poke,BallKind::Great,BallKind::Ultra,BallKind::Master,BallKind::Safari,BallKind::Net,BallKind::Dive,BallKind::Nest,BallKind::Repeat,BallKind::Timer,BallKind::Luxury,BallKind::Premier]}
 fn check(fb:&FrameBuffer,art:&[u8],w:usize,h:usize,cx:usize,cy:usize,mirror:bool,mix:u8){
  for y in 0..h {for x in 0..w {
   let src=(y*w+if mirror{w-1-x}else{x})*4;
   let mut expected=[19,29,39,255];
   if art[src+3]>0 {expected.copy_from_slice(&art[src..src+4]);if mix>0 {for c in &mut expected[..3]{let v=(*c as i32)>>3;let blended=v+(((31-v)*mix as i32)>>4);*c=((blended<<3)|(blended>>2))as u8;}}}
   let dst=((cy-h/2+y)*240+cx-w/2+x)*4;
   assert_eq!(&fb.data[dst..dst+4],&expected,"pixel {x},{y}, mix {mix}, mirror {mirror}");
  }}
 }
 #[test] fn saved_ball_frames_and_native_fallback_alias_reach_drawer(){
  let mut atlas=canvas();
  for (i,kind) in kinds().into_iter().enumerate(){let data=raw(kind.art_name());
   assert_eq!(firered_data::battle_balls::art(kind.art_name()).as_slice(),data);
   for f in 0..3 {let art=&data[f*1024..(f+1)*1024];
    assert_eq!(firered_data::battle_balls::frame(kind.art_name(),f),art);
    for mix in [0,8,16]{let mut fb=canvas();draw_ball_frame_mixed(&mut fb,80,60,kind,f,mix);check(&fb,art,16,16,80,60,false,mix);}
    draw_ball_frame(&mut atlas,16+i as i32*18,20+f as i32*24,kind,f);
   }
   assert_eq!(firered_data::battle_balls::frame(kind.art_name(),99),&data[2048..3072]);
  }
  assert_eq!(firered_data::battle_balls::art("unknown"),firered_data::battle_balls::art("poke"));
  atlas.save_png(&out().join("balls.png")).unwrap();
 }
 #[test] fn saved_particles_keep_all_frames_mirrors_and_white_fades(){
  let data=raw("particles");assert_eq!(firered_data::battle_balls::particles(),data);
  let mut atlas=canvas();for f in 0..8 {let art=&data[f*256..(f+1)*256];
   for mirror in [false,true]{for mix in [0,8,16]{let mut fb=canvas();draw_particle(&mut fb,80,60,f,mirror,mix);check(&fb,art,8,8,80,60,mirror,mix);}}
   draw_particle(&mut atlas,20+f as i32*24,40,f,false,0);
   draw_particle(&mut atlas,20+f as i32*24,64,f,true,0);
  }
  atlas.save_png(&out().join("particles.png")).unwrap();
 }
}
'''

BATTLE = r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_capture_art {
 use super::*;
 #[test] fn actual_battle_draw_uses_saved_ball_during_capture(){
  use crate::ball_anim::{BallAnim,BallKind,BallOutcome};
  let d=Pokedex::load();let c=TypeChart::load();
  let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",12,&["SCRATCH"])],"MAGIKARP",20,17);
  let mut input=InputState::new();for _ in 0..800 {if matches!(b.phase,BattlePhase::Menu){break}input.begin_frame();input.press(GbButton::A);b.update(&d,&c,&input);input.release(GbButton::A);}
  assert!(matches!(b.phase,BattlePhase::Menu));for _ in 0..180{input.begin_frame();b.update(&d,&c,&input);}
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  for kind in [BallKind::Poke,BallKind::Great,BallKind::Ultra,BallKind::Master,BallKind::Safari,BallKind::Net,BallKind::Dive,BallKind::Nest,BallKind::Repeat,BallKind::Timer,BallKind::Luxury,BallKind::Premier]{
   let data=std::fs::read(output.join(format!("battle_ball_{}.rgba",kind.art_name()))).unwrap();
   b.ball_anim=Some(BallAnim::start(kind,3,BallOutcome::Caught));let mut checked=0;
   for _ in 0..600 {let f=b.ball_anim.as_ref().unwrap().frame();if let Some((cx,cy))=f.ball {
    if cx>=8&&cx<232&&cy>=8&&cy<104 {
     let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0));b.draw(&mut fb);
     let offset=if f.open{1024}else{0};let mut n=0;
     for y in 0..16 {for x in 0..16 {let src=offset+(y*16+x)*4;if data[src+3]==0{continue}let dst=(((cy-8)as usize+y)*240+(cx-8)as usize+x)*4;assert_eq!(&fb.data[dst..dst+4],&data[src..src+4]);n+=1;}}
     assert!(n>50);checked+=1;
     if checked==1 {fb.save_png(&output.join(format!("capture-{}.png",kind.art_name()))).unwrap();}
    }
   }let anim=b.ball_anim.as_mut().unwrap();anim.tick();if anim.is_done(){break}}
   assert!(checked>10,"{}: {checked}",kind.art_name());
  }
 }
}
'''
