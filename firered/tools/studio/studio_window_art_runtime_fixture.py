"""Save distinct window palettes and verify actual game border renderers."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_window_art

def operations(studio,output,op):
    result=[]
    for n,slot in enumerate(studio_window_art.SLOTS):
        b=studio_window_art.create(studio,'runtime_window_'+slot,dict(slot=slot))
        # Unique palette per slot makes a missing override or wrong user index visible.
        for i in range(1,16):b['palette'][i]='#%02x%02x%02x'%((i*13+n*19)%256,(i*29+n*11)%256,(i*7+n*31)%256)
        s=b['sprites'][0];colors=[bytes.fromhex(c[1:])+bytes([255 if i else 0]) for i,c in enumerate(b['palette'])]
        (output/(slot+'.rgba')).write_bytes(b''.join(colors[p] for p in s['frames'][0]))
        result.extend([op('assets.replace',b['id'],value=b),op('assets.bind-window',b['id'],slot=slot,sprite=slot)])
    return result

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_windows {
 use super::*;
 fn expected(slot:&str)->Vec<u8>{std::fs::read(std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap()).join(format!("{slot}.rgba"))).unwrap()}
 fn tile(fb:&FrameBuffer,raw:&[u8],width:usize,index:usize,dx:usize,dy:usize,flip:bool){
  for y in 0..8{for x in 0..8{let src=(((index/(width/8))*8+if flip{7-y}else{y})*width+(index%(width/8))*8+x)*4;
   let dst=((dy+y)*240+dx+x)*4;
   if raw[src+3]!=0{assert_eq!(&fb.data[dst..dst+4],&raw[src..src+4],"tile {index} pixel {x},{y}");}
  }}
 }
 fn buffer()->FrameBuffer{FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(20,30,40))}
 fn shot(fb:&FrameBuffer,slot:&str){fb.save_png(&std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap()).join(format!("{slot}.png"))).unwrap();}
 #[test] fn standard_frame_reaches_banner_and_save_window(){
  let raw=expected("standard");let mut fb=buffer();draw_std_tiles_window(&mut fb,16,16,160,96);
  for (index,x,y) in [(0,8,8),(1,16,8),(2,176,8),(3,8,16),(5,176,16),(6,8,112),(7,16,112),(8,176,112)]{tile(&fb,&raw,24,index,x,y,false);}
  shot(&fb,"standard-save-frame");
  let mut banner=buffer();draw_map_name_banner(&mut banner,8,8,"PALLET TOWN");tile(&banner,&raw,24,1,8,0,false);tile(&banner,&raw,24,7,8,24,false);shot(&banner,"standard-map-banner");
 }
 #[test] fn saved_dialogue_and_signpost_use_authored_pixels(){
  for (slot,signpost,width) in [("dialogue",false,48),("signpost",true,40)]{
   let raw=expected(slot);let mut fb=buffer();draw_field_message_frame(&mut fb,signpost);
   for (index,x) in [(0,0),(1,8),(2,16),(3,224),(4,232)]{tile(&fb,&raw,width,index,x,112,false);tile(&fb,&raw,width,index,x,152,true);}
   for (index,x) in [(5,0),(6,8),(8,224),(9,232)]{tile(&fb,&raw,width,index,x,120,false);}
   let taper=if signpost{136}else{144};for (index,x) in [(5,0),(6,8),(8,224),(9,232)]{tile(&fb,&raw,width,index,x,taper,true);}
   shot(&fb,slot);
  }
 }
 #[test] fn all_ten_selected_user_frames_render_saved_art(){
  let old=crate::battle::user_frame_type();
  for i in 0..10{
   let slot=format!("user_{}",i+1);let raw=expected(&slot);let mut fb=buffer();crate::battle::set_user_frame_type(i as u8);crate::battle::draw_user_window(&mut fb,16,16,160,96);
   for (index,x,y) in [(0,8,8),(1,16,8),(2,176,8),(3,8,16),(5,176,16),(6,8,112),(7,16,112),(8,176,112)]{tile(&fb,&raw,24,index,x,y,false);}
   shot(&fb,&slot);
  }
  crate::battle::set_user_frame_type(old);
 }
}
'''

TEST += r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_window_scenes {
 use super::*;
 #[test] fn talk_and_sign_interactions_render_custom_frames_and_release(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  for (slot,script,width,sign) in [("dialogue","teleport 4,10\ntap LEFT\ntap A\nstep 160\n",48,false),("signpost","teleport 4,8\ntap UP\ntap A\nstep 160\n",40,true)]{
   let mut g=FireRedGame::new("PalletTown").unwrap();crate::debug_proto::run_script(&mut g,script).unwrap();
   assert!(g.dialogue.is_some());assert_eq!(g.msg_signpost,sign);
   let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
   g.draw_dialogue(&mut fb,&g.dialogue.clone().unwrap());
   let expected=std::fs::read(output.join(format!("{slot}.rgba"))).unwrap();let mut checked=0;
   for y in 0..8{for x in 0..8{let source=(y*width+16+x)*4;let dst=((112+y)*240+120+x)*4;if expected[source+3]!=0{assert_eq!(&fb.data[dst..dst+4],&expected[source..source+4]);checked+=1;}}}assert!(checked>8);
   crate::debug_proto::run_script(&mut g,&format!("shot {}\n",output.join(format!("{slot}-scene.png")).display())).unwrap();
   for _ in 0..20{crate::debug_proto::run_script(&mut g,"tap A\nstep 40\n").unwrap();if g.dialogue.is_none(){break;}}
   assert!(g.dialogue.is_none()&&g.script_run.is_none()&&!g.script_lock);
   let before=g.actor.tile();crate::debug_proto::run_script(&mut g,"hold DOWN 16\nstep 20\n").unwrap();assert_ne!(before,g.actor.tile());
  }
 }
}
'''

TITLE_TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_title_windows {
 use super::*;
 #[test] fn saved_user_frame_is_loaded_into_title_menu_vram(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  for n in 0..10{
   let mut save=crate::game::FireRedGame::new("PalletTown").unwrap().to_save();save.frame_type=n;
   let mut m=MainMenu::new(SaveFileStatus::Ok(Box::new(save)));
   for _ in 0..100{m.tick(&InputState::new());}
   let raw=std::fs::read(output.join(format!("user_{}.rgba",n+1))).unwrap();
   for t in 0..9{for y in 0..8{for x in 0..8{
    let packed=m.shown.chars[0x1B1+t][y*4+x/2];let ink=if x%2==0{packed&15}else{packed>>4};
    let rgb=m.shown.frame_pal[ink as usize];let src=(((t/3)*8+y)*24+(t%3)*8+x)*4;
    if raw[src+3]!=0{let expected=(raw[src] as u16>>3)|((raw[src+1] as u16>>3)<<5)|((raw[src+2] as u16>>3)<<10);assert_eq!(rgb,expected,"frame {n} tile {t}");}
   }}}
   let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);m.draw(&mut fb);assert!(fb.data.chunks_exact(4).any(|p|p[..3]!=fb.data[..3]));fb.save_png(&output.join(format!("title-frame-{}.png",n+1))).unwrap();
  }
 }
}
'''
