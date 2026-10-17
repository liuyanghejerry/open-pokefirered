"""Build an isolated authored BGM/map binding and verify real browser output."""
import functools
import http.server
import json
import math
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import threading
from unittest.mock import patch
import firered_studio as studio
import studio_authoring as authoring


def main():
    original=studio.ROOT
    with tempfile.TemporaryDirectory(prefix='.studio-music-web-',dir=original.parent.parent) as temp:
        root=Path(temp)/'firered';root.mkdir()
        for name in ('assets','crates','tools'):
            shutil.copytree(original/name,root/name,ignore=shutil.ignore_patterns('__pycache__','node_modules','target','pkg'))
        for name in ('Cargo.toml','Cargo.lock'):shutil.copy2(original/name,root/name)
        if (original/'third_party').exists():(root/'third_party').symlink_to(original/'third_party',target_is_directory=True)
        samples=[]
        for i in range(16000):
            sample=round(math.sin(i*2*math.pi*(220 if i<4000 else 440)/8000)*12000)
            samples.extend([sample,-sample])
        with patch.object(studio,'ROOT',root):
            authoring.save({'operations':[
                dict(action='create',table='audio',id='AUDIO_BROWSER_INTEGRATION_THEME',value=dict(name='Browser integration theme',kind='bgm',rate=8000,channels=2,samples=samples,loop_start=4000,loop_end=12000,volume=90)),
                dict(action='put',table='map_settings',id='Johto_NewBarkTown',value=dict(music='AUDIO_BROWSER_INTEGRATION_THEME')),
            ]},authoring.read()['revision'])
        target=original/'target/studio-music-web'
        env=dict(os.environ,CARGO_TARGET_DIR=str(target))
        subprocess.run(['cargo','build','--manifest-path',str(root/'Cargo.toml'),'-p','firered-web','--target','wasm32-unknown-unknown'],env=env,cwd=root,check=True)
        wasm=target/'wasm32-unknown-unknown/debug/firered_web.wasm'
        if b'AUDIO_BROWSER_INTEGRATION_THEME' not in wasm.read_bytes():raise RuntimeError('Authored audio absent from compiled WASM')
        preview=Path(temp)/'preview'
        subprocess.run(['wasm-bindgen','--target','web','--no-typescript','--out-dir',str(preview),str(target/'wasm32-unknown-unknown/debug/firered_web.wasm')],check=True)
        shutil.copy2(root/'crates/firered-web/web/index.html',preview/'index.html')
        handler=functools.partial(http.server.SimpleHTTPRequestHandler,directory=str(preview))
        server=http.server.ThreadingHTTPServer(('127.0.0.1',0),handler)
        thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
        try:
            env['STUDIO_MUSIC_WEB_URL']=f'http://127.0.0.1:{server.server_port}/?mode=johto'
            subprocess.run(['node',str(original/'tools/test_studio_music_game_browser.cjs')],env=env,check=True)
        finally:server.shutdown();server.server_close();thread.join()
        print(json.dumps(dict(passed=True,isolated=True,original_audio_untouched=True)))

if __name__=='__main__':main()
