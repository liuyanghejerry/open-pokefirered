"""Independently decode saved card banks; verify actual runtime resources and visible border."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_assets

def expected(studio,output):
 seen=set()
 for b in studio_assets.library(studio.ROOT)['tilesets']:
  for slot,ids in b.get('ui_tile_banks',{}).items():
   if not slot.startswith('trainer_card_'):continue
   seen.add(slot);tiles={t['id']:t['pixels'] for t in b['tiles']}
   raw=bytes(p for id in ids for p in tiles[id]);packed=bytes(raw[i]*16+raw[i+1] for i in range(0,len(raw),2))
   (output/(slot+'-packed.bin')).write_bytes(packed)
   colors=[bytes.fromhex(c[1:]) for pal in [b['palette'],*b['extra_palettes']] for c in pal]
   maps={}
   for name in ('bg','front'):
    data=(studio.ROOT/'assets/trainer_card'/f'{name}.bin').read_bytes()
    entries=b.get('ui_tilemaps',{}).get(slot,{}).get(name)
    if entries is not None:data=b''.join(e.to_bytes(2,'little') for e in entries)
    (output/(slot+'-'+name+'.bin')).write_bytes(data);maps[name]=data
   for female in (False,True):
    palette=list(colors)
    if female:palette[16:32]=colors[80:96]
    key=slot+('-female' if female else '-male')
    (output/(key+'-pal.bin')).write_bytes(b''.join(palette))
    image=bytearray(bytes([19,29,39,255])*240*160)
    for mapping in maps.values():
     for y in range(160):
      for x in range(240):
       at=((y//8)*30+x//8)*2;e=int.from_bytes(mapping[at:at+2],'little')
       sx=7-x%8 if e&1024 else x%8;sy=7-y%8 if e&2048 else y%8
       ink=raw[(e&1023)*64+sy*8+sx]
       if ink:image[(y*240+x)*4:(y*240+x)*4+4]=palette[(e>>12)*16+ink]+b'\xff'
    (output/(key+'.rgba')).write_bytes(image)
 assert seen=={f'trainer_card_{i}' for i in range(5)}
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_card {
 use super::*;
 #[test] fn authored_card_resources_and_rendered_border_match_saved_data(){
  use firered_data::trainer_card as card;
  let out=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  for stars in 0..5{
   let slot=format!("trainer_card_{stars}");let read=|suffix:&str|std::fs::read(out.join(format!("{slot}{suffix}"))).unwrap();
   let packed=read("-packed.bin");assert_eq!(card::tiles(stars),&packed[..6144]);assert_eq!(card::badges(stars),&packed[6144..]);
   assert_eq!(card::front(stars),read("-front.bin"));assert_eq!(card::background(stars),read("-bg.bin"));
   for female in [false,true]{
    let gender=if female{"female"}else{"male"};let prefix=format!("-{gender}");
    let palette=card::palette(stars,female).into_iter().flatten().collect::<Vec<_>>();assert_eq!(palette,read(&format!("{prefix}-pal.bin")));
    let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39));
    let badges=["BROCK","MISTY","LT_SURGE","ERIKA","KOGA","SABRINA","BLAINE","GIOVANNI"].map(str::to_string);
    draw_trainer_card(&mut fb,"STUDIO",12345,3000,12,34,100,true,female,stars,&badges,0);
    let palette=card::palette(stars,female);
    let mut checked=0;
    for (tile,bank,x0,y0) in (0..8).flat_map(|i|(0..2).flat_map(move |dy|(0..2).map(move |dx|(192+2*i+dx+16*dy,3,32+24*i+8*dx,128+8*dy))))
      .chain((0..stars).map(|i|(143,4,120+8*i,56))){
      for y in 0..8{for x in 0..8{let byte=packed[tile*32+y*4+x/2];let ink=if x%2==0{byte>>4}else{byte&15};if ink==0{continue}
       let c=palette[bank*16+ink as usize];assert_eq!(fb.get_pixel((x0+x) as u32,(y0+y) as u32),Some(Rgba::rgb(c[0],c[1],c[2])),"badge/star pixel");checked+=1;
      }}
    }
    assert!(checked>100,"badges must have visible pixels");
    let expected=read(&format!("{prefix}.rgba"));
    // The upper eight rows carry both authored background layers, without text/portrait overlays.
    assert_eq!(&fb.data[..240*8*4],&expected[..240*8*4],"{slot} {gender} border differs");
    fb.save_png(&out.join(format!("{slot}{prefix}.png"))).unwrap();
   }
  }
 }
}
'''
