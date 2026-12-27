"""Compile map lifecycle authoring in a disposable project, with an optional actual AI plan."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
from studio_operand_lifecycle_runtime_fixture import TEST
from check_studio_linked_runtime import digest as hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--proposal',type=Path,required=True);p.add_argument('--scene',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-operands-runtime-') as tmp:
  root=Path(tmp);(root/'crates').mkdir();(root/'assets').mkdir()
  for crate in ('firered-data','firered-app'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','maps'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in ('items.json','item_icons.json','trainers.json'):shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  for name in ('tools','docs','scripts'):(root/name).symlink_to(original/name)
  studio.ROOT=root
  try:
   content.save_batch(json.loads((a.scene/'base.json').read_text())['proposal']['drafts']);content.save_batch(content.preview(json.loads((a.scene/'input.json').read_text())['trainer_fixture'])['drafts']);proposal=json.loads(a.proposal.read_text());(out/'proposal.json').write_text(json.dumps(proposal,indent=2));content.save_batch(proposal['drafts'])
   file=root/'crates/firered-app/src/game.rs';file.write_text(file.read_text()+TEST)
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','--features','audio','studio_operand_lifecycle_runtime','--','--nocapture'],env={**os.environ,'CARGO_TARGET_DIR':str(original/'target/studio-audio-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 unchanged=before==hashes(original);report=dict(passed=result.returncode==0 and unchanged,source_assets_unchanged=unchanged,actual_codex_base=True,refinement_model_generated=False,scope='Actual Codex base plus exact UI-saved manual retirement refinement compiled: replaced NPC gift, retired custom BEN, native YOUNGSTER_BEN preserved.');(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
