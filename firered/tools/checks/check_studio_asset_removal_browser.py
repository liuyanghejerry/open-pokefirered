"""Run asset deletion UI against a real isolated Studio HTTP service."""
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
    digest=lambda:{n:hashlib.sha256((original/'assets'/n).read_bytes()).hexdigest() for n in ('item_icons.json','editor/tilesets.json')}
    before=digest()
    with tempfile.TemporaryDirectory(prefix='studio-native-icon-ui-') as tmp:
        root=Path(tmp);(root/'assets').mkdir()
        for src in (original/'assets').iterdir():
            if src.name=='editor':shutil.copytree(src,root/'assets/editor')
            elif src.name in ('item_icons.json','items.json'):shutil.copy2(src,root/'assets'/src.name)
            else:(root/'assets'/src.name).symlink_to(src)
        for name in ('crates','docs','tools'):(root/name).symlink_to(original/name)
        studio.ROOT=server.ROOT=root
        try:
            for id,name in [('remove_unused','Unused removal test'),('remove_bound','Bound removal test'),('remove_ai','AI removal test')]:
                proposal=content.preview(dict(operations=[dict(tool='assets.copy-resource',target=id,args_json=json.dumps(dict(table='items',id='POTION',sprite='icon',name=name)))]));content.save_batch(proposal['drafts'])
            icon_path=root/'assets/item_icons.json';icons=json.loads(icon_path.read_text());icons['items']['POTION']=studio_ow.name('remove_bound','icon');icons['items']['ANTIDOTE']=studio_ow.name('remove_ai','icon');icon_path.write_text(json.dumps(icons))
            service=server.ThreadingHTTPServer(('127.0.0.1',0),server.Handler);worker=threading.Thread(target=service.serve_forever,daemon=True);worker.start()
            try:
                env=dict(os.environ,STUDIO_ISOLATED='1',STUDIO_URL='http://127.0.0.1:'+str(service.server_address[1]),REMOVAL_SCREENSHOT=str(out/'editor.png'))
                with (out/'browser.log').open('w') as log:result=subprocess.run(['node',str(original/'tools/tests/test_studio_asset_removal_browser.cjs')],env=env,stdout=log,stderr=subprocess.STDOUT)
                record=studio.studio_assets.library(root);(out/'saved.json').write_text(json.dumps(record,ensure_ascii=False,indent=2))
            finally:service.shutdown();service.server_close();worker.join()
        finally:studio.ROOT=original;server.ROOT=original_server
    report=dict(passed=result.returncode==0,source_unchanged=before==digest(),scope='Real isolated HTTP service: manual cancel/delete/reference guard; assistant apply/undo/reload/save while pixel editor active. Only assistant generation mocked; preview and saves real')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));return result.returncode
if __name__=='__main__':raise SystemExit(main())
