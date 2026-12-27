"""Saved field-effect expectations retain indices separately from RGB."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_assets, studio_ui_art
from PIL import Image

def expected(studio, output):
    found = {}
    for bundle in studio_assets.library(studio.ROOT)['tilesets']:
        for slot, key in bundle.get('ui_icons', {}).items():
            if not slot.startswith('field_'):
                continue
            sprite = next(s for s in bundle['sprites'] if s['id'] == key)
            indices = bytes(i for frame in sprite['frames'] for i in frame)
            palette = b''.join(bytes.fromhex(c[1:]) for c in bundle['palette'])
            rgba = b''.join(palette[i*3:i*3+3]+bytes([255 if i else 0]) for i in indices)
            (output/(slot+'.rgba')).write_bytes(rgba)
            (output/(slot+'.indices')).write_bytes(indices)
            (output/(slot+'.pal')).write_bytes(palette)
            if slot in studio_ui_art.FIELDS:
                (output/(slot+'.packed')).write_bytes(bytes((indices[i]<<4)|indices[i+1] for i in range(0,len(indices),2)))
            found[slot] = (indices,palette)
    assert set(found) == set(studio_ui_art.FIELDS)|{'field_emotes'}
    for indoor in (False,True):
        slot='field_streaks_'+('indoors' if indoor else 'outdoors')
        filename=studio_ui_art.FIELDS[slot][0].replace('.bin','_map.bin')
        data=(studio.ROOT/'assets/field_effects'/filename).read_bytes()
        entries=[int.from_bytes(data[i:i+2],'little') for i in range(0,len(data),2)]
        indices,palette=found[slot]
        for scroll in (0,16):
            image=Image.new('RGBA',(240,160),(19,29,39,255));top=40 if indoor else 80
            for y in range(top,top+80):
                for x in range(240):
                    sx=(x+scroll)%256;entry=entries[(y//8-top//8)*32+sx//8];tile=entry&1023
                    fx=7-sx%8 if entry&1024 else sx%8;fy=7-y%8 if entry&2048 else y%8
                    ink=indices[tile*64+fy*8+fx]
                    color=tuple(palette[ink*3:ink*3+3]) if ink else (0,0,0)
                    image.putpixel((x,y),(*color,255))
            (output/(slot+f'-{scroll}.rgba')).write_bytes(image.tobytes())

TEST = r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_field_art {
 use super::*;
 fn out()->std::path::PathBuf{std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into()}
 fn raw(slot:&str,ext:&str)->Vec<u8>{std::fs::read(out().join(format!("{slot}.{ext}"))).unwrap()}
 fn canvas()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39))}
 fn overlay(fb:&FrameBuffer,baseline:&FrameBuffer,slot:&str,frame:usize,w:usize,h:usize,x:usize,y:usize,heal:Option<PokeHeal>){
  let indices=raw(slot,"indices");let palette=raw(slot,"pal");
  for gy in 0..h{for gx in 0..w{let ink=indices[frame*w*h+gy*w+gx]as usize;let dst=((y+gy)*240+x+gx)*4;
   let mut expected=baseline.data[dst..dst+4].to_vec();
   if ink>0 {expected[..3].copy_from_slice(&palette[ink*3..ink*3+3]);expected[3]=255;
    if let Some(phase)=heal.and_then(|h|h.glow_phase(ink as u8)) {let frac=PokeHeal::GLOW_PHASES[phase as usize] as i32;
     for c in &mut expected[..3]{let v=(*c as i32)>>3;let v=v+((31-v)*frac>>4);*c=((v<<3)|(v>>2))as u8;}
    }
   }
   assert_eq!(&fb.data[dst..dst+4],expected,"{slot} frame {frame} at {gx},{gy}");
  }}
 }
 #[test] fn saved_indices_palettes_and_emote_frames_reach_getters(){
  use firered_data::field_art as a;
  for (slot,art) in [("field_grass",a::grass()),("field_dust",a::dust()),("field_heal_ball",a::heal_ball()),("field_heal_monitor",a::heal_monitor()),("field_hof_monitor",a::hof_monitor()),("field_streaks_outdoors",a::streaks(false)),("field_streaks_indoors",a::streaks(true))]{
   assert_eq!(art.pixels,raw(slot,"packed"),"{slot}");assert_eq!(art.palette.as_flattened(),raw(slot,"pal"),"{slot}");
  }
  let rgba=raw("field_emotes","rgba");let sheet=firered_data::emotes::EmoteSheet::shared();
  for f in 0..15{assert_eq!(sheet.frame(f).unwrap(),&rgba[f*1024..(f+1)*1024]);}
  assert!(sheet.frame(15).is_none());
 }
 #[test] fn grass_and_dust_draw_every_saved_frame_with_transparency(){
  let mut g=FireRedGame::new("PalletTown").unwrap();let baseline=canvas();
  for f in 0..5 {let rustle=GrassRustle{tx:5,ty:5,frame:if f==0{40}else{(f-1)*10},flag:false,spawn:false,owner:RustleOwner::Player,owner_cur:(5,5),owner_prev:(5,4)};
   let mut fb=canvas();g.draw_rustle(&mut fb,&rustle,0,0);overlay(&fb,&baseline,"field_grass",f as usize,16,16,80,80,None);
   fb.save_png(&out().join(format!("grass-{f}.png"))).unwrap();
  }
  for f in 0..3 {g.dust=Some(DustPuff{tx:5,ty:5,frame:f*8});let mut fb=canvas();g.draw_dust(&mut fb,0,0);overlay(&fb,&baseline,"field_dust",f as usize,16,8,88,92,None);fb.save_png(&out().join(format!("dust-{f}.png"))).unwrap();}
 }
 #[test] fn healing_monitors_and_indexed_glow_use_saved_art_in_game_draw(){
  let mut g=FireRedGame::new("ViridianCity_PokemonCenter_1F").unwrap();let mut baseline=canvas();g.draw(&mut baseline);
  for kind in [HealEffect::Pokecenter,HealEffect::HallOfFame]{let mut seen=[false;4];let mut glow_seen=0;
   for frame in 0..220 {let h=PokeHeal{frame,placed:1,total:1,kind};let monitor=h.monitor_art();
    let needs_monitor=monitor.is_some_and(|f|!seen[f]);let needs_glow=kind==HealEffect::Pokecenter&&[0,33,41,49,57,65,161].contains(&frame);
    if !needs_monitor&&!needs_glow{continue}g.poke_heal=Some(h);let mut fb=canvas();g.draw(&mut fb);
    if h.balls_visible(){let (bx,by)=h.ball_origin();overlay(&fb,&baseline,"field_heal_ball",0,8,8,(bx-4)as usize,(by-4)as usize,Some(h));glow_seen+=1;}
    if let Some(f)=monitor{let (slot,w,h,x,y)=if kind==HealEffect::Pokecenter{("field_heal_monitor",32,16,112,16)}else{("field_hof_monitor",16,16,112,17)};
     overlay(&fb,&baseline,slot,f,w,h,x,y,None);seen[f]=true;fb.save_png(&out().join(format!("{slot}-{f}.png"))).unwrap();}
   }assert!(seen.into_iter().all(|v|v),"all four monitor pictures");assert!(glow_seen>0);
  }
 }
 #[test] fn field_move_patterns_keep_native_tile_order_and_scroll(){
  let mut g=FireRedGame::new("PalletTown").unwrap();
  for indoor in [false,true]{for scroll in [0,16]{let top=if indoor{40}else{80};g.show_mon=Some(ShowMonEffect{mon:999,toss:0,step:2,window:(0,top,239,top+79),scroll,mon_x:320,mon_step:3,hold:0,open:true,indoor,banner:15,after:None});
   let mut fb=canvas();g.draw_show_mon(&mut fb);let name=format!("field_streaks_{}-{scroll}",if indoor{"indoors"}else{"outdoors"});assert_eq!(fb.data,raw(&name,"rgba"));fb.save_png(&out().join(format!("{name}.png"))).unwrap();
  }}
 }
 #[test] fn every_emote_uses_saved_frames_over_player(){
  let mut g=FireRedGame::new("PalletTown").unwrap();let mut baseline=canvas();g.draw(&mut baseline);
  let x=(g.actor.px()as i32-g.camera.position.x.round()as i32)as usize;
  let y=(g.actor.py()as i32-g.camera.position.y.round()as i32-16)as usize;
  for id in 0..5 {let emote=firered_data::emotes::Emote::from_effect(id).unwrap();for t in [0,4,8]{g.npc_emote=Some((None,emote,t));let mut fb=canvas();g.draw(&mut fb);overlay(&fb,&baseline,"field_emotes",emote.frame_at(t),16,16,x,y,None);if t==8{fb.save_png(&out().join(format!("emote-{id}.png"))).unwrap();}}}
 }
}
'''
