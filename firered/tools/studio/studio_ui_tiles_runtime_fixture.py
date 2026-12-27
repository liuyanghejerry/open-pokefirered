"""Compile unchanged AI plans and compare real UI background renderers."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_assets,studio_ui_tiles
def expected(studio,output):
 seen=set()
 for b in studio_assets.library(studio.ROOT)['tilesets']:
  for slot,ids in b.get('ui_tile_banks',{}).items():
   if slot not in ('party','summary'):continue
   seen.add(slot);tiles={t['id']:t['pixels'] for t in b['tiles']}
   raw=bytes(p for id in ids for p in tiles[id])
   palettes=[b['palette'],*b['extra_palettes']]
   colors=[bytes.fromhex(c[1:])+b'\xff' for p in palettes for c in p]
   (output/(slot+'-tiles.bin')).write_bytes(raw)
   (output/(slot+'-pal.bin')).write_bytes(b''.join(colors))
   directory=studio_ui_tiles.SLOTS[slot][0]
   maps=['bg_map'] if slot=='party' else ['page_info_map','page_skills_map','page_moves_map','page_moves_info_map']
   for name in maps:
    mapping=(studio.ROOT/'assets'/directory/(name+'.bin')).read_bytes()
    override=b.get('ui_tilemaps',{}).get(slot,{}).get(name)
    if override is not None:mapping=b''.join(e.to_bytes(2,'little') for e in override)
    image=bytearray(bytes([19,29,39,255])*240*160)
    for y in range(160):
     for x in range(240):
      at=((y//8)*32+x//8)*2;e=int.from_bytes(mapping[at:at+2],'little')
      sx=7-x%8 if e&1024 else x%8;sy=7-y%8 if e&2048 else y%8
      nib=raw[(e&1023)*64+sy*8+sx]
      if slot=='summary' and nib==0:continue
      c=colors[(e>>12)*16+nib];dst=(y*240+x)*4;image[dst:dst+4]=c
    (output/(slot+'-'+name+'.rgba')).write_bytes(image)
 assert seen=={'party','summary'}
COMMON=r'''
 fn out()->std::path::PathBuf{std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap())}
 fn read(name:&str)->Vec<u8>{std::fs::read(out().join(name)).unwrap()}
 fn frame()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39))}
 fn compare(fb:&FrameBuffer,name:&str){
  let wanted=read(name);
  if let Some(i)=fb.data.iter().zip(&wanted).position(|(a,b)|a!=b){panic!("{name} pixel {},{} channel {}: {} != {}",i/4%240,i/4/240,i%4,fb.data[i],wanted[i]);}
 }
'''
PARTY=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_ui_tiles_party {
 use super::*;
'''+COMMON+r'''
 #[test] fn saved_party_bank_draws_native_background(){
  assert_eq!(pm::bg_tiles(),read("party-tiles.bin"));
  assert_eq!(pm::bg_pal(),read("party-pal.bin"));
  let mut fb=frame();draw_background(&mut fb);compare(&fb,"party-bg_map.rgba");
  fb.save_png(&out().join("party-background.png")).unwrap();
  let dex=firered_data::Pokedex::shared();let mon=Mon::new(dex,"BULBASAUR",12,&["TACKLE"]);
  let refs=vec![&mon];
  let screen=PartyScreen{party:&refs,slot_id:Some(0),age:0,on_field:&[],message:"Choose a POKéMON.",action_menu:None,move_window:None,field_move_desc:None};
  draw(&mut fb,pm::Layout::Single,&screen);fb.save_png(&out().join("party-screen.png")).unwrap();
 }
}
'''
SUMMARY=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_ui_tiles_summary {
 use super::*;
'''+COMMON+r'''
 #[test] fn saved_summary_bank_draws_all_native_maps(){
  assert_eq!(sm::bg_tiles(),read("summary-tiles.bin"));assert_eq!(sm::bg_pal(),read("summary-pal.bin"));
  for (name,map) in [("page_info_map",sm::page_info_map()),("page_skills_map",sm::page_skills_map()),("page_moves_map",sm::page_moves_map()),("page_moves_info_map",sm::page_moves_info_map())]{
   let mut fb=frame();blit_map(&mut fb,map);compare(&fb,&format!("summary-{name}.rgba"));
   fb.save_png(&out().join(format!("{name}.png"))).unwrap();
  }
 }
}
'''
