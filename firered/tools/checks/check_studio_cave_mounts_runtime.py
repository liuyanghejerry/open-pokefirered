"""Compile the exact reviewed cave-mount proposal and compare exported pixels."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile,base64,io
from pathlib import Path
from PIL import Image
import firered_studio as studio,studio_content_tools as content,studio_cave_model as model
from check_studio_assistant_script_catalog import hashes
TEST=r'''
#[cfg(test)]mod studio_authored_cave_mount_runtime{
 use super::*;
 #[test]fn exported_source_preserves_geometry_and_named_custom_animation(){
  let out:std::path::PathBuf=std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into();let meta:serde_json::Value=serde_json::from_slice(&std::fs::read(out.join("expected.json")).unwrap()).unwrap();let mut g=FireRedGame::new("Johto_Azalea_SlowpokeWell_B1F").unwrap();let expected=std::fs::read(out.join("preview.rgba")).unwrap();let w=g.map.map_width();let h=g.map.map_height();let mut actual=vec![0u8;w*h*16*16*4];
  for y in 0..h{for x in 0..w{let mt=g.map.metatile(g.map.block_at(x as i32,y as i32)&1023).unwrap();for(q,e)in mt.entries.iter().enumerate(){let pixels=g.map.tile(e&1023).unwrap();for py in 0..8{for px in 0..8{let sx=if e&1024!=0{7-px}else{px};let sy=if e&2048!=0{7-py}else{py};let ink=pixels[sy*8+sx];if ink==0{continue}let c=g.map.palette((e>>12)as u8)[ink as usize];let offset=((y*16+(q%4)/2*8+py)*w*16+x*16+q%2*8+px)*4;actual[offset..offset+4].copy_from_slice(&[c.r,c.g,c.b,c.a]);}}}}}
  assert_eq!(actual.len(),expected.len());for(i,(a,b))in actual.chunks_exact(4).zip(expected.chunks_exact(4)).enumerate(){assert_eq!(a,b,"source pixel {},{}",i%(w*16),i/(w*16));}
  let a=&meta["animation"];let key=a["key"].as_str().unwrap();let tid=a["tile"].as_u64().unwrap()as u16;let cycle=a["period"].as_u64().unwrap()*a["frames"].as_array().unwrap().len()as u64;let period=a["period"].as_u64().unwrap();let phase=a["phase"].as_u64().unwrap();let x=meta["x"].as_u64().unwrap()as i32;let y=meta["y"].as_u64().unwrap()as i32;g.teleport(x,y+2);let actor=g.actor.tile();let flags=g.story_flags.clone();let mut frame=0;let mut images=Vec::new();
  for tick in 1..=cycle*3{g.tick_tileset_anims();let counter=tick%cycle;if counter%period==phase{frame=counter/period;}assert_eq!(g.tileset_anim_counters.get(key),Some(&(counter as u16)));let want=a["frames"][frame as usize].as_array().unwrap().iter().map(|v|v.as_u64().unwrap()as u8).collect::<Vec<_>>();assert_eq!(&g.map.tile(tid).unwrap()[..],want);if [1,5,9].contains(&tick){let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut fb);fb.save_png(&out.join(format!("field-{tick}.png"))).unwrap();images.push(fb.data);}}
  assert_ne!(images[0],images[1]);assert_ne!(images[1],images[2]);assert_eq!(g.actor.tile(),actor);assert_eq!(g.story_flags,flags);let original:Vec<u16>=std::fs::read(out.join("native-map.bin")).unwrap().chunks_exact(2).map(|p|u16::from_le_bytes([p[0],p[1]])).collect();assert_eq!(g.map.block_at(17,15),original[15*w+17]);assert_eq!(g.map.block_at(7,11),original[11*w+7]);
 }
}
'''
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--job',type=Path,required=True);p.add_argument('--context',type=Path,required=True);p.add_argument('--manual-source',type=Path);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;model_root=model.ROOT;before=hashes(original);job=json.loads(args.job.read_text());context=json.loads(args.context.read_text());name='Johto_Azalea_SlowpokeWell_B1F'
 with tempfile.TemporaryDirectory(prefix='studio-cave-mount-runtime-')as tmp:
  root=Path(tmp)/'firered';(root/'crates').mkdir(parents=True);shutil.copytree(original/'assets',root/'assets');shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));(root/'docs').symlink_to(original/'docs')
  for crate in('firered-data','firered-app'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock');studio.ROOT=model.ROOT=root
  try:
   proposal=content.preview(job['plan'],context);assert proposal['drafts']==job['proposal']['drafts'];content.save_batch(proposal['drafts'])
   if args.manual_source:
    saved=content.read_target('maps',name);v=saved['value'];manual=json.loads(args.manual_source.read_text());studio.save_map(name,v['blocks'],saved['revision'],manual['width'],manual['height'],source_document=manual,custom_tilesets=manual.get('custom_tilesets',[]))
   doc=content.read_target('maps',name)['value']['source_document'];picture=model.preview(doc)['image'];image=Image.open(io.BytesIO(base64.b64decode(picture.split(',',1)[1]))).convert('RGBA');image.save(out/'preview.png');(out/'preview.rgba').write_bytes(image.tobytes())
   with(out/'export.log').open('w')as log:subprocess.run(['python3',str(root/'tools/studio_server.py'),'export'],cwd=root,stdout=log,stderr=subprocess.STDOUT,check=True)
   info=studio.map_info(name);(out/'native-map.bin').write_bytes(info['map'].read_bytes());layer=studio.studio_layouts.entry(root,name);a=layer['graphics']['animations'][0];c=doc['custom_cells'][0];(out/'expected.json').write_text(json.dumps(dict(animation=a,x=c['x'],y=c['y'])));(out/'exported-layer.json').write_text(json.dumps(layer,ensure_ascii=False,indent=2))
   target=root/'crates/firered-app/src/game.rs';target.write_text(target.read_text()+TEST)
   with(out/'test.log').open('w')as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_authored_cave_mount_runtime','--','--nocapture'],env={**os.environ,'STUDIO_DIALOGUE_OUTPUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-dialogue-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original;model.ROOT=model_root
 assert before==hashes(original);report=dict(passed=result.returncode==0,actual_codex_proposal_saved_unchanged=True,manual_followup=bool(args.manual_source),source_assets_unchanged=True,scope='Exact real-model cave mount/stamp proposal saved, full source export, full map RGBA parity against pre-export editor preview, native input-independent animation ticks and visible frames, exit/boulder/actor/story preserved. Owned assets/tools/crates only.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));assert result.returncode==0
if __name__=='__main__':main()
