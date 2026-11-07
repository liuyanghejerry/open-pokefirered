#!/usr/bin/env python3
"""Capture declared diploma fixtures from BPRE rev0 using silent mGBA.

The Lua probe changes only the isolated fixture's name/dex and scene callback.
This is a ROM oracle, not evidence of ordinary save progression. The input ROM
and state remain read-only; autosaves and screenshots live in a temporary dir.
"""
import argparse
import gzip
import hashlib
import json
import os
import shutil
import struct
import subprocess
import tempfile
from pathlib import Path

from PIL import Image
from reproduce_tm_field_context_original import COMMIT


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rom', type=Path, required=True)
    parser.add_argument('--state', type=Path, required=True)
    parser.add_argument('--mgba', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    probe = Path(__file__).resolve().parents[1] / 'mgba/diploma_probe.lua'
    sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
    inputs = {key: sha(path) for key, path in [('rom', args.rom), ('state', args.state), ('probe', probe)]}
    outputs = {}
    with tempfile.TemporaryDirectory(prefix='firered-diploma-rom-') as tmp:
        root = Path(tmp)
        rom = root / 'rom.gba'
        shutil.copyfile(args.rom, rom)
        for national, variant in enumerate(['kanto', 'national']):
            capture = root / variant
            capture.mkdir()
            env = dict(os.environ, DIPLOMA_STATE=str(args.state.resolve()),
                       DIPLOMA_OUT=str(capture), DIPLOMA_NATIONAL=str(national))
            env.pop('DIPLOMA_NAME_HEX', None)
            result = subprocess.run([str(args.mgba.resolve()), str(rom), str(probe)],
                                    env=env, capture_output=True, check=True)
            assert b'Diploma teardown frame' in result.stdout
            with Image.open(capture / 'ready.png') as image:
                assert image.size == (240, 160)
                raw = b''.join(struct.pack('<H', (r >> 3) | (g >> 3) << 5 | (b >> 3) << 10)
                               for r, g, b in image.convert('RGB').get_flattened_data())
            for suffix, data in [('rgb555', raw), ('csv', (capture / 'trace.csv').read_bytes())]:
                outputs[f'{variant}.{suffix}.gz'] = gzip.compress(data, mtime=0)
    assert inputs['rom'] == sha(args.rom) and inputs['state'] == sha(args.state)
    outputs['source.json'] = (json.dumps(dict(reference_commit=COMMIT, inputs=inputs,
        fixture='Declared name/dex and retail CB2_ShowDiploma; not ordinary progression',
        names={'kanto': 'RED', 'national': 'LEAF'},
        scope='453 scene frames each; full ready image. No arbitrary-name CPU-cycle claim.',
        outputs={name: hashlib.sha256(data).hexdigest() for name, data in outputs.items()}), indent=2) + '\n').encode()
    args.output.mkdir(parents=True, exist_ok=True)
    for name, data in outputs.items():
        (args.output / name).write_bytes(data)
    print(f'Captured {len(outputs)} diploma oracle files; input hashes unchanged')


if __name__ == '__main__':
    main()
