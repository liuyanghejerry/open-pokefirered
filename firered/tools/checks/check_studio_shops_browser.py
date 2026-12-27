import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,subprocess,threading
from pathlib import Path
import firered_studio as studio
import studio_server as server
from test_studio_dialogue import DialogueTests

def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;old_server=server.ROOT;test=DialogueTests();test.setUp();server.ROOT=test.root
    try:
        service=server.ThreadingHTTPServer(('127.0.0.1',0),server.Handler);thread=threading.Thread(target=service.serve_forever,daemon=True);thread.start()
        try:
            env=dict(os.environ,STUDIO_URL='http://127.0.0.1:'+str(service.server_address[1]),SHOP_SCREENSHOT=str(out/'editor.png'))
            with (out/'browser.log').open('w') as log:result=subprocess.run(['node',str(original/'tools/tests/test_studio_shops_browser.cjs')],env=env,stdout=log,stderr=subprocess.STDOUT)
        finally:service.shutdown();service.server_close();thread.join()
    finally:server.ROOT=old_server;test.tearDown()
    report=dict(passed=result.returncode==0,scope='Isolated actual HTTP/browser inventory creation, item add/remove/reorder, undo, NPC script proposal apply/save and reload, unused inventory delete/undo/save, referenced deletion rejection; no provider or save mocks')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));return result.returncode
if __name__=='__main__':raise SystemExit(main())
