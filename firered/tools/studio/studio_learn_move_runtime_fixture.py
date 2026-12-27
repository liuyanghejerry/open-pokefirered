"""Compare saved move-relearner resources through the actual drawing functions."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_assets

def expected(studio,out):
 banks={}
 for b in studio_assets.library(studio.ROOT)['tilesets']:
  for slot,ids in b.get('ui_tile_banks',{}).items():
   if slot not in ('learn_move','learn_move_sprites','menu_info'):continue
   tiles={t['id']:t['pixels'] for t in b['tiles']};raw=bytes(p for id in ids for p in tiles[id])
   colors=[bytes.fromhex(c[1:])+b'\xff' for p in [b['palette'],*b['extra_palettes']] for c in p]
   banks[slot]=(raw,colors,b)
   (out/(slot+'-tiles.bin')).write_bytes(raw);(out/(slot+'-pal.bin')).write_bytes(b''.join(colors))
 assert set(banks)=={'learn_move','learn_move_sprites','menu_info'}
 def canvas():return bytearray(bytes([19,29,39,255])*240*160)
 raw,colors,b=banks['learn_move'];mapping=(studio.ROOT/'assets/learn_move/bg_map.bin').read_bytes()
 entries=b.get('ui_tilemaps',{}).get('learn_move',{}).get('bg_map')
 if entries is not None:mapping=b''.join(e.to_bytes(2,'little') for e in entries)
 image=canvas()
 for y in range(160):
  for x in range(240):
   at=(y//8*32+x//8)*2;e=int.from_bytes(mapping[at:at+2],'little');sx=7-x%8 if e&1024 else x%8;sy=7-y%8 if e&2048 else y%8
   image[(y*240+x)*4:(y*240+x)*4+4]=colors[raw[(e&1023)*64+sy*8+sx]]
 (out/'learn-bg.rgba').write_bytes(image)
 for bank in range(2):
  raw,colors,_=banks['menu_info'];image=canvas()
  for y in range(128):
   for x in range(128):
    ink=raw[(y//8*16+x//8)*64+y%8*8+x%8]
    if ink:image[(y*240+x)*4:(y*240+x)*4+4]=colors[bank*16+ink]
  (out/f'learn-chips-{bank}.rgba').write_bytes(image)
 raw,colors,_=banks['learn_move_sprites']
 for up in (False,True):
  image=canvas();first=6 if up else 4
  for y in range(8):
   for x in range(16):
    ink=raw[(first+x//8)*64+y*8+x%8]
    if ink:image[((y+20)*240+x+20)*4:((y+20)*240+x+20)*4+4]=colors[ink]
  (out/f'learn-arrow-{int(up)}.rgba').write_bytes(image)
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_learn_art {
 use super::*;
 fn out()->std::path::PathBuf{std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap())}
 fn frame()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39))}
 fn read(name:&str)->Vec<u8>{std::fs::read(out().join(name)).unwrap()}
 fn compare(fb:&FrameBuffer,name:&str){let expected=read(name);assert_eq!(fb.data.len(),expected.len());if let Some(i)=fb.data.iter().zip(expected).position(|(a,b)|*a!=b){panic!("{name}: differing pixel {},{}",i/4%240,i/4/240)}}
 #[test] fn authored_background_arrows_and_chips_reach_renderer(){
  use firered_data::learn_move as art;
  assert_eq!(art::tiles(),read("learn_move-tiles.bin"));assert_eq!(art::palette(),read("learn_move-pal.bin"));
  assert_eq!(art::sprite_tiles(),read("learn_move_sprites-tiles.bin"));assert_eq!(art::sprite_palette(),read("learn_move_sprites-pal.bin"));
  assert_eq!(art::menu_info::tiles(),read("menu_info-tiles.bin"));assert_eq!([art::menu_info::pal1(),art::menu_info::pal2()].concat(),read("menu_info-pal.bin"));
  let mut fb=frame();draw_background(&mut fb);compare(&fb,"learn-bg.rgba");fb.save_png(&out().join("background.png")).unwrap();
  for (bank,pal) in [art::menu_info::pal1(),art::menu_info::pal2()].into_iter().enumerate(){
   let mut fb=frame();blit_chip(&mut fb,art::menu_info::tiles(),pal,0,128,128,0,0);compare(&fb,&format!("learn-chips-{bank}.rgba"));
  }
  for up in [false,true]{let mut fb=frame();blit_indicator(&mut fb,up,20,20);compare(&fb,&format!("learn-arrow-{}.rgba",up as u8));}
  let rows=["TACKLE","GROWL","TAIL WHIP","QUICK ATTACK","BITE","SWIFT","AGILITY","THUNDER"].map(str::to_string);
  let screen=LearnMoveScreen{rows:&rows,cursor:0,move_name:Some("TACKLE"),type_id:0,power:40,accuracy:100,pp:35,description:"A physical attack.",message:"Which move should be remembered?",phase:0,choice:None};
  let mut fb=frame();draw(&mut fb,&screen);fb.save_png(&out().join("learn-screen.png")).unwrap();
 }
}
'''
