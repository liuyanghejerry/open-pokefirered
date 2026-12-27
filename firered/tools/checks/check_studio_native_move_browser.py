"""Run native move animation UI against a real isolated Studio HTTP service."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,os,shutil,subprocess,tempfile,threading
from pathlib import Path
import firered_studio as studio
import studio_server as server
import studio_content_tools as content
import studio_ow

def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;original_server=server.ROOT
    digest=lambda:{n:hashlib.sha256((original/'assets'/n).read_bytes()).hexdigest() for n in ('pokedex.json','move_anims.json')}
    before=digest()
    with tempfile.TemporaryDirectory(prefix='studio-native-icon-ui-') as tmp:
        root=Path(tmp);(root/'assets').mkdir()
        for src in (original/'assets').iterdir():
            if src.name=='editor':shutil.copytree(src,root/'assets/editor')
            elif src.name in ('pokedex.json','move_anims.json'):shutil.copy2(src,root/'assets'/src.name)
            else:(root/'assets'/src.name).symlink_to(src)
        for name in ('crates','docs','tools'):(root/name).symlink_to(original/name)
        studio.ROOT=server.ROOT=root
        try:
            service=server.ThreadingHTTPServer(('127.0.0.1',0),server.Handler);worker=threading.Thread(target=service.serve_forever,daemon=True);worker.start()
            try:
                env=dict(os.environ,STUDIO_ISOLATED='1',STUDIO_URL='http://127.0.0.1:'+str(service.server_address[1]),MOVE_SCREENSHOT=str(out/'editor.png'))
                with (out/'browser.log').open('w') as log:result=subprocess.run(['node',str(original/'tools/tests/test_studio_native_move_browser.cjs')],env=env,stdout=log,stderr=subprocess.STDOUT)
                record=studio.read_record('moves','TACKLE');(out/'saved.json').write_text(json.dumps(record,ensure_ascii=False,indent=2))
            finally:service.shutdown();service.server_close();worker.join()
        finally:studio.ROOT=original;server.ROOT=original_server
    report=dict(passed=result.returncode==0,source_unchanged=before==digest(),scope='Real isolated HTTP service: native move animation selection, preview, save/reload and restoration, all other fields preserved; no response mocks')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));return result.returncode
if __name__=='__main__':raise SystemExit(main())
