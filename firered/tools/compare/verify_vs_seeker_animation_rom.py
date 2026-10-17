#!/usr/bin/env python3
"""Verify VS Seeker AnimCmd bytes and clocks using the original BPRE CPU.

The controlled sprite is isolated RAM. This does not measure field-task order,
bag handoff, held movement completion or the total use-effect duration.
"""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile

from verify_object_animation_rom import ROM_SHA1, STATE_SHA256, pack_cases


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rom', type=Path, required=True)
    parser.add_argument('--state', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--mgba-root', type=Path,
                        default=Path('/tmp/pokefirered-rom-tools/unpack/usr'))
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[2]
    rom = args.rom.read_bytes()
    assert hashlib.sha1(rom).hexdigest() == ROM_SHA1
    assert hashlib.sha256(args.state.read_bytes()).hexdigest() == STATE_SHA256
    tables = json.loads((repo / 'assets/object_animations.json').read_text())
    cases, bindings = [], []
    for graphics, address in ((5, 0x083a2fa8), (6, 0x083a2fd8),
                              (12, 0x083a2fa8), (13, 0x083a2fd8)):
        table = tables['graphics'][graphics]
        program = tables['animations'][tables['tables'][table][0]]
        raw = b''.join(struct.pack('<hH', *command) for command in program)
        offset = address - 0x08000000
        assert rom[offset:offset + len(raw)] == raw, (graphics, table)
        bindings.append(dict(graphics=graphics, table=table, address=hex(address)))
        for paused in (False, True):
            operations = [[2, 0]] + [[0, 0]] * 96
            if paused:
                operations = ([[2, 0]] + [[0, 0]] * 25 + [[3, 1]] +
                              [[0, 0]] * 17 + [[3, 0]] + [[0, 0]] * 96)
            cases.append(dict(name=f'gfx{graphics}_' + ('pause' if paused else 'normal'),
                              program=program, initial={}, operations=operations))
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    packed = output / 'cases.bin'
    packed.write_bytes(pack_cases(cases))
    lib = args.mgba_root / 'lib/x86_64-linux-gnu'
    env = dict(os.environ, LD_LIBRARY_PATH=str(lib) + ':' +
               os.environ.get('LD_LIBRARY_PATH', ''))
    with tempfile.TemporaryDirectory(prefix='cpu-', dir=output) as directory:
        directory = Path(directory)
        copy = directory / 'rom.gba'
        shutil.copyfile(args.rom, copy)
        binary = directory / 'probe'
        with (output / 'build.log').open('w') as log:
            subprocess.run(['cc', str(repo / 'tools/compare/object_animation_cpu.c'),
                            '-o', str(binary), '-I' + str(args.mgba_root / 'include'),
                            '-L' + str(lib), '-Wl,-rpath-link,' + str(lib), '-lmgba'],
                           env=env, stdout=log, stderr=subprocess.STDOUT,
                           check=True, timeout=30)
        with (output / 'probe.log').open('w') as log:
            subprocess.run([str(binary), str(copy), str(args.state.resolve()),
                            str(packed), str(output / 'trace.csv')], env=env,
                           stdout=log, stderr=subprocess.STDOUT, check=True, timeout=30)
        assert hashlib.sha1(copy.read_bytes()).hexdigest() == ROM_SHA1
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest() == ROM_SHA1
    assert hashlib.sha256(args.state.read_bytes()).hexdigest() == STATE_SHA256
    rows = list(csv.DictReader((output / 'trace.csv').read_text().splitlines()))
    endings = {}
    for case in cases:
        selected = [row for row in rows if row['case'] == case['name']]
        assert [int(row['phase']) for row in selected] == list(range(len(case['operations']) + 1))
        endings[case['name']] = next(int(row['phase']) for row in selected if row['ended'] == '1')
    report = dict(rom_sha1=ROM_SHA1, state_sha256=STATE_SHA256,
                  bindings=bindings, first_ended_phase=endings, phases=len(rows),
                  scope=__doc__.strip())
    (output / 'verification.json').write_text(json.dumps(report, indent=2) + '\n')
    fixture = repo / 'docs/regression-vs-seeker-animation-rom'
    assert (output / 'trace.csv').read_bytes() == (fixture / 'trace.csv').read_bytes()
    print(json.dumps(report))


if __name__ == '__main__':
    main()
