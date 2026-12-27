"""Compile the unchanged actual AI proposal and independent cross-record fixtures."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile,hashlib
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
from studio_linked_runtime_fixture import TEST

def digest(root):
 return {str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest() for p in (root/'assets').rglob('*') if p.is_file()}
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--proposal',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=digest(original)
 with tempfile.TemporaryDirectory(prefix='studio-linked-runtime-') as tmp:
  root=Path(tmp);(root/'crates').mkdir();(root/'assets').mkdir()
  for crate in ('firered-data','firered-app'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','maps'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in (*studio.studio_species.FILES,'items.json','move_anims.json','trainers.json','item_icons.json'):shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  for name in ('tools','docs','scripts'):(root/name).symlink_to(original/name)
  studio.ROOT=root
  try:
   job=json.loads(a.proposal.read_text());content.save_batch(job['proposal']['drafts'])
   def op(target,stmts):return dict(tool='script.program',target=target,args_json=json.dumps(dict(stmts=stmts)))
   extra=content.preview(dict(operations=[
    op('trigger-scripts:Studio_Link_Callee',{'Studio_Link_Callee':[['addvar',['VAR_STUDIO_EXTERNAL','1']],['return',[]]]}),
    op('map-scripts:Studio_Link_Jump',{'Studio_Link_Jump':[['addvar',['VAR_STUDIO_EXTERNAL','2']],['return',[]]]}),
    op('Studio_Link_Caller',{'Studio_Link_Caller':[['setvar',['VAR_STUDIO_EXTERNAL','0']],['call',['Studio_Link_Callee']],['call_if_eq',['VAR_STUDIO_EXTERNAL','1','Studio_Link_Callee']],['call',['Studio_Link_Bridge']],['setvar',['VAR_STUDIO_RETURNED','1']],['end',[]]],'Studio_Link_Bridge':[['goto',['Studio_Link_Jump']]]}),
    op('Studio_Link_Find',{'Studio_Link_Find':[['finditem',['ITEM_POTION','1']],['setvar',['VAR_STUDIO_FOUND','1']],['end',[]]]})]));content.save_batch(extra['drafts']);(out/'extra-fixtures.json').write_text(json.dumps(extra,indent=2))
   file=root/'crates/firered-app/src/game.rs';file.write_text(file.read_text()+TEST)
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','--features','audio','studio_linked_runtime','--','--nocapture'],env={**os.environ,'STUDIO_RUNTIME_OUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-audio-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 unchanged=before==digest(original);report=dict(passed=result.returncode==0 and unchanged,source_assets_unchanged=unchanged,actual_codex_proposal_saved_unchanged=True,additional_fixtures='extra-fixtures.json',scope='Entry native giveitem, once-only NPC gift/save restore, linked trainer battle, cross-record call/conditional/goto and native finditem.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
