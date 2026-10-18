#!/usr/bin/env python3
"""Compile frozen literal C; no repository, ROM, network or checkout needed."""
from pathlib import Path
import hashlib,json,subprocess,tempfile
p=Path(__file__).resolve().parent
provenance=json.loads((p/'provenance.json').read_text())
for name,want in provenance['files'].items():
 got=hashlib.sha256((p/name).read_bytes()).hexdigest()
 if got!=want:raise SystemExit(f'input hash mismatch: {name}: {got} != {want}')
with tempfile.TemporaryDirectory(prefix='present-animation-original-') as d:
 exe=Path(d)/'oracle'
 subprocess.run(['cc','-std=c11','-O2','-Wall','-Wextra','-Werror',str(p/'present-animation.original.c'),'-o',str(exe)],check=True)
 actual=subprocess.check_output([str(exe)])
 expected=(p/'trace.jsonl').read_bytes()
 if actual!=expected:raise SystemExit('literal original C trace differs')
 print(json.dumps({'rows':len(actual.splitlines()),'sha256':hashlib.sha256(actual).hexdigest(),'match':True}))
