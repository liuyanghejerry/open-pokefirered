"""Compile a supplied credits-camera proposal in an owned game."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_credits_timeline_preview as preview
import studio_cave_model as model
from check_studio_assistant_script_catalog import hashes

import studio_credits_timeline_runtime_fixture as fixture

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--plan',type=Path,required=True);p.add_argument('--context',type=Path);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original);supplied=json.loads(a.plan.read_text());plan=supplied.get('plan',supplied);context=json.loads(a.context.read_text()) if a.context else None
 with tempfile.TemporaryDirectory(prefix='studio-credits-camera-runtime-') as tmp:
  root=Path(tmp)/'firered';(root/'crates').mkdir(parents=True);(root/'assets').mkdir()
  for name in ('firered-data','firered-app'):shutil.copytree(original/'crates'/name,root/'crates'/name)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
  # Source-cave export rebuilds shared art and generated Rust metadata. Own all
  # assets, tools and both crates before saving or running that compiler.
  shutil.copytree(original/'assets',root/'assets',dirs_exist_ok=True)
  shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
  (root/'docs').symlink_to(original/'docs');studio.ROOT=root;model_root=model.ROOT;model.ROOT=root
  try:
   drafts=content.preview(plan,context)['drafts']
   if context is not None and 'proposal' in supplied:assert drafts==supplied['proposal']['drafts'],'runtime must save the exact reviewed proposal'
   timeline=next((d['value'] for d in drafts if d['table']=='credits-timeline'),studio.read_record('credits-timeline','overview')['value'])
   resources=preview.Resources(studio,dict(drafts=drafts));pending=[preview.frame(studio,timeline,i,0,resources=resources).tobytes() for i in range(len(timeline['commands']))]
   if drafts:content.save_batch(drafts)
   exported=any(d['table']=='maps' and isinstance(d['value'],dict) and d['value'].get('source_document') for d in drafts)
   if exported:
    with (out/'export.log').open('w') as log:subprocess.run(['python3',str(root/'tools/studio_server.py'),'export'],cwd=root,stdout=log,stderr=subprocess.STDOUT,check=True)
   resources=preview.Resources(studio);saved=[preview.frame(studio,timeline,i,0,resources=resources).tobytes() for i in range(len(timeline['commands']))];assert pending==saved,'saved/exported frames differ from reviewed workspace'
   fixture.expected(studio,out);details=dict(samples=len(json.loads((out/'cases.json').read_text())));target=root/'crates/firered-app/src/game.rs';target.write_text(target.read_text()+fixture.TEST)
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_authored_dialogue_runtime_credits_timeline','--','--nocapture'],env={**os.environ,'STUDIO_DIALOGUE_OUTPUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-dialogue-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original;model.ROOT=model_root
 assert before==hashes(original)
 report=dict(passed=result.returncode==0,unchanged_supplied_plan=True,workspace_context=bool(context),linked_targets=len(drafts),plan_operations=len(plan['operations']),source_assets_unchanged=True,source_cave_exported=exported,draft_saved_pixels_identical=True,scope='Actual saved credits renderer compared pixel-by-pixel with editor frames, task progression, wait/skip, no shot-map world mutation and field return.',**details)
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));assert result.returncode==0
if __name__=='__main__':main()
