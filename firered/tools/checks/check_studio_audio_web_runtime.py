"""Import a unique stereo music cue, compile an isolated MVP and inspect real Web Audio."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,functools,hashlib,http.server,json,os,shutil,subprocess,tempfile,threading
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
from test_studio_audio_import import args,op

def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;tracked=[original/'assets/editor/audio.json',original/'assets/editor/map-settings.json'];before={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in tracked}
    with tempfile.TemporaryDirectory(prefix='studio-audio-web-') as temp:
        root=Path(temp);(root/'crates').mkdir();(root/'assets').mkdir()
        for name in ('firered-app','firered-data','firered-web'):shutil.copytree(original/'crates'/name,root/'crates'/name,ignore=shutil.ignore_patterns('pkg','.pkg-*'))
        manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data","crates/firered-web"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
        for source in (original/'assets').iterdir():
            if source.name=='editor':shutil.copytree(source,root/'assets'/source.name)
            else:(root/'assets'/source.name).symlink_to(source)
        for name in ('tools','scripts','docs'):(root/name).symlink_to(original/name)
        studio.ROOT=root
        try:
            plan=content.preview(dict(operations=[op('audio.import','MUS_STUDIO_WEB_PROOF',**args()),op('map.settings','Johto_NewBarkTown',changes={'music':'MUS_STUDIO_WEB_PROOF'})]));content.save_batch(plan['drafts'])
        finally:studio.ROOT=original
        target=original/'target/studio-web-audio-runtime';env=dict(os.environ,CARGO_TARGET_DIR=str(target))
        with (out/'build.log').open('w') as log:
            subprocess.run(['cargo','build','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-web','--target','wasm32-unknown-unknown'],env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
            pkg=root/'pkg';subprocess.run(['wasm-bindgen','--target','web','--no-typescript','--out-dir',str(pkg),str(target/'wasm32-unknown-unknown/debug/firered_web.wasm')],stdout=log,stderr=subprocess.STDOUT,check=True)
        for file in ('index.html','game-audio.js','navigation-pointer.js'):shutil.copy2(root/'crates/firered-web/web'/file,pkg/file)
        server=http.server.ThreadingHTTPServer(('127.0.0.1',0),functools.partial(http.server.SimpleHTTPRequestHandler,directory=str(pkg)));thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
        try:
            with (out/'browser.log').open('w') as log:
                result=subprocess.run(['node',str(original/'tools/tests/test_web_audio_browser.cjs')],env=dict(os.environ),stdout=log,stderr=subprocess.STDOUT)
        finally:server.shutdown();server.server_close();thread.join()
    unchanged=all(hashlib.sha256(p.read_bytes()).hexdigest()==before[str(p)] for p in tracked)
    report=dict(passed=result.returncode==0 and unchanged,source_assets_unchanged=unchanged,scope='audio.import + map.settings saved in isolated project; compiled actual WASM starts on configured map; imported stereo sample signature verified in scheduled output and nonzero destination analyser; mute, gesture, page lifecycle verified.')
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
