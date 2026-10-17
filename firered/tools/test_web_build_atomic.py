"""Exercise build publication failure paths without compiling or touching web/pkg."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

class WebBuildAtomicTests(unittest.TestCase):
    def test_failed_bindings_keep_previous_preview_then_success_replaces_it(self):
        source=Path(__file__).resolve().parents[1]/'crates/firered-web/build-web.sh'
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);crate=root/'crates/firered-web';web=crate/'web';pkg=web/'pkg';pkg.mkdir(parents=True)
            shutil.copy2(source,crate/'build-web.sh')
            for file in ('index.html','navigation-pointer.js','game-audio.js'):(web/file).write_text('new '+file)
            (pkg/'index.html').write_text('old page');(pkg/'firered_web_bg.wasm').write_bytes(b'old wasm')
            before={p.name:p.read_bytes() for p in pkg.iterdir()}
            bins=root/'bin';bins.mkdir()
            commands={'cargo':'exit 0', 'rustup':'echo wasm32-unknown-unknown', 'mv':'''if [ "$STUDIO_TEST_BINDGEN_MODE" = "publishfail" ]; then
 case "$1" in */.pkg-build.*) exit 7;; esac
fi
exec /bin/mv "$@"''', 'wasm-bindgen':r'''
while [ "$#" -gt 0 ]; do
 if [ "$1" = "--out-dir" ]; then shift; output="$1"; fi
 shift
done
printf 'new bindings' > "$output/firered_web.js"
if [ "$STUDIO_TEST_BINDGEN_MODE" = "fail" ]; then exit 9; fi
if [ "$STUDIO_TEST_BINDGEN_MODE" = "success" ] || [ "$STUDIO_TEST_BINDGEN_MODE" = "publishfail" ]; then printf 'new wasm' > "$output/firered_web_bg.wasm"; fi
'''}
            for name,body in commands.items():
                p=bins/name;p.write_text('#!/bin/sh\n'+body+'\n');p.chmod(0o755)
            env={**os.environ,'PATH':str(bins)+os.pathsep+os.environ['PATH']}
            for mode in ('fail','partial','publishfail','success'):
                result=subprocess.run(['bash',str(crate/'build-web.sh'),'debug'],env={**env,'STUDIO_TEST_BINDGEN_MODE':mode},capture_output=True,text=True)
                self.assertEqual(result.returncode==0,mode=='success',result.stdout+result.stderr)
                if mode!='success':self.assertEqual({p.name:p.read_bytes() for p in pkg.iterdir()},before)
                else:
                    self.assertEqual((pkg/'firered_web_bg.wasm').read_bytes(),b'new wasm')
                    self.assertEqual((pkg/'index.html').read_text(),'new index.html')
                self.assertEqual(list(web.glob('.pkg-build.*')),[])
                self.assertEqual(list(web.glob('.pkg-backup.*')),[])

if __name__=='__main__':unittest.main()
