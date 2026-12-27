"""Independent full-frame expectations for edited ferry crossings."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_assets
from PIL import Image
FRAMES=(0,1,2,5,20,21,40,41,55,80,100,101,140)

def expected(studio,output):
    sprites={};water=None
    for b in studio_assets.library(studio.ROOT)['tilesets']:
        for slot,key in b.get('ui_icons',{}).items():
            if slot not in ('ferry_boat','ferry_wake'):continue
            s=next(s for s in b['sprites'] if s['id']==key);w,h=s['width'],s['height']
            pal=[bytes.fromhex(c[1:])+bytes([255 if i else 0]) for i,c in enumerate(b['palette'])]
            frames=[b''.join(pal[i] for i in f) for f in s['frames']]
            sprites[slot]=(w,h,frames)
            native=bytes(f[(ty*8+y)*w+tx*8+x] for f in s['frames'] for ty in range(h//8) for tx in range(w//8) for y in range(8) for x in range(8))
            (output/(slot+'.indices')).write_bytes(native)
            (output/(slot+'.pal')).write_bytes(b''.join(bytes.fromhex(c[1:]) for c in b['palette']))
            (output/(slot+'.rgba')).write_bytes(b''.join(frames))
        if 'ferry_water' in b.get('ui_tile_banks',{}):
            ids=b['ui_tile_banks']['ferry_water'];tiles={t['id']:t['pixels'] for t in b['tiles']};pal=[bytes.fromhex(c[1:])+b'\xff' for c in b['palette']]
            layouts={n:b.get('ui_tilemaps',{}).get('ferry_water',{}).get(n,e) for n,e in b['source_resource']['ui_layouts'].items()}
            water=(ids,tiles,pal,layouts)
            (output/'ferry_water.indices').write_bytes(bytes(i for key in ids for i in tiles[key]));(output/'ferry_water.pal').write_bytes(b''.join(c[:3] for c in pal))
            for n,entries in layouts.items():(output/(n+'.map')).write_bytes(b''.join(e.to_bytes(2,'little') for e in entries))
    assert set(sprites)=={'ferry_boat','ferry_wake'} and water
    ids,tiles,pal,layouts=water
    for west in (False,True):
        sea=bytearray();entries=layouts['wb_tilemap' if west else 'eb_tilemap']
        for y in range(256):
            for x in range(256):
                e=entries[y//8*32+x//8];sx=7-x%8 if e&1024 else x%8;sy=7-y%8 if e&2048 else y%8
                sea+=pal[tiles[ids[e&1023]][sy*8+sx]]
        sea=Image.frombytes('RGBA',(256,256),bytes(sea))
        for frame in FRAMES:
            image=Image.new('RGBA',(240,160));scroll=frame*6
            for y in range(160):
                for x in range(240):image.putpixel((x,y),sea.getpixel(((x+scroll)%256,y)))
            def paint(slot,f,x):
                w,h,frames=sprites[slot];sprite=Image.frombytes('RGBA',(w,h),frames[f])
                if west:sprite=sprite.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
                image.alpha_composite(sprite,(x,92))
            spawn=frame//5*5
            while spawn>frame-55 and spawn>=0:
                age=frame-spawn
                if spawn<=100:paint('ferry_wake',0 if age<20 else 1 if age<40 else 2,240-spawn*3 if west else spawn*3)
                spawn-=5
            if frame<=100:paint('ferry_boat',0,240-frame*3 if west else frame*3)
            (output/f'crossing-{int(west)}-{frame}.rgba').write_bytes(image.tobytes())

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_ferry_art {
 use super::*;
 fn out()->std::path::PathBuf{std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into()}
 fn raw(slot:&str,ext:&str)->Vec<u8>{std::fs::read(out().join(format!("{slot}.{ext}"))).unwrap()}
 fn canvas()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(19,29,39))}
 #[test] fn saved_tiles_palette_roles_and_both_full_layouts_are_consumed(){
  use firered_data::seagallop as a;
  for (slot,count,get) in [("ferry_boat",40,a::ferry_tile as fn(usize)->Option<&'static[u8]>),("ferry_wake",64,a::wake_tile),("ferry_water",48,a::water_tile)]{
   let pixels=raw(slot,"indices");for t in 0..count{assert_eq!(get(t).unwrap(),&pixels[t*64..(t+1)*64]);}assert!(get(count).is_none());assert!(get(usize::MAX).is_none());
  }
  for (slot,get) in [("ferry_boat",a::ferry_colour as fn(usize)->[u8;3]),("ferry_wake",a::wake_colour),("ferry_water",a::water_colour)]{let p=raw(slot,"pal");for i in 0..16{assert_eq!(get(i),p[i*3..i*3+3]);}}
  for (west,name) in [(true,"wb_tilemap"),(false,"eb_tilemap")]{let map=raw(name,"map");for y in 0..32{for x in 0..32{let o=(y*32+x)*2;assert_eq!(a::sea_map_entry(west,x,y),u16::from_le_bytes([map[o],map[o+1]]));}}}
 }
 #[test] fn actual_crossing_draw_matches_every_saved_pixel_both_directions(){
  let mut g=FireRedGame::new("VermilionCity").unwrap();
  for (west,origin,dest) in [(false,0,1),(true,1,0)]{g.vars.set("VAR_0x8004",origin);g.vars.set("VAR_0x8006",dest);
   for frame in [0,1,2,5,20,21,40,41,55,80,100,101,140]{let mut fb=canvas();g.draw_seagallop_scene(&mut fb,frame);let name=format!("crossing-{}-{frame}",if west{1}else{0});assert_eq!(fb.data,raw(&name,"rgba"),"{name}");if [1,40,101].contains(&frame){fb.save_png(&out().join(format!("{name}.png"))).unwrap();}}
  }
 }
 #[test] fn every_source_wake_frame_and_full_sprite_mirror_render_correctly(){
  let g=FireRedGame::new("VermilionCity").unwrap();
  for (slot,w,h,count) in [("ferry_boat",64,40,1),("ferry_wake",32,32,4)]{let data=raw(slot,"rgba");
   for frame in 0..count{for flip in [false,true]{let mut fb=canvas();if slot=="ferry_boat"{g.blit_ferry(&mut fb,40,flip)}else{g.blit_wake(&mut fb,40,frame,flip)}
    for y in 0..h{for x in 0..w{let sx=if flip{w-1-x}else{x};let src=(frame*w*h+y*w+sx)*4;let expected=if data[src+3]==0{&[19,29,39,255]}else{&data[src..src+4]};let dst=((92+y)*240+40+x)*4;assert_eq!(&fb.data[dst..dst+4],expected,"{slot}/{frame}/{flip}: {x},{y}");}}
   }}
  }
 }
 fn tick(g:&mut FireRedGame,button:Option<GbButton>){let mut input=InputState::new();input.begin_frame();if let Some(b)=button{input.press(b)}g.update(&input);}
 #[test] fn native_harbor_script_selects_crosses_and_arrives_with_saved_art(){
  let mut g=FireRedGame::new("FiveIsland_Harbor").unwrap();g.teleport(8,6);g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F",5);
  g.script_run=Some(ScriptRun{label:"FiveIsland_Harbor_EventScript_Sailor".into(),owner:None,frames:vec![("FiveIsland_Harbor_EventScript_Sailor".into(),0)],last_trainer:None,wait:ScriptWait::None,delay:0});
  for _ in 0..120{if g.script_overlay_kind()==Some("seagallop"){break}let button=g.dialogue.is_some().then_some(GbButton::A);tick(&mut g,button);}
  assert_eq!(g.script_overlay_kind(),Some("seagallop"));for _ in 0..3{tick(&mut g,Some(GbButton::Down));tick(&mut g,None);}tick(&mut g,Some(GbButton::A));let mut crossing=false;
  for _ in 0..700{if g.map.name()=="ThreeIsland_Harbor"{break}if matches!(g.script_overlay,Some(ScriptOverlay::Ferry{frame:40})){let mut fb=canvas();g.draw(&mut fb);assert_eq!(g.fade_level,0.0);assert_eq!(fb.data,raw("crossing-1-40","rgba"),"full game draw must show authored scene through field fade handover");fb.save_png(&out().join("script-crossing.png")).unwrap();crossing=true;}let button=g.dialogue.is_some().then_some(GbButton::A);tick(&mut g,button);}
  assert!(crossing);assert_eq!(g.vars.get("VAR_0x8006"),3);assert_eq!(g.map.name(),"ThreeIsland_Harbor");assert_eq!(g.actor.tile(),(8,5));
  for _ in 0..90{tick(&mut g,None);}assert!(g.script_overlay.is_none());assert!(g.script_run.is_none());assert!(!g.script_lock);
  let mut fb=canvas();g.draw(&mut fb);assert_eq!(g.fade_level,0.0);assert!(g.field_fade_in.is_none());assert!(fb.data.chunks_exact(4).filter(|c|c[..3]!=[0,0,0]).count()>10000,"arrival must be visible");fb.save_png(&out().join("arrived.png")).unwrap();
 }
}
'''
