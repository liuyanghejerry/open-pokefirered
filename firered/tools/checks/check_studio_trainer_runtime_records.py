#!/usr/bin/env python3
"""Compile an isolated saved Studio trainer through the real runtime database."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content

def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--output',type=Path,required=True);parser.add_argument('--custom-art',action='store_true');args=parser.parse_args()
    output=args.output.resolve();output.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;source=original/'assets/trainers.json';before=hashlib.sha256(source.read_bytes()).hexdigest()
    with tempfile.TemporaryDirectory(prefix='studio-trainer-runtime-') as tmp:
        root=Path(tmp);(root/'crates').mkdir();(root/'assets').mkdir()
        shutil.copytree(original/'crates/firered-data',root/'crates/firered-data')
        manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
        for src in (original/'assets').iterdir():
            if src.name=='editor' and args.custom_art:shutil.copytree(src,root/'assets/editor')
            elif src.name=='trainers.json':shutil.copy2(src,root/'assets'/src.name)
            else:(root/'assets'/src.name).symlink_to(src)
        for name in ('docs','scripts','tools'):(root/name).symlink_to(original/name)
        studio.ROOT=root
        try:
            proposal=content.preview(dict(operations=[dict(tool='trainer.create',target='Custom_Runtime_Trainer',args_json=json.dumps(dict(template='LEADER_BROCK',name='ALEX',party=[dict(species='PIKACHU',level=25,iv=255,moves=['THUNDER_SHOCK']),dict(species='BULBASAUR',level=12,iv=0,moves=[])])))]))
            if args.custom_art:
                import studio_ow
                raw=(original/'assets/trainer_pics/hiker_front_pic.bin').read_bytes()
                pixels=[tuple(raw[i:i+4]) for i in range(0,len(raw),4)];colors=sorted({p[:3] for p in pixels if p[3]});assert len(colors)<=15
                palette=['#000000']+['#%02x%02x%02x'%c for c in colors];palette+=['#000000']*(16-len(palette))
                indices=[0 if not p[3] else colors.index(p[:3])+1 for p in pixels]
                bundle=dict(version=1,id='trainer_runtime_art',name='Runtime Hiker',palette=palette,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='portrait',name='Portrait',width=64,height=64,frames=[indices])])
                art=content.preview(dict(operations=[dict(tool='assets.replace',target=bundle['id'],args_json=json.dumps(dict(value=bundle)))]))
                # Compose the pending new trainer and art into one review/save batch.
                proposal=content.preview(dict(operations=[dict(tool='trainer.bind-art',target='Custom_Runtime_Trainer',args_json=json.dumps(dict(asset=bundle['id'],sprite='portrait')))]),dict(drafts=proposal['drafts']+art['drafts']))
                (output/'portrait.rgba').write_bytes(raw)
            rename=content.preview(dict(operations=[dict(tool='record.patch',target='trainers:YOUNGSTER_BEN',args_json=json.dumps(dict(path=['name'],value='ALEX')))]))
            content.save_batch(proposal['drafts']+rename['drafts'])
        finally:studio.ROOT=original
        (output/'proposal.json').write_text(json.dumps(proposal,ensure_ascii=False,indent=2))
        path=root/'crates/firered-data/src/trainers.rs'
        with path.open('a') as f:f.write('''
#[cfg(test)] mod studio_new_trainer_proof {
 use super::*;
 #[test] fn saved_trainer_builds_playable_party() {
  let db=TrainerDb::load();assert_eq!(db.get("YOUNGSTER_BEN").unwrap().name,"ALEX");let t=db.get("Custom_Runtime_Trainer").unwrap();
  assert_eq!(t.name,"ALEX");assert_eq!(t.party.len(),2);
  assert_eq!(t.party[0].species,"PIKACHU");assert_eq!(t.party[0].level,25);
  let dex=crate::pokedex::Pokedex::load();let party=db.build_party(&dex,"Custom_Runtime_Trainer");
  assert_eq!(party.len(),2);assert!(!party[0].moves.is_empty());assert!(!party[1].moves.is_empty());
  assert_eq!(db.get("LEADER_BROCK").unwrap().party[0].species,"GEODUDE");
 }
}
''')
        if args.custom_art:
            with path.open('a') as f:f.write('''
#[cfg(test)] mod studio_trainer_art_proof {
 #[test] fn saved_custom_portrait_reaches_battle_lookup() {
  let db=super::TrainerDb::load();let t=db.get("Custom_Runtime_Trainer").unwrap();
  let pic=crate::battle_bg::trainer_pic(t.pic.as_deref().unwrap()).unwrap();
  assert_eq!((pic.width,pic.height),(64,64));
  let native=crate::battle_bg::trainer_pic("TRAINER_PIC_HIKER").unwrap();
  // Compare visible pixels; palette-zero RGB is intentionally normalized.
  assert_eq!(pic.pixels.len(),native.pixels.len());
  for (a,b) in pic.pixels.chunks_exact(4).zip(native.pixels.chunks_exact(4)) {
   assert_eq!(a[3],b[3]);if a[3]!=0 {assert_eq!(a,b);}
  }
 }
}
''')
        env=dict(os.environ,CARGO_TARGET_DIR=str(original/'target/studio-trainer-runtime'))
        with (output/'test.log').open('w') as log:
            result=subprocess.run(['cargo','test','--manifest-path',str(root/'Cargo.toml'),'-p','firered-data','--lib','--offline','studio_trainer_art_proof' if args.custom_art else 'studio_new_trainer_proof'],stdout=log,stderr=subprocess.STDOUT,env=env)
        report=dict(passed=result.returncode==0,source_unchanged=hashlib.sha256(source.read_bytes()).hexdigest()==before,custom_art=args.custom_art,scope='Create/save trainer and native trainer display-name patch, optional custom portrait battle lookup;  real TrainerDb loading and battle party construction, explicit and level-up moves; not a full battle playtest')
        (output/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));return result.returncode
if __name__=='__main__':raise SystemExit(main())
