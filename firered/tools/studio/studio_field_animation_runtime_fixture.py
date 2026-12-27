"""Saved configuration oracle and actual show-mon lifecycle/rendering checks."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,math
from PIL import Image

def expected(root,out):
 c=json.loads((root/'assets/editor/field-animation.json').read_text())['settings']
 # Number of task ticks is derived from stage distances, not copied task branches.
 for indoor in [False,True]:
  opening=math.ceil(32/c['banner_speed']) if indoor else max(math.ceil(240/c['open_x_speed']),math.ceil((c['outdoor_center']-c['outdoor_top'])/c['open_y_speed']),math.ceil((c['outdoor_bottom']-c['outdoor_center']-1)/c['open_y_speed']))
  closing=math.ceil(32/c['banner_speed']) if indoor else max(1,math.ceil(max(c['outdoor_center']-c['outdoor_top'],c['outdoor_bottom']-c['outdoor_center']-1)/c['close_y_speed']))
  slide_in=math.ceil((320-c['mon_stop_x'])/c['mon_speed']);slide_out=(c['mon_stop_x']+64)//c['mon_speed']+1
  ticks=c['toss_frames']+2+opening+slide_in+c['hold_frames']+1+slide_out+closing+1
  (out/('indoor' if indoor else 'outdoor')).with_suffix('.ticks').write_text(str(ticks))
  # Fully open band at non-tile-aligned authored Y, mon offscreen to isolate art.
  top=c['indoor_top'] if indoor else c['outdoor_top'];bottom=c['indoor_bottom'] if indoor else c['outdoor_bottom'];art_top=c['indoor_top'] if indoor else c['outdoor_center'];name='field_move_streaks'+('_indoors' if indoor else '')
  raw=(root/'assets/field_effects'/(name+'.bin')).read_bytes();indices=[n for byte in raw for n in [byte>>4,byte&15]];palette=(root/'assets/field_effects'/(name+'.pal')).read_bytes();mapping=(root/'assets/field_effects'/(name+'_map.bin')).read_bytes();entries=[int.from_bytes(mapping[i:i+2],'little') for i in range(0,640,2)]
  im=Image.new('RGBA',(240,160),(19,29,39,255))
  for y in range(top,bottom+1):
   for x in range(240):
    rgb=(0,0,0);ly=y-art_top
    if 0<=ly<80:
     sx=(x-7)%256;e=entries[(ly//8)*32+sx//8];tx=sx%8;ty=ly%8
     if e&1024:tx=7-tx
     if e&2048:ty=7-ty
     ink=indices[(e&1023)*64+ty*8+tx]
     if ink:rgb=tuple(palette[ink*3:ink*3+3])
    im.putpixel((x,y),(*rgb,255))
  im.save(out/(('indoor' if indoor else 'outdoor')+'-oracle.png'));(out/(('indoor' if indoor else 'outdoor')+'.rgba')).write_bytes(im.tobytes())
 return c

TEST=r'''
#[cfg(test)]mod studio_field_animation_runtime {
 use super::*;
 fn out()->std::path::PathBuf{std::env::var("STUDIO_FIELD_ANIMATION_OUT").unwrap().into()}
 fn game(map:&str)->FireRedGame{let mut g=FireRedGame::new(map).unwrap();let dex=firered_data::Pokedex::load();g.party.push(firered_data::Mon::new(&dex,"RATTATA",8,&["TACKLE"]));g.party.push(firered_data::Mon::new(&dex,"PIDGEY",9,&["GUST"]));g}
 #[test]fn saved_timing_respects_selected_party_and_overlay_completion(){
  let c=firered_data::field_animation::settings();
  for indoor in [false,true]{
   let mut g=game(if indoor{"CeruleanCave_B1F"}else{"PalletTown"});g.field_effect_args.insert(0,1);g.start_show_mon(None);assert_eq!(g.show_mon.as_ref().unwrap().mon,1);assert_eq!(g.show_mon.as_ref().unwrap().indoor,indoor);
   let mut count=0;let mut hold_ticks=0;let mut stages=std::collections::BTreeSet::new();let input=InputState::new();
   while g.show_mon.is_some(){let e=g.show_mon.as_ref().unwrap();stages.insert(e.step);if e.mon_step==1{assert_eq!(e.mon_x,c.mon_stop_x);hold_ticks+=1;}
    let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39));g.draw(&mut fb);
    g.tick_script_overlay(&input);count+=1;assert!(count<2000,"animation must terminate");
   }
   let tag=if indoor{"indoor"}else{"outdoor"};let expected=std::fs::read_to_string(out().join(format!("{tag}.ticks"))).unwrap().parse::<usize>().unwrap();assert_eq!(count,expected);assert_eq!(hold_ticks,c.hold_frames+1);assert_eq!(stages.into_iter().collect::<Vec<_>>(),vec![0,1,2,3,4,5]);assert!(g.script_overlay.is_none());assert!(!g.tick_script_overlay(&input));assert_eq!(g.party[1].species,"PIDGEY");
  }
 }
 #[test]fn configured_window_and_tile_origin_match_full_renderer_pixels(){
  let c=firered_data::field_animation::settings();let mut g=game("PalletTown");for indoor in [false,true]{let top=if indoor{c.indoor_top}else{c.outdoor_top};let bottom=if indoor{c.indoor_bottom}else{c.outdoor_bottom};g.show_mon=Some(ShowMonEffect{mon:999,toss:0,step:3,window:(0,top,239,bottom),scroll:-7,mon_x:320,mon_step:3,hold:0,open:true,indoor,banner:32,after:None});let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39));g.draw_show_mon(&mut fb);let tag=if indoor{"indoor"}else{"outdoor"};assert_eq!(fb.data,std::fs::read(out().join(format!("{tag}.rgba"))).unwrap());fb.save_png(&out().join(format!("{tag}-actual.png"))).unwrap();}
 }
 #[test]fn configured_toss_draws_native_pose_sequence_without_overflow(){
  let c=firered_data::field_animation::settings();let total=c.toss_frames as u32;if total==0{return;}let g=game("PalletTown");let sheet=firered_data::maps::SpriteSheet::player_field_move_for_gender(g.player_female);let mut seen=std::collections::BTreeSet::new();let cam_x=g.actor.px().round() as i32-40;let cam_y=g.actor.py().round() as i32-64;
  for elapsed in 0..total{let native_time=24*elapsed/total;let frame=if native_time<16{native_time/4}else{4};seen.insert(frame);let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39));g.draw_field_move_toss(&mut fb,cam_x,cam_y,total-elapsed);let mut expected=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39));let mut pixels=0;for y in 0..PLAYER_FRAME_H{for x in 0..PLAYER_FRAME_W{let color=sheet.pixel(frame as usize,x,y);if color.a>0{expected.set_pixel(40+x as u32,48+y as u32,color);pixels+=1;}}}assert!(pixels>20);assert_eq!(fb.data,expected.data,"elapsed {elapsed} frame {frame}");}
  if total>=24{assert_eq!(seen.len(),5);}
 }
 #[test]fn teleport_and_dig_handoff_run_only_after_animation_finishes(){for dig in [false,true]{let mut g=game("PalletTown");g.flash_active=true;let after=if dig{ShowMonAfter::Dig("CeruleanCity".into(),20,20)}else{ShowMonAfter::Teleport("CeruleanCity".into(),20,20)};g.start_show_mon(Some(after));let input=InputState::new();let mut ticks=0;while g.show_mon.is_some(){assert_eq!(g.map.name(),"PalletTown");g.tick_script_overlay(&input);ticks+=1;assert!(ticks<2000);}assert_eq!(g.map.name(),"CeruleanCity");assert!(!g.flash_active);assert!(g.script_overlay.is_none());}}
}
'''
