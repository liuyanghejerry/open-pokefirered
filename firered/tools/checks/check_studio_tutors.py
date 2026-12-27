"""Edit tutor compatibility and verify the compiled runtime lookup."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,os,shutil,subprocess,tempfile,threading
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_server as server

def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--ai-plan',type=Path);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;old_server=server.ROOT;sources=[original/'assets'/n for n in studio.studio_growth.FILES];before={p:p.read_bytes() for p in sources}
    with tempfile.TemporaryDirectory(prefix='studio-tutors-') as temp:
        root=Path(temp);(root/'assets').mkdir();(root/'crates').mkdir()
        shutil.copytree(original/'crates/firered-data',root/'crates/firered-data');(root/'crates/firered-web').symlink_to(original/'crates/firered-web')
        manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
        for src in (original/'assets').iterdir():
            if src.name in studio.studio_growth.FILES:shutil.copy2(src,root/'assets'/src.name)
            else:(root/'assets'/src.name).symlink_to(src)
        for name in ('docs','scripts','tools'):(root/name).symlink_to(original/name)
        studio.ROOT=server.ROOT=root
        try:
            if args.ai_plan:
                supplied=json.loads(args.ai_plan.read_text());plan=supplied.get('plan',supplied)
                content.save_batch(content.preview(plan)['drafts']);(out/'plan.json').write_text(json.dumps(plan,ensure_ascii=False,indent=2))
            else:
                service=server.ThreadingHTTPServer(('127.0.0.1',0),server.Handler);thread=threading.Thread(target=service.serve_forever,daemon=True);thread.start()
                try:
                    env=dict(os.environ,STUDIO_ISOLATED='1',STUDIO_URL='http://127.0.0.1:'+str(service.server_address[1]),TUTOR_SCREENSHOT=str(out/'editor.png'))
                    with (out/'browser.log').open('w') as log:subprocess.run(['node',str(original/'tools/tests/test_studio_tutors_browser.cjs')],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
                finally:service.shutdown();service.server_close();thread.join()
            saved=json.loads((root/'assets/tutor_learnsets.json').read_text());assert saved['learnsets']['BULBASAUR']==(1<<0)|(1<<15)
            old=json.loads(before[original/'assets/tutor_learnsets.json']);old['learnsets']['BULBASAUR']=saved['learnsets']['BULBASAUR'];assert saved==old
            (out/'saved-tutors.json').write_text(json.dumps([0,15]))
        finally:studio.ROOT=original;server.ROOT=old_server
        with (root/'crates/firered-data/src/tutor_learnsets.rs').open('a') as f:f.write("""
#[cfg(test)] mod studio_tutors_proof {
 use super::*;
 #[test] fn authored_tutors_change_runtime_compatibility() {
  let db=TutorDb::load();
  assert!(db.can_learn("BULBASAUR",0));assert!(db.can_learn("BULBASAUR",15));
  assert!(!db.can_learn("BULBASAUR",1));assert!(!db.can_learn("BULBASAUR",14));
  assert!(db.can_learn("VENUSAUR",15));assert!(db.can_learn("BLASTOISE",17));
  assert!(!db.can_learn("BULBASAUR",32));assert!(!db.can_learn("BULBASAUR",255));
 }
}
""")
        env=dict(os.environ,CARGO_TARGET_DIR=str(original/'target/studio-trainer-runtime'))
        with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-data','--lib','studio_tutors_proof'],env=env,stdout=log,stderr=subprocess.STDOUT)
    assert all(p.read_bytes()==raw for p,raw in before.items())
    report=dict(passed=result.returncode==0,source_unchanged=True,actual_codex_plan=bool(args.ai_plan),scope='Saved BULBASAUR tutor compatibility [0,15]; runtime TutorDb permits MEGA_PUNCH and FRENZY_PLANT, rejects removed regular choices and invalid IDs, preserves other species. Full tutor NPC conversation not exercised. Browser edit/undo/save/reload performed unless ai-plan supplied.')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));return result.returncode
if __name__=='__main__':raise SystemExit(main())
