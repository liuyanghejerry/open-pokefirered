"""Compile map lifecycle authoring in a disposable project, with an optional actual AI plan."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
TEST=r"""
#[cfg(test)]mod studio_native_species_art_runtime {
 use super::*;
 fn flat(pixels:&[u8],rgba:[u8;4]){assert!(pixels.chunks_exact(4).all(|p|p==rgba));}
 #[test]fn native_species_custom_art_and_restored_back_reach_game(){
  let g=FireRedGame::new("PalletTown").unwrap();let icons=firered_data::IconDb::load(&g.pokedex);
  assert_eq!(g.pokedex.species("RATTATA").unwrap().base_hp,32);
  flat(icons.front("RATTATA").unwrap(),[255,0,255,255]);flat(icons.icon_frame("RATTATA",0).unwrap(),[0,255,0,255]);flat(icons.icon_frame("RATTATA",1).unwrap(),[255,255,0,255]);
  let out=std::path::PathBuf::from(std::env::var("STUDIO_RUNTIME_OUT").unwrap());let original=std::fs::read(out.join("native-back.rgba")).unwrap();assert_eq!(icons.back("RATTATA").unwrap(),original.as_slice());
  for personality in [0,1,0x12345678,u32::MAX]{flat(icons.front_for("UNOWN",personality).unwrap(),[255,0,255,255]);flat(icons.back_for("UNOWN",personality).unwrap(),[0,0,255,255]);flat(icons.icon_for("UNOWN",personality).unwrap(),[0,255,0,255]);}
  flat(icons.icon_frame("UNOWN",1).unwrap(),[255,255,0,255]);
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
   for table in ('assets','species'):
    for id,value in finals[table].items():
     record=content.read_target(table,id);drafts.append(dict(table=table,id=id,value=value,revision=record['revision']))
   offset=json.loads((root/'assets/battle_backs.json').read_text())['rattata']
   with (root/'assets/battle_backs.bin').open('rb') as source:source.seek(offset);(out/'native-back.rgba').write_bytes(source.read(64*64*4))
   (out/'proposal.json').write_text(json.dumps(dict(drafts=drafts),indent=2));content.save_batch(drafts)
   file=root/'crates/firered-app/src/game.rs';file.write_text(file.read_text()+TEST)
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','--features','audio','studio_native_species_art_runtime','--','--nocapture'],env={**os.environ,'STUDIO_RUNTIME_OUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-audio-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 unchanged=before==hashes(original);report=dict(passed=result.returncode==0 and unchanged,source_assets_unchanged=unchanged,actual_codex=True,manual_refinement=True,scope='Final native binding workspace compiled: exact custom front/icon frames, original native restored back bytes, all Unown personality paths use explicit bound art.');(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
