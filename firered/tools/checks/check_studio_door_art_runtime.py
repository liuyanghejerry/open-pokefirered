"""Actual saved door kit: native frame colors and complete reciprocal door warps."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_battle_art
from check_studio_assistant_door_art import ASSET,OUTSIDE,INSIDE

TEST=r'''
#[cfg(test)]mod studio_door_art_runtime{
 use super::*;
 #[test]fn authored_frames_render_and_both_door_trips_complete(){
  let out:std::path::PathBuf=std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into();let mut g=FireRedGame::new_internal("Custom_AI_Door_Outside",false).unwrap();
  let id=g.map.block_at(7,6)&1023;let sheet=g.map.door_anim(id).expect("authored door");assert_eq!(sheet.frame_h,16);assert!(!sheet.double&&!sheet.sliding);
  for frame in 0..3{let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));g.draw_door_anim(&mut fb,0,0,2,3,frame,sheet);let expected=std::fs::read(out.join(format!("frame-{frame}.rgba"))).unwrap();for y in 0..16{for x in 0..16{let a=((48+y)*240+32+x)*4;let b=(y*16+x)*4;assert_eq!(&fb.data[a..a+4],&expected[b..b+4],"frame{frame} {x},{y}");}}fb.save_png(&out.join(format!("render-{frame}.png"))).unwrap();}
  let original=GameMap::load("PalletTown").unwrap();let c=g.map.palette(sheet.palettes[0])[6];assert_eq!([c.r,c.g,c.b],[184,51,221]);let native=original.palette(original.door_anim(675).unwrap().palettes[0])[6];assert_ne!([native.r,native.g,native.b],[184,51,221],"native map retains original palette");
  g.teleport(7,7);g.map_banner=None;let mut seen=std::collections::BTreeSet::new();
  for target in ["Custom_AI_Door_Inside","Custom_AI_Door_Outside"]{
   let mut input=InputState::new();input.press(GbButton::Up);g.update(&input);
   for _ in 0..240{if let Some((_,_,image))=door_anim_frame(g.warp_anim.as_ref()){seen.insert((g.map.name().to_owned(),image));}g.update(&InputState::new());}
   assert_eq!(g.map.name(),target);assert_eq!(g.actor.tile(),(7,7));assert!(g.warp_anim.is_none());
   let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut fb);fb.save_png(&out.join(format!("arrival-{target}.png"))).unwrap();
  }
  for name in ["Custom_AI_Door_Outside","Custom_AI_Door_Inside"]{for frame in 0..3{assert!(seen.contains(&(name.to_owned(),frame)),"{name} opening/closing frame{frame}");}}
 }
 #[test]fn controlled_authored_sliding_door_sound_and_blocked_arrival(){
  let mut g=FireRedGame::new_internal("Custom_Sliding_Control",false).unwrap();assert_eq!(g.door_sound_at(7,6),firered_data::sfx::SE_SLIDING_DOOR);
  let old=g.map.block_at(7,7);g.map.set_block(7,7,old|0xC00);
  let mut w=WarpAnim{kind:WarpKind::Fade,stage:1,frame:0,door:(7,6),dest:("Custom_Sliding_Control".into(),7,6),offset:(0,0)};
  g.prepare_door_arrival(&mut w,7,6,false);assert!(matches!(w.kind,WarpKind::Fade));g.map.set_block(7,7,old);g.prepare_door_arrival(&mut w,7,6,false);assert!(matches!(w.kind,WarpKind::DoorExit));
  g.teleport(7,7);g.sfx.clear();let mut input=InputState::new();input.press(GbButton::Up);g.update(&input);assert!(g.warp_anim.is_some());assert!(g.sfx.recent().iter().any(|s|s.id==firered_data::sfx::SE_SLIDING_DOOR));
 }
 #[test]fn old_elevator_png_palette_pages_render_as_four_bit_inks(){
  let g=FireRedGame::new_internal("RocketHideout_B1F",false).unwrap();let sheet=g.map.door_anim(683).unwrap();assert!(sheet.pixels.iter().any(|i|*i>=16),"legacy fixture exercises PNG palette pages");
  for frame in 0..3{let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));g.draw_door_anim(&mut fb,0,0,2,3,frame,sheet);for y in 0..32{for x in 0..16{let ink=sheet.pixels[(frame*32+y)*16+x]&15;if ink==0{continue}let c=g.map.palette(sheet.palettes[y/8*2+x/8])[ink as usize];let a=((32+y)*240+32+x)*4;assert_eq!(&fb.data[a..a+4],&[c.r,c.g,c.b,c.a]);}}}
 }
}
'''
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--ai',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT
 def hashes():return {str(p.relative_to(original)):hashlib.sha256(p.read_bytes()).hexdigest()for p in (original/'assets').rglob('*')if p.is_file()}
 before=hashes();job=json.loads((a.ai/'result.json').read_text());assert not job.get('error') and job.get('proposal')
 with tempfile.TemporaryDirectory(prefix='studio-door-runtime-')as temp:
  root=Path(temp)/'firered';(root/'crates').mkdir(parents=True);shutil.copytree(original/'assets',root/'assets')
  for crate in ('firered-app','firered-data'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
  for name in ('tools','docs'):(root/name).symlink_to(original/name)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock');studio.ROOT=root
  try:
   proposal=content.preview(job['plan']);assert proposal['drafts']==job['proposal']['drafts'];content.save_batch(proposal['drafts']);bundle=studio.studio_assets.read(root,ASSET)['value'];binding=bundle['door_animations']['metatile_0']
   from check_studio_assistant_door_art import op
   control=json.loads(json.dumps(bundle));control['id']='sliding_control_kit';control['name']='Sliding door control'
   followup=dict(operations=[op('assets.replace',control['id'],value=control),op('assets.bind-door',control['id'],metatile='metatile_0',frames=binding['frames'],sliding=True),op('map.create','Custom_Sliding_Control',kind='cave',width=16,height=14),op('map.mount','Custom_Sliding_Control',asset=control['id']),op('map.stamp','Custom_Sliding_Control',prefab=control['id']+':closed',x=7,y=6),op('map.create','Custom_Sliding_Destination',template='PalletTown',width=16,height=14,fill=12289),op('warp.connect','Custom_Sliding_Control',destination='Custom_Sliding_Destination',x=7,y=6,dest_x=8,dest_y=6)])
   content.save_batch(content.preview(followup)['drafts']);(out/'controlled-followup.json').write_text(json.dumps(followup))
   for frame,id in enumerate(binding['frames']):image=studio_battle_art.render(bundle,id);image.save(out/f'frame-{frame}.png');(out/f'frame-{frame}.rgba').write_bytes(image.tobytes())
   target=root/'crates/firered-app/src/game.rs';target.write_text(target.read_text()+TEST)
   with(out/'native.log').open('w')as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_door_art_runtime','--','--nocapture'],env={**os.environ,'CARGO_TARGET_DIR':str(original/'target/studio-dialogue-runtime'),'STUDIO_DIALOGUE_OUTPUT':str(out)},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 unchanged=before==hashes();report=dict(passed=result.returncode==0 and unchanged,actual_model_proposal_saved_unchanged=True,source_assets_unchanged=unchanged,scope='Actual saved ten-op scene: all three authored door overlay RGBA frames, original door isolation, complete entry/exit reciprocal trips and all frames on both maps; legacy multi-palette elevator rendering avoids high-index palette overflow. Separate tool-created independent-cave control verifies a mounted sliding door, real entry sound and blocked-front arrival guard. Owned assets and crates only.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));assert report['passed']
if __name__=='__main__':main()
