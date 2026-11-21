#!/usr/bin/env python3
"""Verify packaged native dependencies without claiming device execution."""
import json
import re
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

root=Path(__file__).resolve().parents[1]
packages=[Path(arg).resolve() for arg in sys.argv[1:]] or [
          root/'mobile/android/app/build/outputs/apk/debug/app-debug.apk',
          root/'mobile/harmony/entry/build/default/outputs/default/entry-default-unsigned.hap']
report=[]
for package in packages:
    with zipfile.ZipFile(package) as archive, tempfile.TemporaryDirectory() as scratch:
        libraries={name for name in archive.namelist() if name.endswith('.so')}
        assert libraries, f'No native libraries in {package}'
        entries=[]
        for name in sorted(libraries):
            path=Path(scratch)/Path(name).name
            path.write_bytes(archive.read(name))
            dynamic=subprocess.check_output(['readelf','-d',str(path)],text=True)
            symbols=subprocess.check_output(['readelf','-Ws',str(path)],text=True)
            needed=re.findall(r'\(NEEDED\).*\[(.*?)\]',dynamic)
            for dependency in needed:
                assert '/' not in dependency, f'Host path leaked into DT_NEEDED: {dependency}'
                if dependency.startswith('libfirered') or dependency=='libc++_shared.so':
                    assert str(Path(name).parent/dependency) in libraries, f'Unpackaged dependency: {dependency}'
            assert not re.search(r'\bUND\s+android_main\b',symbols), 'Unexpected NativeActivity entry point'
            if name.endswith('libfirered_mobile.so'):
                for symbol in ['fr_create','fr_frame','fr_destroy']:
                    assert re.search(r'GLOBAL\s+DEFAULT\s+\d+\s+'+symbol+r'\b',symbols), f'Missing export {symbol}'
            entries.append({'library':name,'needed':needed})
        report.append({'package':str(package.relative_to(root)),'bytes':package.stat().st_size,'libraries':entries})
if not sys.argv[1:]:
    out=root/'target/mobile-tests/package-audit.json';out.parent.mkdir(parents=True,exist_ok=True)
    out.write_text(json.dumps(report,indent=2)+'\n')
print('PASS: native exports, packaged dependencies, no host library paths or android_main requirement')
for entry in report: print(entry['package'],entry['bytes'],'bytes')
