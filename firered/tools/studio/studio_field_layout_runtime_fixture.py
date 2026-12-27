"""Independent serialized-resource oracle for the real show-mon renderer."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from pathlib import Path
import json
from PIL import Image
SLOTS={'field_streaks_outdoors':('field_move_streaks',16),'field_streaks_indoors':('field_move_streaks_indoors',4)}
SCROLLS=(0,7,16,255,256,-1)
def expected(root,out):
 bundles=json.loads((root/'assets/editor/tilesets.json').read_text())['tilesets'];details={}
 for slot,(name,count) in SLOTS.items():
  bank=next((b for b in bundles if slot in b.get('ui_tile_banks',{})),None);legacy=next((b for b in bundles if slot in b.get('ui_icons',{})),None)
  raw=(root/'assets/field_effects'/(name+'.bin')).read_bytes();indices=bytes(n for byte in raw for n in (byte>>4,byte&15));palette=(root/'assets/field_effects'/(name+'.pal')).read_bytes();raw_map=(root/'assets/field_effects'/(name+'_map.bin')).read_bytes();entries=[int.from_bytes(raw_map[i:i+2],'little') for i in range(0,len(raw_map),2)]
  if bank:
   byid={t['id']:t for t in bank['tiles']};indices=bytes(p for id in bank['ui_tile_banks'][slot] for p in byid[id]['pixels']);palette=b''.join(bytes.fromhex(c[1:]) for c in bank['palette']);entries=bank.get('ui_tilemaps',{}).get(slot,{}).get('banner',entries)
  elif legacy:
   sprite=next(s for s in legacy['sprites'] if s['id']==legacy['ui_icons'][slot]);indices=bytes(p for f in sprite['frames'] for p in f);palette=b''.join(bytes.fromhex(c[1:]) for c in legacy['palette'])
  assert len(indices)==count*64 and len(palette)==48 and len(entries)==320
  (out/(slot+'.packed')).write_bytes(bytes((indices[i]<<4)|indices[i+1] for i in range(0,len(indices),2)));(out/(slot+'.pal')).write_bytes(palette);(out/(slot+'.map')).write_bytes(b''.join(e.to_bytes(2,'little') for e in entries))
  flip_diff=0;transparent=0
  for scroll in SCROLLS:
   im=Image.new('RGBA',(240,160),(19,29,39,255));top=40 if slot.endswith('indoors') else 80
   for y in range(top,top+80):
    for x in range(240):
     sx=(x+scroll)%256;e=entries[(y-top)//8*32+sx//8];fx=sx%8;fy=y%8;tx=7-fx if e&1024 else fx;ty=7-fy if e&2048 else fy;ink=indices[(e&1023)*64+ty*8+tx];plain=indices[(e&1023)*64+fy*8+fx];flip_diff+=ink!=plain;transparent+=ink==0;color=tuple(palette[ink*3:ink*3+3]) if ink else (0,0,0);im.putpixel((x,y),(*color,255))
   (out/(slot+f'-{scroll}.rgba')).write_bytes(im.tobytes())
  if bank and 0 in entries:assert transparent>0
  if any(e&3072 for e in entries):assert flip_diff>0
  details[slot]=dict(bound_bank=bool(bank),legacy_present=bool(legacy),flipped_pixels_differ=flip_diff,transparent_pixels=transparent)
 return dict(oracles=details)
TEST=r'''
#[cfg(test)]mod studio_field_layout_runtime {
 use super::*;
 fn out()->std::path::PathBuf{std::env::var("STUDIO_FIELD_LAYOUT_OUT").unwrap().into()}
 fn read(name:&str)->Vec<u8>{std::fs::read(out().join(name)).unwrap()}
 #[test]fn saved_bank_or_legacy_fallback_matches_indices_palette_and_layout(){for indoor in [false,true]{let slot=if indoor{"field_streaks_indoors"}else{"field_streaks_outdoors"};let art=firered_data::field_art::streaks(indoor);assert_eq!(art.pixels,read(&format!("{slot}.packed")));let colors:Vec<_>=art.palette.iter().flatten().copied().collect();assert_eq!(colors,read(&format!("{slot}.pal")));assert_eq!(firered_data::field_art::streaks_map(indoor),read(&format!("{slot}.map")));}}
 #[test]fn actual_show_mon_frames_match_flips_transparency_window_and_wrapped_scroll(){let mut game=FireRedGame::new("PalletTown").unwrap();for indoor in [false,true]{for scroll in [0,7,16,255,256,-1]{let slot=if indoor{"field_streaks_indoors"}else{"field_streaks_outdoors"};let top=if indoor{40}else{80};game.show_mon=Some(ShowMonEffect{mon:999,toss:0,step:2,window:(0,top,239,top+79),scroll,mon_x:320,mon_step:3,hold:0,open:true,indoor,banner:15,after:None});let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39));game.draw_show_mon(&mut fb);assert_eq!(fb.data,read(&format!("{slot}-{scroll}.rgba")),"indoor{indoor} scroll{scroll}");fb.save_png(&out().join(format!("{slot}-{scroll}.png"))).unwrap();}}}
}
'''
