"""Saved player bindings checked through actual game renderers."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_player_art

def operations(studio,output,op):
    result=[]
    for slot in studio_player_art.SLOTS:
        b=studio_player_art.create(studio,'runtime_player_'+slot,dict(slot=slot))
        for i,c in enumerate(b['palette'][1:],1):
            rgb=bytes.fromhex(c[1:]);b['palette'][i]='#%02x%02x%02x'%(rgb[2],rgb[0],rgb[1])
        s=b['sprites'][0];colors=[bytes.fromhex(c[1:])+bytes([255 if i else 0]) for i,c in enumerate(b['palette'])]
        (output/(slot+'.rgba')).write_bytes(b''.join(colors[p] for f in s['frames'] for p in f))
        result += [op('assets.replace',b['id'],value=b),op('assets.bind-player',b['id'],slot=slot,sprite=slot)]
    return result
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn saved_player_sheets_render_and_player_walks(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  for (slot,n,sheet) in [("walk",9,SpriteSheet::player()),("surf",3,SpriteSheet::player_surf()),("field_move",5,SpriteSheet::player_field_move())]{
   let expected=std::fs::read(output.join(format!("{slot}.rgba"))).unwrap();
   for f in 0..n{for y in 0..32{for x in 0..16{let c=sheet.pixel(f,x,y);let i=(f*512+y*16+x)*4;assert_eq!([c.r,c.g,c.b,c.a],expected[i..i+4],"{slot} frame {f}");}}}
  }
  let mut game=FireRedGame::new("PalletTown").unwrap();crate::debug_proto::run_script(&mut game,"teleport 8,9\n").unwrap();
  let config=dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32);
  let check=|fb:&FrameBuffer,sheet:&SpriteSheet,frame:usize,flip:bool|{let mut checked=0;for y in 0..32{for x in 0..16{let c=sheet.pixel(frame,if flip{15-x}else{x},y);let i=((64+y)*SCREEN_W as usize+100+x)*4;if c.a!=0{assert_eq!(&fb.data[i..i+4],&[c.r,c.g,c.b,c.a]);checked+=1;}}}assert!(checked>50);};
  for input in ["hold DOWN 4\n","hold UP 4\n","hold LEFT 4\n","hold RIGHT 4\n"]{
   crate::debug_proto::run_script(&mut game,input).unwrap();let cam_x=game.actor.px().round() as i32-100;let cam_y=game.actor.py().round() as i32-80;
   let mut fb=FrameBuffer::new(config.clone(),Rgba::TRANSPARENT);game.draw_player(&mut fb,cam_x,cam_y);let (f,flip)=game.player_frame();check(&fb,&game.player,f,flip);
  }
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("walking.png").display())).unwrap();
  game.player_riding=true;let cam_x=game.actor.px().round() as i32-100;let cam_y=game.actor.py().round() as i32-80;
  let mut fb=FrameBuffer::new(config.clone(),Rgba::TRANSPARENT);game.draw_player(&mut fb,cam_x,cam_y);let (f,flip)=game.ride_frames();check(&fb,&SpriteSheet::player_surf(),f,flip);game.player_riding=false;
  for toss in [24,20,16,12,8]{let mut fb=FrameBuffer::new(config.clone(),Rgba::TRANSPARENT);game.draw_field_move_toss(&mut fb,cam_x,cam_y,toss);check(&fb,&SpriteSheet::player_field_move(),((24-toss)/4) as usize,false);}
  crate::debug_proto::run_script(&mut game,"step 30\nteleport 8,9\n").unwrap();let before=game.actor.tile();crate::debug_proto::run_script(&mut game,"hold DOWN 16\nstep 20\n").unwrap();assert_ne!(before,game.actor.tile());
 }
}
'''

TEST += r'''
#[cfg(test)] mod studio_authored_dialogue_runtime_scenes {
 use super::*;
 fn drive(g:&mut FireRedGame,s:&str){crate::debug_proto::run_script(g,s).unwrap();}
 fn check_frame(g:&FireRedGame,slot:&str,frame:usize,flip:bool,dy:i32){
  let root=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());let raw=std::fs::read(root.join(format!("{slot}.rgba"))).unwrap();
  let config=dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32);let mut fb=FrameBuffer::new(config,Rgba::TRANSPARENT);
  g.draw_player(&mut fb,g.actor.px().round() as i32-100,g.actor.py().round() as i32-80);
  let mut checked=0;for y in 0..32{for x in 0..16{let src=(frame*512+y*16+if flip{15-x}else{x})*4;if raw[src+3]!=0{let dst=(((64+y as i32+dy) as usize)*SCREEN_W as usize+100+x)*4;assert_eq!(&fb.data[dst..dst+4],&raw[src..src+4],"{slot} frame {frame} at {x},{y}");checked+=1;}}}assert!(checked>50);
 }
 #[test] fn custom_player_surfs_from_party_and_returns_to_shore(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());let mut g=FireRedGame::new("PalletTown").unwrap();g.party=vec![firered_data::Mon::new(&g.pokedex,"SQUIRTLE",20,&["SURF"])];g.set_flag("FLAG_BADGE05_GET");drive(&mut g,"teleport 7,16\n");g.actor.set_facing(Direction::Down);
  drive(&mut g,"tap START\nstep 30\n");for _ in 0..crate::battle::StartMenu::ROOT_ITEMS.len(){drive(&mut g,"tap UP\n");}let i=crate::battle::StartMenu::ROOT_ITEMS.iter().position(|s|*s=="POKéMON").unwrap();for _ in 0..i{drive(&mut g,"tap DOWN\n");}drive(&mut g,"tap A\nstep 100\ntap A\n");
  let mons:Vec<&firered_data::Mon>=g.party.iter().collect();let actions=g.menu.as_ref().unwrap().field_party_actions(&mons);let row=actions.iter().position(|(s,_)|s=="SURF").unwrap();for _ in 0..row{drive(&mut g,"tap DOWN\n");}drive(&mut g,"tap A\n");
  let mut rode=false;for _ in 0..400{drive(&mut g,"step 1\n");if g.player_riding{let (f,flip)=g.ride_frames();check_frame(&g,"surf",f,flip,g.player_jump_z+g.surf_blob_bob());rode=true;}if g.player_riding&&g.surf_effect.is_none()&&g.show_mon.is_none()&&g.menu.is_none(){break;}}
  assert!(rode);assert_eq!(g.actor.tile(),(7,17));assert!(g.surfing&&g.surf_blob.is_some());assert!(g.surf_effect.is_none()&&g.show_mon.is_none());drive(&mut g,&format!("shot {}\n",output.join("surf-scene.png").display()));
  drive(&mut g,"hold UP 16\nstep 45\n");assert_eq!(g.actor.tile(),(7,16));assert!(!g.player_riding&&!g.surfing&&g.surf_blob.is_none());let(f,flip)=g.player_frame();check_frame(&g,"walk",f,flip,0);drive(&mut g,&format!("shot {}\n",output.join("shore-restored.png").display()));
 }
 #[test] fn custom_player_cut_scene_displays_all_toss_poses_and_releases_control(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());let mut g=FireRedGame::new("CeruleanCity").unwrap();g.party=vec![firered_data::Mon::new(&g.pokedex,"BULBASAUR",20,&["CUT"])];g.set_flag("FLAG_BADGE02_GET");drive(&mut g,"teleport 26,33\n");g.actor.set_facing(Direction::Up);drive(&mut g,"tap A\n");let mut poses=std::collections::BTreeSet::new();
  for n in 0..700{drive(&mut g,"step 1\n");if let Some(toss)=g.show_mon.as_ref().map(|e|e.toss).filter(|t|*t>0){let frame=((24-toss)/4).min(4) as usize;check_frame(&g,"field_move",frame,false,0);if poses.insert(frame){drive(&mut g,&format!("shot {}\n",output.join(format!("cut-pose-{frame}.png")).display()));}}
   if n%10==0&&(g.dialogue.is_some()||g.menu.is_some()){drive(&mut g,"tap A\n");}
   if g.flags.get("FLAG_TEMP_13")==Some(true)&&g.show_mon.is_none()&&g.dialogue.is_none()&&g.script_run.is_none(){break;}
  }
  assert_eq!(poses.len(),5,"all field move poses passed through actual scene");assert_eq!(g.flags.get("FLAG_TEMP_13"),Some(true));assert!(g.show_mon.is_none()&&g.script_run.is_none());drive(&mut g,"hold UP 16\nstep 20\n");assert_eq!(g.actor.tile(),(26,32));let(f,flip)=g.player_frame();check_frame(&g,"walk",f,flip,0);drive(&mut g,&format!("shot {}\n",output.join("cut-path-open.png").display()));
 }
}
'''
