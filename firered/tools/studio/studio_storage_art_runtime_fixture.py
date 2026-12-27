"""Independent storage layer composition, including erased waveform pixels."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from PIL import Image
import studio_assets,studio_battle_art
SCREENS={'storage_bg':(240,160),'storage_pattern':(32,32),'storage_panel':(64,16)}
ICONS={'storage_waveform':(16,8,7),'storage_markings':(32,8,16),'storage_cursor':(32,32,4),'storage_shadow':(16,16,1)}
TIMES=(0,1,2,8,16,30)
def expected(studio,output):
 images={}
 for b in studio_assets.library(studio.ROOT)['tilesets']:
  for slot,ids in b.get('screen_layers',{}).items():
   if slot not in SCREENS:continue
   image=Image.new('RGBA',SCREENS[slot])
   for key in ids:image.alpha_composite(studio_battle_art.render(b,key))
   images[slot]=image;(output/(slot+'.rgba')).write_bytes(image.tobytes())
  for slot,key in b.get('ui_icons',{}).items():
   if slot not in ICONS:continue
   s=next(s for s in b['sprites'] if s['id']==key);w,h,n=ICONS[slot];pal=[bytes.fromhex(c[1:])+bytes([255 if i else 0]) for i,c in enumerate(b['palette'])]
   frames=[Image.frombytes('RGBA',(w,h),b''.join(pal[i] for i in pixels)) for pixels in s['frames']];images[slot]=frames
   (output/(slot+'.rgba')).write_bytes(b''.join(frame.tobytes() for frame in frames))
 assert set(images)==set(SCREENS)|set(ICONS),set(images)
 for t in TIMES:
  k=t//2;back=k+t%2;pattern=images['storage_pattern'];frame=Image.new('RGBA',(240,160))
  for y in range(160):
   for x in range(240):frame.putpixel((x,y),pattern.getpixel(((x+k)%32,(y-back)%32))[:3]+(255,))
  frame.alpha_composite(images['storage_bg'])
  for active in (False,True):
   img=frame.copy()
   if active:img.alpha_composite(images['storage_panel'],(8,0))
   pose=t//8%3;wave=(1,2,3)[pose] if active else 0;right=(5,2,6)[pose] if active else 4
   img.alpha_composite(images['storage_waveform'][wave],(0,5));img.alpha_composite(images['storage_waveform'][right],(63,5))
   if active:img.alpha_composite(images['storage_markings'][0],(24,146))
   img.alpha_composite(images['storage_shadow'][0],(92,44));img.alpha_composite(images['storage_cursor'][t//30%2],(84,16))
   (output/(('active' if active else 'empty')+f'-{t}.rgba')).write_bytes(img.tobytes())
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_storage_art {
 use super::*;
 fn output()->std::path::PathBuf{std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap())}
 fn raw(name:&str)->Vec<u8>{std::fs::read(output().join(format!("{name}.rgba"))).unwrap()}
 #[test] fn saved_storage_art_resources_reach_native_getters(){
  assert_eq!(firered_data::battle_bg::pokemon_storage_background(),raw("storage_bg"));
  assert_eq!(firered_data::battle_bg::pokemon_storage_scroll_pattern(),raw("storage_pattern"));
  assert_eq!(firered_data::battle_bg::pokemon_storage_display_panel(),raw("storage_panel"));
  for (name,w,h,n,get) in [
   ("storage_waveform",16,8,7,firered_data::battle_bg::pokemon_storage_waveform as fn(usize)->&'static [u8]),
   ("storage_cursor",32,32,4,firered_data::battle_bg::pokemon_storage_cursor as fn(usize)->&'static [u8])]{
    let data=raw(name);for frame in 0..n{assert_eq!(get(frame),&data[frame*w*h*4..(frame+1)*w*h*4]);}
  }
  let marks=raw("storage_markings");for frame in 0..16 {assert_eq!(firered_data::battle_bg::mon_markings(frame as u8),&marks[frame*32*8*4..(frame+1)*32*8*4]);}
  assert_eq!(firered_data::battle_bg::pokemon_storage_cursor_shadow(),raw("storage_shadow"));
 }
 #[test] fn storage_screen_uses_saved_layers_and_transparency_at_all_wave_phases(){
  let mut g=FireRedGame::new("PalletTown_PlayersHouse_2F").unwrap();
  for flag in ["oak_intro_seen","pika_intro_seen","starter_chosen"]{g.story_flags.push(flag.into());}
  g.player_name="RED".into();g.rival_name="BLUE".into();g.party.clear();g.pc_menu=Some(PcMenu::new(PcKind::Bedroom));g.pc_menu.as_mut().unwrap().page=1;
  for active in [false,true]{
   g.pc_boxes[0].mons=if active{vec![firered_data::Mon::new(&g.pokedex,"CHARMANDER",5,&["SCRATCH"])]}else{vec![]};
   for t in [0u32,1,2,8,16,30]{
    g.pc_menu.as_mut().unwrap().storage_frame=t;g.pc_menu.as_mut().unwrap().cursor=0;
    let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut fb);
    let name=if active{"active"}else{"empty"};let expected=raw(&format!("{name}-{t}"));
    // The complete top-left plane includes both waveform sprites and the
    // display-mon panel. Empty frames also expose the moving background.
    for y in 0..16{for x in 0..80{let o=(y*240+x)*4;assert_eq!(&fb.data[o..o+4],&expected[o..o+4],"{name}/{t} ({x},{y})");}}
    if !active {for y in 16..60{for x in 84..116{let o=(y*240+x)*4;assert_eq!(&fb.data[o..o+4],&expected[o..o+4],"cursor/shadow {t} ({x},{y})");}}}
    else {let marks=raw("storage_markings");for y in 0..8{for x in 0..32{let m=(y*32+x)*4;if marks[m+3]!=0{let o=((146+y)*240+24+x)*4;assert_eq!(&fb.data[o..o+4],&marks[m..m+4]);}}}}
    if t==0{fb.save_png(&output().join(format!("storage-{name}.png"))).unwrap();}
   }
  }
 }
}
'''
