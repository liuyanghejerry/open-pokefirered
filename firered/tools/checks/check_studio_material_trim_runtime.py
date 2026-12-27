"""Owned export and native render/animation/dialogue validation of the AI plan."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_cave_model as model
from studio_map_composition import decode
from check_studio_assistant_material_trim import MAP

TEST=r'''
#[cfg(test)]mod studio_material_trim_runtime {
 use super::*;
 #[test]fn trimmed_native_art_custom_tiles_animation_and_dialogue_survive_export(){
  let out:std::path::PathBuf=std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into();
  let mut g=FireRedGame::new_internal("Custom_AI_Material_Trim",false).unwrap();
  let original=GameMap::load("CeladonCity_DepartmentStore_Elevator").unwrap();
  assert_eq!(g.map.tileset_keys(),original.tileset_keys());
  assert_eq!((g.map.map_width(),g.map.map_height()),(12,12));assert_eq!(g.npcs.len(),1);assert_eq!(g.npcs[0].home,(3,6));
  assert!(g.map.tile_count()<original.tile_count());assert!(g.map.tile_count()>984);
  for i in 0..984 {assert_eq!(g.map.tile(i),original.tile(i),"native hardware index changed: {i}");}
  assert!(g.map.metatile(640).is_none() || g.map.metatile(640).unwrap().entries==[0;8]);
  let(w,h)=(12usize,12usize);let mut pixels=[38u8,49,57,255].repeat(w*h*256);
  for y in 0..h{for x in 0..w{let mt=g.map.metatile(g.map.block_at(x as i32,y as i32)&1023).unwrap();for(q,e)in mt.entries.iter().enumerate(){let tile=g.map.tile(e&1023).unwrap();for py in 0..8{for px in 0..8{let sx=if e&1024!=0{7-px}else{px};let sy=if e&2048!=0{7-py}else{py};let ink=tile[sy*8+sx];if ink==0{continue}let c=g.map.palette((e>>12)as u8)[ink as usize];let i=((y*16+q%4/2*8+py)*w*16+x*16+q%2*8+px)*4;pixels[i..i+4].copy_from_slice(&[c.r,c.g,c.b,c.a]);}}}}}
  std::fs::write(out.join("terrain-native.rgba"),&pixels).unwrap();
  let want=std::fs::read(out.join("terrain.rgba")).unwrap();assert!(pixels==want,"first differing byte {:?}",pixels.iter().zip(&want).position(|(a,b)|a!=b));
  let initial=(976..984).map(|i|g.map.tile(i).unwrap().to_vec()).collect::<Vec<_>>();let mut animated=false;
  for _ in 0..80{g.tick_tileset_anims();animated|=(976..984).any(|i|g.map.tile(i).unwrap()!=initial[i as usize-976].as_slice());}
  assert!(animated,"retained SilphCo native animation destination must advance");
  let mut actor=FireRedGame::new("Custom_AI_Material_Trim").unwrap();crate::debug_proto::run_script(&mut actor,"teleport 3,7\ntap UP\ntap A\nstep 160\n").unwrap();
  assert!(actor.dialogue.as_ref().unwrap().text().contains("Our new materials work."));
  let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);actor.draw(&mut fb);fb.save_png(&out.join("dialogue.png")).unwrap();
 }
}
'''

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--ai',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;mr=model.ROOT
 def hashes():return {str(p.relative_to(original)):hashlib.sha256(p.read_bytes()).hexdigest()for p in (original/'assets').rglob('*')if p.is_file()}
 before=hashes();job=json.loads((a.ai/'result.json').read_text());assert job.get('proposal') and not job.get('error')
 with tempfile.TemporaryDirectory(prefix='studio-material-trim-native-')as temp:
  root=Path(temp)/'firered';(root/'crates').mkdir(parents=True);shutil.copytree(original/'assets',root/'assets');shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));(root/'docs').symlink_to(original/'docs')
  for crate in ('firered-app','firered-data'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock');studio.ROOT=model.ROOT=root
  try:
   proposal=content.preview(job['plan']);assert proposal['drafts']==job['proposal']['drafts'];content.save_batch(proposal['drafts'])
   value=content.read_target('maps',MAP)['value'];image=decode(content.map_preview(MAP,value,{}));image.save(out/'terrain.png');(out/'terrain.rgba').write_bytes(image.tobytes())
   with(out/'export.log').open('w')as log:subprocess.run(['python3',str(root/'tools/studio_server.py'),'export'],cwd=root,stdout=log,stderr=subprocess.STDOUT,check=True)
   layer=studio.studio_layouts.entry(root,MAP);assert layer['material_trim']==value['material_trim'];(out/'saved-layer.json').write_text(json.dumps(layer))
   target=root/'crates/firered-app/src/game.rs';target.write_text(target.read_text()+TEST)
   with(out/'native.log').open('w')as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_material_trim_runtime','--','--nocapture'],env={**os.environ,'CARGO_TARGET_DIR':str(original/'target/studio-dialogue-runtime'),'STUDIO_DIALOGUE_OUTPUT':str(out)},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original;model.ROOT=mr
 unchanged=before==hashes();report=dict(passed=result.returncode==0 and unchanged,actual_model_proposal_saved_unchanged=True,source_assets_unchanged=unchanged,scope='AI plan saved/exported; named native map loads, exact complete terrain RGBA on the same editor backdrop (transparent custom pixels retained), stable native tile indices, custom art in freed tail, original native animation identity and 80 ticks, actual NPC interaction. Owned files only.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));assert report['passed']
if __name__=='__main__':main()
