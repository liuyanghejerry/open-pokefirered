#!/usr/bin/env python3
"""Save an isolated item/icon batch, then compile and verify real ItemDb lookup."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content

def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--output',type=Path,required=True);args=parser.parse_args()
    output=args.output.resolve();output.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT
    tracked=['assets/items.json','assets/item_icons.json','assets/editor/tilesets.json']
    digest=lambda:{p:hashlib.sha256((original/p).read_bytes()).hexdigest() for p in tracked}
    before=digest()
    with tempfile.TemporaryDirectory(prefix='studio-item-runtime-') as tmp:
        root=Path(tmp);(root/'crates').mkdir();(root/'assets').mkdir()
        shutil.copytree(original/'crates/firered-data',root/'crates/firered-data')
        manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
        for src in (original/'assets').iterdir():
            if src.name=='editor':shutil.copytree(src,root/'assets/editor')
            elif src.name in ('items.json','item_icons.json'):shutil.copy2(src,root/'assets'/src.name)
            else:(root/'assets'/src.name).symlink_to(src)
        for name in ('docs','scripts','tools'):(root/name).symlink_to(original/name)
        studio.ROOT=root
        try:
            operations=[dict(tool='assets.copy-resource',target='runtime_item_art',args_json=json.dumps(dict(table='items',id='POTION',card=0,sprite='icon'))),dict(tool='item.create',target='ART_RUNTIME_POTION',args_json=json.dumps(dict(template='POTION',changes=dict(heal=35)))),dict(tool='item.bind-art',target='ART_RUNTIME_POTION',args_json=json.dumps(dict(asset='runtime_item_art',sprite='icon')))]
            operations.append(dict(tool='item.bind-art',target='ANTIDOTE',args_json=json.dumps(dict(asset='runtime_item_art',sprite='icon'))))
            proposal=content.preview(dict(operations=operations));content.save_batch(proposal['drafts'])
            (output/'record.json').write_text(json.dumps(studio.read_record('items','ART_RUNTIME_POTION'),ensure_ascii=False,indent=2))
        finally:studio.ROOT=original
        (output/'proposal.json').write_text(json.dumps(proposal,ensure_ascii=False,indent=2))
        with (root/'crates/firered-data/src/items.rs').open('a') as f:f.write('''
#[cfg(test)] mod studio_item_art_saved_proof {
 use super::*;
 #[test] fn saved_item_icon_matches_native_source_and_keeps_behavior() {
  let db=ItemDb::load();let item=db.get("ART_RUNTIME_POTION").unwrap();
  assert_eq!(item.heal,Some(35));assert_eq!(db.behavior_name("ART_RUNTIME_POTION"),"POTION");
  let custom=db.icon("ART_RUNTIME_POTION").unwrap();let native=db.icon("POTION").unwrap();
  let mut visible=0;
  for y in 0..24 {for x in 0..24 {assert_eq!(custom.pixel(x,y),native.pixel(x,y));if custom.pixel(x,y).is_some(){visible+=1;}}}
  assert!(visible>100);assert!(db.cancel_icon().is_some());
  let replaced=db.icon("ANTIDOTE").unwrap();
  assert_eq!(db.get("ANTIDOTE").unwrap().cures.as_deref(),Some("POISON"));
  assert_eq!(db.behavior_name("ANTIDOTE"),"ANTIDOTE");
  for y in 0..24 {for x in 0..24 {assert_eq!(replaced.pixel(x,y),native.pixel(x,y));}}
 }
}
''')
        env=dict(os.environ,CARGO_TARGET_DIR=str(original/'target/studio-trainer-runtime'))
        with (output/'test.log').open('w') as log:
            result=subprocess.run(['cargo','test','--manifest-path',str(root/'Cargo.toml'),'-p','firered-data','--lib','--offline','studio_item_art_saved_proof'],stdout=log,stderr=subprocess.STDOUT,env=env)
    report=dict(passed=result.returncode==0,source_unchanged=before==digest(),scope='Real saved ItemDb icon lookup for custom item and native ANTIDOTE replacement, all 576 pixels, original cure behavior and cancel icon; not a rendered bag playtest')
    (output/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));return result.returncode
if __name__=='__main__':raise SystemExit(main())
