"""Compile saved legacy-NPC identities and art in an owned disposable game."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
from check_studio_assistant_script_catalog import hashes

TEST=r'''
#[cfg(test)]mod studio_npc_identity_runtime {
 use super::*;
 #[test]fn original_numbering_scripts_and_bound_art_reach_the_game(){
  let mut game=FireRedGame::new("@MAP@").unwrap();
  let labels:Vec<&str>=vec!@LABELS@;let numbers:Vec<u16>=vec!@NUMBERS@;
  assert_eq!(game.npcs.len(),labels.len());
  for (label,number) in labels.iter().zip(numbers.iter()) {let npc=game.npcs.iter().find(|n|n.local_id.as_deref()==Some(*label)).unwrap();assert_eq!(npc.local_id_num,*number);}
  let first=game.npcs.iter().find(|n|n.local_id.as_deref()==Some(labels[0])).unwrap();
  assert_eq!((first.px,first.py),(112.0,80.0));assert_eq!(first.sprite_name,@GFX@);assert_eq!(first.script,@SCRIPT@);assert_eq!(first.text.as_deref(),Some(@TEXT@));
  game.camera.position=Vec2::new(0.0,0.0);
  let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,255));game.draw(&mut fb);
  let yellow=fb.data.chunks_exact(4).filter(|p|p[..3]==[255,255,0]).count();assert!(yellow>=128,"bound OW missing from actual frame: {yellow}");
  fb.save_png(&std::path::Path::new(&std::env::var("STUDIO_RUNTIME_OUT").unwrap()).join("saved-npc.png")).unwrap();
 }
}
'''

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--submitted',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);submitted=json.loads(a.submitted.read_text());drafts=submitted['drafts'];event=next(d for d in drafts if d['table']=='events');name=event['id'];rows=event['value']['objects'];first=rows[0]
 test=TEST.replace('@MAP@',name).replace('@LABELS@',json.dumps([n['local_id'] for n in rows])).replace('@NUMBERS@',json.dumps([n['object_id'] for n in rows])).replace('@GFX@',json.dumps(first['graphics_id'].removeprefix('OBJ_EVENT_GFX_').lower())).replace('@SCRIPT@',json.dumps(first['script'])).replace('@TEXT@',json.dumps(first['text']))
 with tempfile.TemporaryDirectory(prefix='studio-npc-runtime-') as tmp:
  root=Path(tmp);(root/'crates').mkdir();(root/'assets').mkdir()
  for crate in ('firered-data','firered-app'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','maps','johto'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in (*studio.studio_species.FILES,'items.json','item_icons.json','move_anims.json','trainers.json'):shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  for folder in ('tools','docs','scripts'):(root/folder).symlink_to(original/folder)
  studio.ROOT=root
  try:
   content.save_batch(drafts);file=root/'crates/firered-app/src/game.rs';file.write_text(file.read_text()+test)
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','--features','audio','studio_npc_identity_runtime','--','--nocapture'],env={**os.environ,'STUDIO_RUNTIME_OUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-audio-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 unchanged=before==hashes(original);report=dict(passed=result.returncode==0 and unchanged,source_assets_unchanged=unchanged,scope='Saved original Johto actors retain numbers/names/script/text; moved actor binds OW and appears in actual game draw.');(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
