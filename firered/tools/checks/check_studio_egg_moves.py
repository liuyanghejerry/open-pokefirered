"""Edit an egg pool in the real browser and verify actual egg creation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,os,shutil,subprocess,tempfile,threading
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_server as server

def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--ai-plan',type=Path);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;old_server=server.ROOT;sources=[original/'assets'/n for n in studio.studio_growth.FILES];before={p:p.read_bytes() for p in sources}
    with tempfile.TemporaryDirectory(prefix='studio-egg-moves-') as temp:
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
                    env=dict(os.environ,STUDIO_ISOLATED='1',STUDIO_URL='http://127.0.0.1:'+str(service.server_address[1]),EGG_SCREENSHOT=str(out/'editor.png'))
                    with (out/'browser.log').open('w') as log:subprocess.run(['node',str(original/'tools/tests/test_studio_egg_moves_browser.cjs')],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
                finally:service.shutdown();service.server_close();thread.join()
            saved=json.loads((root/'assets/egg_moves.json').read_text());assert saved['PICHU']==['SPLASH']
            old=json.loads(before[original/'assets/egg_moves.json']);assert {k:v for k,v in saved.items() if k!='PICHU'}=={k:v for k,v in old.items() if k!='PICHU'}
            (out/'saved-pool.json').write_text(json.dumps(saved['PICHU']))
        finally:studio.ROOT=original;server.ROOT=old_server
        with (root/'crates/firered-data/src/daycare.rs').open('a') as f:f.write("""
#[cfg(test)] mod studio_egg_pool_proof {
 use super::*;
 #[test] fn authored_pool_changes_actual_egg_moves() {
  let dex=Pokedex::load();let growth=Growth::load();let mut rng=EncounterRng::new(5);
  let mut mother=Mon::new(&dex,"PIKACHU",20,&["TACKLE"]);mother.female=Some(true);mother.ot_id=1;
  let mut father=Mon::new(&dex,"RAICHU",20,&["SPLASH","BIDE"]);father.female=Some(false);father.ot_id=2;
  let egg=make_egg(&dex,&growth,&mother,&father,&mut rng).expect("egg");
  assert_eq!(egg.species,"PICHU");assert!(egg.is_egg);
  assert!(egg.moves.iter().any(|(m,pp)|m=="SPLASH"&&*pp>0));
  assert!(!egg.moves.iter().any(|(m,_)|m=="BIDE"));assert!(egg.moves.len()<=4);
 }
}
""")
        env=dict(os.environ,CARGO_TARGET_DIR=str(original/'target/studio-trainer-runtime'))
        with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-data','--lib','studio_egg_pool_proof'],env=env,stdout=log,stderr=subprocess.STDOUT)
    assert all(p.read_bytes()==raw for p,raw in before.items())
    report=dict(passed=result.returncode==0,source_unchanged=True,actual_codex_plan=bool(args.ai_plan),scope='Real browser changes PICHU egg pool to SPLASH, undo/save/reload, preserves other species. Compiled daycare make_egg creates PICHU inheriting SPLASH and no longer BIDE. Full overworld daycare interaction and hatch animation not exercised.')
    if args.ai_plan:report['scope']='Original real Codex growth.replace plan saves unchanged in isolation. Compiled daycare make_egg inherits SPLASH and excludes removed BIDE; other species pools preserved. Full overworld daycare interaction and hatch animation not exercised.'
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));return result.returncode
if __name__=='__main__':raise SystemExit(main())
