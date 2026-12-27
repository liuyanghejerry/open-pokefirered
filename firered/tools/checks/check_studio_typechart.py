"""Save a type chart through the browser, then compile its actual runtime effect."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,os,shutil,subprocess,tempfile,threading
from pathlib import Path
import firered_studio as studio
import studio_server as server

def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;old_server=server.ROOT;source=original/'assets/typechart.json';before=source.read_bytes()
    with tempfile.TemporaryDirectory(prefix='studio-typechart-') as temp:
        root=Path(temp);(root/'assets').mkdir();(root/'crates').mkdir()
        shutil.copytree(original/'crates/firered-data',root/'crates/firered-data');(root/'crates/firered-web').symlink_to(original/'crates/firered-web')
        manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
        for src in (original/'assets').iterdir():
            if src.name=='typechart.json':shutil.copy2(src,root/'assets'/src.name)
            else:(root/'assets'/src.name).symlink_to(src)
        for name in ('docs','scripts','tools'):(root/name).symlink_to(original/name)
        studio.ROOT=server.ROOT=root
        try:
            service=server.ThreadingHTTPServer(('127.0.0.1',0),server.Handler);thread=threading.Thread(target=service.serve_forever,daemon=True);thread.start()
            try:
                env=dict(os.environ,STUDIO_ISOLATED='1',STUDIO_URL='http://127.0.0.1:'+str(service.server_address[1]),TYPECHART_SCREENSHOT=str(out/'editor.png'))
                with (out/'browser.log').open('w') as log:subprocess.run(['node',str(original/'tools/tests/test_studio_typechart_browser.cjs')],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
            finally:service.shutdown();service.server_close();thread.join()
            saved=json.loads((root/'assets/typechart.json').read_text());assert ['TYPE_FIRE','TYPE_GRASS',5] in saved
            (out/'saved.json').write_text(json.dumps(saved,indent=2))
        finally:studio.ROOT=original;server.ROOT=old_server
        with (root/'crates/firered-data/src/battle.rs').open('a') as f:f.write('''
#[cfg(test)] mod studio_typechart_proof {
 use super::*;
 #[test] fn saved_type_row_changes_runtime_effectiveness() {
  let dex=crate::pokedex::Pokedex::load();let chart=TypeChart::load();
  let grass=Mon::new(&dex,"BULBASAUR",20,&["TACKLE"]);
  assert_eq!(chart.effectiveness(&dex,10,&grass),5);
  let water=Mon::new(&dex,"SQUIRTLE",20,&["TACKLE"]);
  assert_eq!(chart.effectiveness(&dex,10,&water),5);
  let normal=Mon::new(&dex,"RATTATA",20,&["TACKLE"]);
  assert_eq!(chart.effectiveness(&dex,10,&normal),10);
 }
}
''')
        env=dict(os.environ,CARGO_TARGET_DIR=str(original/'target/studio-trainer-runtime'))
        with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-data','--lib','studio_typechart_proof'],env=env,stdout=log,stderr=subprocess.STDOUT)
    assert source.read_bytes()==before
    report=dict(passed=result.returncode==0,source_unchanged=True,scope='Real browser edits FIRE→GRASS from 2x to half, undo/save/reload; compiled TypeChart loads saved rule and changes effectiveness while WATER/NORMAL remain unchanged. No new type or ability mechanism.')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));return result.returncode
if __name__=='__main__':raise SystemExit(main())
