"""Compile map lifecycle authoring in a disposable project, with an optional actual AI plan."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
def runtime_test(finals):
 return TEST.replace('@HP@',str(finals['species']['value']['base_hp'])).replace('@BITS@',json.dumps(finals['species']['value']['tmhm'])).replace('@MACHINES@',json.dumps(finals['growth']['value']['machines'])).replace('@HEIGHT@',str(finals['dex']['value']['height']))
TEST=r"""
#[cfg(test)]mod studio_species_linked_save_runtime {
 use super::*;
 #[test]fn linked_stats_progression_and_dex_reach_the_game(){
  let g=FireRedGame::new("PalletTown").unwrap();
  let species=g.pokedex.species("RATTATA").unwrap();
  assert_eq!(species.base_hp,@HP@);assert_eq!(species.tmhm,Some(@BITS@));
  let growth=firered_data::Growth::load();
  assert_eq!(growth.exp_for_level("RATTATA",20),6400);
  let machines:Vec<u8>=vec!@MACHINES@;
  for n in 1..=58 {assert_eq!(growth.can_learn_machine("RATTATA",n),machines.contains(&n));}
  assert_eq!(firered_data::DexEntries::load().get("RATTATA").unwrap().height,@HEIGHT@);
 }
}
"""
from check_studio_assistant_script_catalog import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--proposal',type=Path,required=True);p.add_argument('--records',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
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
   proposal=json.loads(a.proposal.read_text());finals=json.loads(a.records.read_text());
   for d in proposal['drafts']:d['value']=finals[d['table']]['value']
   (out/'proposal.json').write_text(json.dumps(proposal,indent=2));content.save_batch(proposal['drafts'])
   file=root/'crates/firered-app/src/game.rs';file.write_text(file.read_text()+runtime_test(finals))
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','--features','audio','studio_species_linked_save_runtime','--','--nocapture'],env={**os.environ,'STUDIO_RUNTIME_OUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-audio-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 unchanged=before==hashes(original);report=dict(passed=result.returncode==0 and unchanged,source_assets_unchanged=unchanged,model_called=False,scope='Final browser species/growth/dex values compiled: game loads refined HP, consistent TM bitmaps/lists, fast experience curve and dex height.');(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
