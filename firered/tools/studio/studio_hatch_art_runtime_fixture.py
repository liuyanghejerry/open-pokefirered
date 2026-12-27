"""Independent saved egg frames and a full 64-column trade/hatch backdrop."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_assets

def expected(studio,output):
    found=set()
    for b in studio_assets.library(studio.ROOT)['tilesets']:
        for slot,key in b.get('ui_icons',{}).items():
            if slot not in ('hatch_egg','hatch_shards'):continue
            s=next(s for s in b['sprites'] if s['id']==key);w,h=s['width'],s['height']
            colors=[bytes.fromhex(c[1:])+bytes([255 if i else 0]) for i,c in enumerate(b['palette'])]
            rgba=b''.join(colors[i] for f in s['frames'] for i in f)
            native=bytes(f[(ty*8+y)*w+tx*8+x] for f in s['frames'] for ty in range(h//8) for tx in range(w//8) for y in range(8) for x in range(8))
            (output/(slot+'.rgba')).write_bytes(rgba);(output/(slot+'.indices')).write_bytes(native)
            (output/(slot+'.pal')).write_bytes(b''.join(bytes.fromhex(c[1:]) for c in b['palette']));found.add(slot)
        if 'hatch_trade' in b.get('ui_tile_banks',{}):
            ids=b['ui_tile_banks']['hatch_trade'];tiles={t['id']:t['pixels'] for t in b['tiles']};palettes=[[bytes.fromhex(c[1:])+b'\xff' for c in p] for p in [b['palette'],*b['extra_palettes']]]
            entries=b.get('ui_tilemaps',{}).get('hatch_trade',{}).get('shadow',b['source_resource']['ui_layouts']['shadow'])
            (output/'hatch_trade.indices').write_bytes(bytes(i for key in ids for i in tiles[key]))
            (output/'hatch_trade.pal').write_bytes(b''.join(c for bank in palettes for c in bank))
            (output/'hatch_trade.map').write_bytes(b''.join(e.to_bytes(2,'little') for e in entries))
            data=bytearray()
            for y in range(256):
                for x in range(512):
                    e=entries[y//8*64+x//8];sx=7-x%8 if e&1024 else x%8;sy=7-y%8 if e&2048 else y%8
                    data+=palettes[e>>12][tiles[ids[e&1023]][sy*8+sx]]
            (output/'hatch_trade.rgba').write_bytes(data);found.add('hatch_trade')
    assert found=={'hatch_egg','hatch_shards','hatch_trade'},found

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_hatch_art {
 use super::*;
 fn out()->std::path::PathBuf{std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into()}
 fn raw(slot:&str,ext:&str)->Vec<u8>{std::fs::read(out().join(format!("{slot}.{ext}"))).unwrap()}
 fn canvas()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39))}
 fn scene(g:&mut FireRedGame){g.start_egg_hatch(0);let s=g.egg_hatch.as_mut().unwrap();s.fade=0;s.egg.cb=5;s.phase=2;}
 #[test] fn saved_native_indices_palette_roles_and_full_map_are_consumed(){
  use firered_data::hatch as a;
  for (slot,count,stride,get) in [("hatch_egg",4,1024,a::egg_frame as fn(usize)->&'static[u8]),("hatch_shards",4,64,a::shard_tile)]{
   let native=raw(slot,"indices");for f in 0..count{assert_eq!(get(f),&native[f*stride..(f+1)*stride]);}
  }
  for (slot,get) in [("hatch_egg",a::egg_colour as fn(usize)->[u8;3]),("hatch_shards",a::shard_colour)]{let p=raw(slot,"pal");for i in 0..16{assert_eq!(get(i),p[i*3..i*3+3]);}}
  let tiles=raw("hatch_trade","indices");for t in 0..160{assert_eq!(a::trade_tile(t).unwrap(),&tiles[t*64..(t+1)*64]);}assert!(a::trade_tile(160).is_none());
  let map=raw("hatch_trade","map");for y in 0..32{for x in 0..64{let o=(y*64+x)*2;assert_eq!(a::trade_map_entry(x,y),u16::from_le_bytes([map[o],map[o+1]]));}}
  let pal=raw("hatch_trade","pal");for b in 0..4{for i in 0..16{let o=(b*16+i)*4;assert_eq!(a::backdrop_colour(b,i),pal[o..o+3]);}}
 }
 #[test] fn both_scene_renderers_use_authored_background_and_all_flip_axes(){
  let mut g=FireRedGame::new("PalletTown").unwrap();g.party.clear();scene(&mut g);
  let expected=raw("hatch_trade","rgba");let frame=firered_data::battle_bg::textbox_frame();
  for trade in [false,true]{let mut fb=canvas();if trade{g.draw_trade_scene(&mut fb,65535,999,0)}else{g.draw_egg_hatch(&mut fb,g.egg_hatch.as_ref().unwrap())}
   let mut count=0;for y in 0..112{for x in 0..240{let dst=(y*240+x)*4;if frame[dst+3]>0{continue}let src=(y*512+x)*4;assert_eq!(&fb.data[dst..dst+4],&expected[src..src+4],"scene {trade}: {x},{y}");count+=1;}}assert!(count>25000);
   fb.save_png(&out().join(if trade{"trade-background.png"}else{"hatch-background.png"})).unwrap();
  }
 }
 fn overlay(fb:&FrameBuffer,base:&FrameBuffer,slot:&str,f:usize,w:usize,h:usize,x:usize,y:usize){let data=raw(slot,"rgba");for gy in 0..h{for gx in 0..w{let src=(f*w*h+gy*w+gx)*4;let dst=((y+gy)*240+x+gx)*4;let expected=if data[src+3]>0{&data[src..src+4]}else{&base.data[dst..dst+4]};assert_eq!(&fb.data[dst..dst+4],expected,"{slot}/{f}: {gx},{gy}");}}}
 #[test] fn every_egg_and_shard_frame_uses_its_independent_saved_palette(){
  let mut g=FireRedGame::new("PalletTown").unwrap();scene(&mut g);let mut base=canvas();g.draw_egg_hatch(&mut base,g.egg_hatch.as_ref().unwrap());
  for f in 0..4 {let sc=g.egg_hatch.as_mut().unwrap();sc.egg.cb=0;sc.egg.anim=f;let mut fb=canvas();g.draw_egg_hatch(&mut fb,g.egg_hatch.as_ref().unwrap());overlay(&fb,&base,"hatch_egg",f as usize,32,32,104,59);fb.save_png(&out().join(format!("egg-{f}.png"))).unwrap();}
  g.egg_hatch.as_mut().unwrap().egg.cb=5;
  for f in 0..4 {g.egg_hatch.as_mut().unwrap().shards=vec![EggShard{vx:0,vy:0,gravity:0,px:-64*256,py:0,anim:f}];let mut fb=canvas();g.draw_egg_hatch(&mut fb,g.egg_hatch.as_ref().unwrap());overlay(&fb,&base,"hatch_shards",f,8,8,52,56);fb.save_png(&out().join(format!("shard-{f}.png"))).unwrap();}
 }
 #[test] fn saved_art_does_not_block_hatching_message_decline_or_return(){
  let mut g=FireRedGame::new("PalletTown").unwrap();let mut egg=firered_data::Mon::new(&g.pokedex,"RATTATA",5,&["TACKLE"]);egg.is_egg=true;egg.egg_steps=1;g.party.push(egg);let idx=g.party.len()-1;
  for _ in 0..255{g.daycare_step_tick();}assert_eq!(g.egg_hatch.as_ref().unwrap().idx,idx);assert!(!g.party[idx].is_egg);
  let idle=InputState::new();for _ in 0..3000{if g.egg_hatch.as_ref().is_some_and(|s|s.phase==7){break}g.tick_egg_hatch(&idle);}
  assert_eq!(g.egg_hatch.as_ref().unwrap().phase,7);let mut fb=canvas();g.draw(&mut fb);fb.save_png(&out().join("hatch-prompt.png")).unwrap();
  init_keys();let mut input=InputState::new();input.begin_frame();input.press(GbButton::B);read_keys(&input);g.tick_egg_hatch(&input);assert_eq!(g.egg_hatch.as_ref().unwrap().phase,9);
  for _ in 0..40{if g.egg_hatch.is_none(){break}g.tick_egg_hatch(&idle);}assert!(g.egg_hatch.is_none());assert!(!g.party[idx].is_egg);assert_eq!(g.party[idx].species,"RATTATA");
 }
}
'''
