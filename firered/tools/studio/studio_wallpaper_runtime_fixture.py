"""Independent composition oracle for native/custom PC wallpaper planes."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from PIL import Image
import studio_assets,studio_battle_art,studio_screen_art

def expected(root,out):
 overrides={}
 for bundle in studio_assets.library(root)['tilesets']:
  for slot,ids in bundle.get('screen_layers',{}).items():
   if not slot.startswith('storage_wallpaper_') and slot!='storage_bg':continue
   _,w,h=studio_screen_art.SLOTS[slot];image=Image.new('RGBA',(w,h))
   for key in ids:image.alpha_composite(studio_battle_art.render(bundle,key))
   overrides[slot]=image
 interface=Image.frombytes('RGBA',(240,160),(root/'assets/pokemon_storage/interface_base.bin').read_bytes())
 pattern=Image.frombytes('RGBA',(32,32),(root/'assets/pokemon_storage/scroll_pattern.bin').read_bytes())
 for name in studio_screen_art.WALLPAPER_NAMES:
  slot='storage_wallpaper_'+name;wall=overrides.get(slot) or Image.frombytes('RGBA',(160,144),(root/'assets/pokemon_storage/wallpapers'/f'{name}.bin').read_bytes());(out/(slot+'.rgba')).write_bytes(wall.tobytes())
  for t in (0,1,30):
   frame=Image.new('RGBA',(240,160));k=t//2;back=k+t%2;frame.putdata([pattern.getpixel(((x+k)%32,(y-back)%32))[:3]+(255,) for y in range(160) for x in range(240)])
   if 'storage_bg' in overrides:frame.alpha_composite(overrides['storage_bg'])
   else:frame.alpha_composite(wall,(80,16));frame.alpha_composite(interface)
   (out/f'{slot}-{t}.rgba').write_bytes(frame.tobytes())
 return dict(custom_wallpapers=len([s for s in overrides if s.startswith('storage_wallpaper_')]),global_override='storage_bg' in overrides)

TEST=r'''
#[cfg(test)]mod studio_wallpaper_runtime{
 use super::*;
 #[test]fn each_box_wallpaper_reaches_actual_storage_and_saved_metadata(){
  let out=std::path::PathBuf::from(std::env::var("STUDIO_WALLPAPER_OUT").unwrap());let mut g=FireRedGame::new("PalletTown_PlayersHouse_2F").unwrap();
  for flag in ["oak_intro_seen","pika_intro_seen","starter_chosen"]{g.story_flags.push(flag.into());}
  g.player_name="RED".into();g.rival_name="BLUE".into();g.party.clear();for b in &mut g.pc_boxes{b.mons.clear();}g.pc_menu=Some(PcMenu::new(PcKind::Bedroom));g.pc_menu.as_mut().unwrap().page=1;
  for (index,name) in firered_data::wallpapers::NAMES.iter().enumerate(){
   let slot=format!("storage_wallpaper_{name}");let plane=std::fs::read(out.join(format!("{slot}.rgba"))).unwrap();assert_eq!(firered_data::wallpapers::plane(index as u8),plane);g.pc_boxes[0].wallpaper=index as u8;
   for t in [0,1,30]{
    g.pc_menu.as_mut().unwrap().storage_frame=t;g.pc_menu.as_mut().unwrap().cursor=0;let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut fb);let expected=std::fs::read(out.join(format!("{slot}-{t}.rgba"))).unwrap();let mut checked=0;
    for y in 0..160{for x in 80..240{if (16..40).contains(&y)||x<116&&(40..60).contains(&y){continue}let i=(y*240+x)*4;assert_eq!(&fb.data[i..i+4],&expected[i..i+4],"{name}/{t} ({x},{y})");checked+=1;}}assert!(checked>20000);
    if t==0{fb.save_png(&out.join(format!("box-{name}.png"))).unwrap();}
   }
  }
  // The actual outer-grid key switches the active box; each retains its metadata.
  g.pc_boxes[0].wallpaper=6;g.pc_boxes[1].wallpaper=11;g.pc_boxes[1].name="SKY BOX".into();g.pc_box_cursor=0;g.pc_menu.as_mut().unwrap().cursor=5;
  init_keys();let mut input=InputState::new();input.begin_frame();input.press(GbButton::Right);g.update(&input);assert_eq!(g.pc_box_cursor,1);assert_eq!(g.pc_boxes[0].wallpaper,6);assert_eq!(g.pc_boxes[1].wallpaper,11);
  let save=out.join("owned-box-save.json");g.save_to_file(&save).unwrap();let restored=FireRedGame::load_from_file(&save).unwrap();assert_eq!(restored.pc_boxes[0].wallpaper,6);assert_eq!(restored.pc_boxes[1].wallpaper,11);assert_eq!(restored.pc_boxes[1].name,"SKY BOX");
 }
}
'''
