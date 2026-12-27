"""Compile exact saved browser animation programs and check actual VM frames and particles."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
TEST=r"""
#[cfg(test)] mod studio_animation_program_runtime {
 use super::*;
 fn run(db:&firered_data::move_anims::MoveAnimsDb,player:bool,doubles:bool)->(u32,Vec<(u32,i32,i32)>,usize,Vec<(i32,u32)>,std::collections::BTreeSet<String>){
  let mut a=MoveAnim::new(db,"TACKLE",player,!player,0).unwrap();
  if doubles {a.set_doubles(if player {0}else{3},if player {1}else{2},["CHARMANDER".into(),"RATTATA".into(),"PIDGEY".into(),"MEOWTH".into()]);}
  let mut templates=std::collections::BTreeSet::new();let mut max_sprites=0;let mut waits=Vec::new();let mut pending:Option<(u32,i32)>=None;
  while !a.is_done()&&a.frame<1000 {
   if matches!(a.callback,Callback::Run) {if let Some((started,n))=pending.take(){assert_eq!(a.frame-started,n as u32+1);waits.push((n,a.frame-started+1));}}
   let prior=(a.entry_name.clone(),a.pc);a.tick();max_sprites=max_sprites.max(a.sprites().len());for sprite in a.sprites(){templates.insert(sprite.template.clone());}
   if matches!(a.callback,Callback::WaitFrames)&&prior!=(a.entry_name.clone(),a.pc)&&a.pc>0&&a.entry[a.pc-1].op()=="delay" {pending=Some((a.frame,a.entry[a.pc-1].arg(0)));}
  }
  assert!(a.is_done());(a.frame,a.sfx_log.iter().map(|e|(e.frame,e.song,e.pan)).collect(),max_sprites,waits,templates)
 }
 #[test] fn saved_program_executes_with_exact_timing_and_native_restore(){
  let out=std::path::PathBuf::from(std::env::var("STUDIO_RUNTIME_OUT").unwrap());
  let native:firered_data::move_anims::MoveAnimsDb=serde_json::from_slice(&std::fs::read(out.join("native-anims.json")).unwrap()).unwrap();
  let saved=firered_data::move_anims::MoveAnimsDb::shared();
  assert!(saved.moves["TACKLE"].entry.starts_with("StudioAnim_"));
  assert_eq!(saved.script_for("SCRATCH"),native.script_for("SCRATCH"));
  for player in [true,false] {for doubles in [false,true] {
   let (nf,ns,nmax,nwaits,ntemplates)=run(&native,player,doubles);let (sf,ss,smax,swaits,stemplates)=run(saved,player,doubles);
   assert_eq!(nwaits,vec![(6,8)]);assert_eq!(swaits,vec![(9,11),(1,3),(7,9)]);
   // End waits for the SE already playing; both added pauses finish before its tail.
   assert_eq!(sf,nf+3,"native {nf}, custom {sf}, player={player}, doubles={doubles}");
   assert_eq!(ss.len(),ns.len());assert!(!ss.is_empty());
   for (a,b) in ss.iter().zip(&ns){assert_eq!(a.0,b.0+3);assert_eq!((a.1,a.2),(b.1,b.2));}
   // Three extra launch-delay frames separate lunge and impact rather than overlapping.
   assert_eq!((nmax,smax),(2,1));assert_eq!(ntemplates,stemplates);
   assert_eq!(stemplates,["gHorizontalLungeSpriteTemplate".to_string(),"gBasicHitSplatSpriteTemplate".to_string()].into_iter().collect());
   println!("player={player} doubles={doubles}: native={nf} custom={sf} waits={swaits:?} sounds={ss:?} particles={stemplates:?}");
  }}
 }
}
"""
from check_studio_assistant_script_catalog import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--proposal',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-operands-runtime-') as tmp:
  root=Path(tmp);(root/'crates').mkdir();(root/'assets').mkdir()
  for crate in ('firered-data','firered-app'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','maps'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in (*studio.studio_species.FILES,'items.json','item_icons.json','move_anims.json','trainers.json'):shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  for name in ('tools','docs','scripts'):(root/name).symlink_to(original/name)
  studio.ROOT=root
  try:
   finals=json.loads(a.proposal.read_text());drafts=[]
   for table in ('move-animations',):
    for id,value in finals[table].items():
     record=content.read_target(table,id);drafts.append(dict(table=table,id=id,value=value,revision=record['revision']))
   shutil.copy2(root/'assets/move_anims.json',out/'native-anims.json')
   (out/'proposal.json').write_text(json.dumps(dict(drafts=drafts),indent=2));content.save_batch(drafts)
   file=root/'crates/firered-app/src/move_anim.rs';file.write_text(file.read_text()+TEST)
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','--features','audio','studio_animation_program_runtime','--','--nocapture'],env={**os.environ,'STUDIO_RUNTIME_OUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-audio-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 unchanged=before==hashes(original);report=dict(passed=result.returncode==0 and unchanged,source_assets_unchanged=unchanged,actual_codex=True,manual_refinement=True,scope='Exact browser animation programs compiled: native SCRATCH restored, custom TACKLE executes particles and SFX with exact delay handoff spans, +3 final frames and +3 sound timing across both attacker sides in single/double interpreter contexts.');(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
