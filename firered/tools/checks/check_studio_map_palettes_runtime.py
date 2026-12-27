"""Exact palette plan: exported source pixels, isolated native colors and original/custom animation clocks."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_cave_model as model,studio_map_composition as comp
from check_studio_assistant_script_catalog import hashes
TEST=r'''
#[cfg(test)]mod studio_map_palettes_runtime{
 use super::*;
 #[test]fn map_local_palettes_match_exported_pixels_and_keep_animation(){
  let out:std::path::PathBuf=std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap().into();let config:serde_json::Value=serde_json::from_slice(&std::fs::read(out.join("config.json")).unwrap()).unwrap();
  for name in ["Custom_Map_Palettes","Johto_Azalea_SlowpokeWell_B1F"]{let mut g=FireRedGame::new_internal(name,false).unwrap();let w=g.map.map_width();let h=g.map.map_height();let mut pixels=vec![0u8;w*h*256*4];
   for y in 0..h{for x in 0..w{let mt=g.map.metatile(g.map.block_at(x as i32,y as i32)&1023).unwrap();for(q,e)in mt.entries.iter().enumerate(){let tile=g.map.tile(e&1023).unwrap();for py in 0..8{for px in 0..8{let sx=if e&1024!=0{7-px}else{px};let sy=if e&2048!=0{7-py}else{py};let ink=tile[sy*8+sx];if ink==0{continue}let c=g.map.palette((e>>12)as u8)[ink as usize];let o=((y*16+q%4/2*8+py)*w*16+x*16+q%2*8+px)*4;pixels[o..o+4].copy_from_slice(&[c.r,c.g,c.b,c.a]);}}}}}
   let want=std::fs::read(out.join(format!("{name}.rgba"))).unwrap();for(i,(a,b))in pixels.chunks_exact(4).zip(want.chunks_exact(4)).enumerate(){assert_eq!(a,b,"{name} pixel {},{}",i%(w*16),i/(w*16));}
   let bank=if name=="Custom_Map_Palettes"{0}else{8};let inks=config["colors"][name].as_object().unwrap();for(ink,c)in inks{let p=g.map.palette(bank)[ink.parse::<usize>().unwrap()];let c=c.as_array().unwrap();assert_eq!([p.r,p.g,p.b],[c[0].as_u64().unwrap()as u8,c[1].as_u64().unwrap()as u8,c[2].as_u64().unwrap()as u8]);}
   let initial=(0..640).map(|i|g.map.tile(i).map(|t|t.to_vec())).collect::<Vec<_>>();let mut native_changed=false;
   for _ in 0..80{g.tick_tileset_anims();for i in 0..640{if g.map.tile(i).map(|v|v.to_vec())!=initial[i as usize]{native_changed=true;}}for(ink,c)in inks{let p=g.map.palette(bank)[ink.parse::<usize>().unwrap()];let c=c.as_array().unwrap();assert_eq!([p.r,p.g,p.b],[c[0].as_u64().unwrap()as u8,c[1].as_u64().unwrap()as u8,c[2].as_u64().unwrap()as u8]);}}
   assert!(native_changed,"native indexed animation still advances on {name}");g.teleport(8,8);g.map_banner=None;let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut fb);fb.save_png(&out.join(format!("field-{name}.png"))).unwrap();
   if name=="Custom_Map_Palettes"{let a=&config["animation"];let tid=a["tile"].as_u64().unwrap()as u16;let key=a["key"].as_str().unwrap();assert!(g.tileset_anim_counters.contains_key(key));assert!(a["frames"].as_array().unwrap().iter().any(|v|v.as_array().unwrap().iter().map(|p|p.as_u64().unwrap()as u8).collect::<Vec<_>>()==g.map.tile(tid).unwrap().to_vec()));}
  }
  let control=GameMap::load("PalletTown").unwrap();let raw=std::fs::read(out.join("native-pallet-palettes.bin")).unwrap();for i in 0..16{let c=control.palette(0)[i];assert_eq!([c.r,c.g,c.b,c.a],raw[i*4..i*4+4]);}
 }
}
'''
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--ai',type=Path,required=True);p.add_argument('--manual-plan',type=Path);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;mr=model.ROOT;before=hashes(original);job=json.loads((a.ai/'result.json').read_text());seed=json.loads((a.ai/'fixture-plan.json').read_text());context=json.loads((a.ai/'context.json').read_text())
 with tempfile.TemporaryDirectory(prefix='studio-map-palettes-runtime-')as tmp:
  root=Path(tmp)/'firered';(root/'crates').mkdir(parents=True);shutil.copytree(original/'assets',root/'assets');shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));(root/'docs').symlink_to(original/'docs')
  for crate in ('firered-app','firered-data'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock');studio.ROOT=model.ROOT=root
  try:
   content.save_batch(content.preview(seed)['drafts']);proposal=content.preview(job['plan'],context);assert proposal['drafts']==job['proposal']['drafts'];content.save_batch(proposal['drafts'])
   if a.manual_plan:content.save_batch(content.preview(json.loads(a.manual_plan.read_text()))['drafts'])
   for name in ['Custom_Map_Palettes','Johto_Azalea_SlowpokeWell_B1F']:
    v=content.read_target('maps',name)['value'];url=model.preview(v['source_document'])['image']if v.get('source_document')else content.map_preview(name,v,dict(objects=[]));image=comp.decode(url);image.save(out/(name+'.png'));(out/(name+'.rgba')).write_bytes(image.tobytes())
   (out/'native-pallet-palettes.bin').write_bytes(studio.map_info('PalletTown')['palettes'].read_bytes())
   with(out/'export.log').open('w')as log:subprocess.run(['python3',str(root/'tools/studio_server.py'),'export'],cwd=root,stdout=log,stderr=subprocess.STDOUT,check=True)
   layer=studio.studio_layouts.entry(root,'Custom_Map_Palettes');colors={}
   import studio_map_palettes
   for name in ['Custom_Map_Palettes','Johto_Azalea_SlowpokeWell_B1F']:
    v=content.read_target('maps',name)['value'];data=studio_map_palettes.raw(studio.studio_tilesets.info(studio,studio.map_info(name),v));bank=0 if name.startswith('Custom_')else 8;colors[name]={str(i):list(data[bank*64+i*4:bank*64+i*4+3])for i in ([13,14]if bank==0 else[1,2])}
   (out/'config.json').write_text(json.dumps(dict(animation=layer['graphics']['animations'][0],colors=colors)));target=root/'crates/firered-app/src/game.rs';target.write_text(target.read_text()+TEST)
   with(out/'test.log').open('w')as log:r=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_map_palettes_runtime','--','--nocapture'],env={**os.environ,'CARGO_TARGET_DIR':str(original/'target/studio-dialogue-runtime'),'STUDIO_DIALOGUE_OUTPUT':str(out)},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original;model.ROOT=mr
 assert before==hashes(original);report=dict(passed=r.returncode==0,actual_model_proposal_saved_unchanged=True,manual_followup=bool(a.manual_plan),source_assets_unchanged=True,scope='Actual two-op palette patch: full ordinary/source map RGBA after source export, untouched native material control map, 80 native animation ticks with stable local palette overrides and authored animation preserved. Owned assets/tools/crates only.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));assert r.returncode==0
if __name__=='__main__':main()
