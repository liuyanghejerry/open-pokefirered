import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,subprocess,threading
from pathlib import Path
import firered_studio as studio
import studio_server as server
from test_studio_trades import TradeTests

def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;old_server=server.ROOT;test=TradeTests();test.setUp();mail=test.root/'assets/ingame_trade_mail.json';raw=mail.read_bytes();mail.unlink();mail.write_bytes(raw);server.ROOT=test.root
    try:
        service=server.ThreadingHTTPServer(('127.0.0.1',0),server.Handler);thread=threading.Thread(target=service.serve_forever,daemon=True);thread.start()
        try:
            env=dict(os.environ,STUDIO_URL='http://127.0.0.1:'+str(service.server_address[1]),SHOP_SCREENSHOT=str(out/'editor.png'))
            with (out/'browser.log').open('w') as log:result=subprocess.run(['node',str(original/'tools/tests/test_studio_trades_browser.cjs')],env=env,stdout=log,stderr=subprocess.STDOUT)
        finally:service.shutdown();service.server_close();thread.join()
    finally:server.ROOT=old_server;test.tearDown()
    report=dict(passed=result.returncode==0,scope='Isolated real HTTP trade editor: requested/received species, nickname/OT name and gender, sheen, live resource previews, undo/save/reload; new trade creation, draft refresh recovery, real save and unused custom trade deletion; no save mocks')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));return result.returncode
if __name__=='__main__':raise SystemExit(main())
