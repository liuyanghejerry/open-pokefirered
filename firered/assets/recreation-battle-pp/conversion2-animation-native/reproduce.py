#!/usr/bin/env python3
"""Literal C callbacks and immutable asset checks; no Rust/Cargo/ROM/reference checkout."""
from pathlib import Path
import subprocess,tempfile,hashlib,json
root=Path(__file__).resolve().parent
from PIL import Image
pixel=json.loads((root/'pixel-assets-proof.json').read_text())
im=Image.open(root/'conversion.original.png')
assert bytes(im.get_flattened_data())==(root/'conversion.imported-indexed.bin').read_bytes()
assert [im.getpalette()[i*3:i*3+3] for i in range(16)]==pixel['palette']
with tempfile.TemporaryDirectory(prefix='firered-c2-native-') as t:
 exe=Path(t)/'original'
 subprocess.run(['cc','-std=c99','-O0','-fno-pie','-no-pie','-Wno-pointer-to-int-cast','-Wno-int-to-pointer-cast',str(root/'callbacks/callbacks.original.c'),'-o',str(exe)],check=True)
 actual=subprocess.check_output([str(exe)])
 assert actual==(root/'callbacks/callback-trace.tsv').read_bytes()
 print(json.dumps({'callback_rows':len(actual.splitlines()),'sha256':hashlib.sha256(actual).hexdigest()}))
image_runner=root.parent/'conversion2-image-affine-native/reproduce.py'
if image_runner.exists(): subprocess.run(['python3',str(image_runner)],check=True)
for name,expected in json.loads((root/'SHA256.json').read_text()).items():
 assert hashlib.sha256((root/name).read_bytes()).hexdigest()==expected,name
