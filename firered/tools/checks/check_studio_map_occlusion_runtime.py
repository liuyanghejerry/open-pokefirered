"""Compile exact actual-model snapshot refresh and compare static objects in native field draws."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_cave_model as model,studio_map_composition as comp
from check_studio_assistant_script_catalog import hashes
TEST=r'''
#[cfg(test)]mod studio_map_occlusion_runtime{
 use super::*;
 #[test]fn native_field_objects_match_editor_top_layers(){
  let out:std::path::PathBuf=std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into();let scenes:serde_json::Value=serde_json::from_slice(&std::fs::read(out.join("scenes.json")).unwrap()).unwrap();
  for s in scenes.as_array().unwrap(){let name=s["map"].as_str().unwrap();let mut g=FireRedGame::new_internal(name,false).unwrap();g.teleport(19,17);g.map_banner=None;let w=g.map.map_width();let expected=std::fs::read(out.join(format!("{name}.rgba"))).unwrap();
   for(i,xy)in s["coords"].as_array().unwrap().iter().enumerate(){let x=xy[0].as_i64().unwrap()as i32;let y=xy[1].as_i64().unwrap()as i32;g.camera.position.x=(x*16-96).max(0)as f32;g.camera.position.y=(y*16-48).max(0)as f32;let cx=g.camera.position.x as i32;let cy=g.camera.position.y as i32;let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut fb);fb.save_png(&out.join(format!("{name}-{i}.png"))).unwrap();
    for py in y*16-16..y*16+32{for px in x*16-8..x*16+24{let a=((py-cy)*240+px-cx)as usize*4;let b=(py as usize*w*16+px as usize)*4;assert_eq!(&fb.data[a..a+4],&expected[b..b+4],"{name} layer{i} pixel{px},{py}");}}
   }
  }
 }
}
'''
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--ai',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;mr=model.ROOT;before=hashes(original);job=json.loads((a.ai/'result.json').read_text());seed=json.loads((a.ai/'fixture-plan.json').read_text());positions=json.loads((a.ai/'positions.json').read_text())
 with tempfile.TemporaryDirectory(prefix='studio-occlusion-runtime-')as tmp:
  root=Path(tmp)/'firered';(root/'crates').mkdir(parents=True);shutil.copytree(original/'assets',root/'assets');shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));(root/'docs').symlink_to(original/'docs')
  for crate in ('firered-app','firered-data'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock');studio.ROOT=model.ROOT=root
  try:
   content.save_batch(content.preview(seed)['drafts']);proposal=content.preview(job['plan']);assert proposal['drafts']==job['proposal']['drafts'];content.save_batch(proposal['drafts']);scenes=[]
   for name,key in [('Custom_Occlusion','ordinary'),('Johto_Azalea_SlowpokeWell_B1F','source')]:
    d=next(d for d in proposal['drafts']if d['table']=='maps'and d['id']==name);image=comp.decode(d['image']);image.save(out/(name+'.png'));(out/(name+'.rgba')).write_bytes(image.tobytes());scenes.append(dict(map=name,coords=positions[key]))
   (out/'scenes.json').write_text(json.dumps(scenes))
   with(out/'export.log').open('w')as log:subprocess.run(['python3',str(root/'tools/studio_server.py'),'export'],cwd=root,stdout=log,stderr=subprocess.STDOUT,check=True)
   source=root/'crates/firered-app/src/game.rs';source.write_text(source.read_text()+TEST)
   with(out/'test.log').open('w')as log:r=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_map_occlusion_runtime','--','--nocapture'],env={**os.environ,'CARGO_TARGET_DIR':str(original/'target/studio-dialogue-runtime'),'STUDIO_DIALOGUE_OUTPUT':str(out)},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original;model.ROOT=mr
 assert before==hashes(original);report=dict(passed=r.returncode==0,actual_model_plan_saved_unchanged=True,source_assets_unchanged=True,scope='Actual saved three-op layer edit/map refresh; real g.draw field pixels compared over six 32x48 NPC rectangles, normal/Covered/Split and ordinary/source export, transparent/flipped upper tiles and adjacent wide same-row NPC tie. No entry script/tick or general native parity claim.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));assert r.returncode==0
if __name__=='__main__':main()
