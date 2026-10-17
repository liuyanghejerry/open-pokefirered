#!/usr/bin/env python3
"""Verify original BPRE NPC initialization, frozen and completed-held callbacks.

Controlled original CPU calls; excludes VBlank, sprite ordering and trainer sight.
Does not generate or update the fixed fixture.
"""
import argparse
from collections import defaultdict
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile

ROM_SHA1 = '41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'
STATE_SHA256 = 'c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b'
WRAPPERS = {1: 0x0806058D, 2: 0x0805FFDD, 3: 0x080606CD,
            5: 0x08060851, 13: 0x08060A75, 15: 0x08060CF5,
            23: 0x080616F5, 8: 0x080609D5}


def check(trace):
    rows = [{k: int(v) for k, v in row.items()}
            for row in csv.DictReader(trace.decode().splitlines())]
    assert len(rows) == 15456
    groups = defaultdict(list)
    for row in rows:
        groups[row['type'], row['seed'], row['mode']].append(row)
        state = row['seed']
        for _ in range(row['draws']):
            state = (state * 0x41C64E6D + 0x6073) & 0xFFFFFFFF
        assert row['rng'] == state, row
    assert len(groups) == 96
    for (kind, seed, mode), group in groups.items():
        assert [r['frame'] for r in group] == list(range(161))
        start = 9 if mode else 1
        if mode:
            for row in group[1:9]:
                assert (row['rng'], row['draws'], row['step'], row['delay']) == (seed, 0, 0, 0)
            for row in group[9:]:
                baseline = groups[kind, seed, 0][row['frame'] - 8]
                for field in ('rng', 'draws', 'step', 'delay', 'facing'):
                    assert row[field] == baseline[field], (row, field, baseline)
        first = group[start]
        if kind in (8, 23):
            assert first['draws'] == 0
            assert first['delay'] == (48 if kind == 23 else 0)
            assert all(r['draws'] == 0 for r in group)
        else:
            assert first['draws'] == 1
            index = (first['rng'] >> 16) & 3
            delays = (32, 48, 64, 80) if kind == 15 else (32, 64, 96, 128)
            assert first['delay'] == delays[index] - (kind in (2, 3, 5))
            assert first['step'] == 3
    return rows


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
    for kind, wrapper in WRAPPERS.items():
        assert struct.unpack_from('<I', rom, 0x39FBC8 + kind * 4)[0] == wrapper
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    lib = args.mgba_root / 'lib/x86_64-linux-gnu'
    env = dict(os.environ, LD_LIBRARY_PATH=str(lib) + ':' + os.environ.get('LD_LIBRARY_PATH', ''))
    source = repo / 'tools/compare/npc_first_dock_cpu.c'
    with tempfile.TemporaryDirectory(prefix='cpu-', dir=output) as directory:
        directory = Path(directory)
        copy = directory / 'private.gba'
        shutil.copyfile(args.rom, copy)
        binary = directory / 'probe'
        command = ['cc', '-O2', '-Wall', '-Wextra', '-I' + str(args.mgba_root / 'include'),
                   str(source), '-L' + str(lib), '-Wl,-rpath-link,' + str(lib), '-lmgba', '-o', str(binary)]
        with (output / 'build.log').open('w') as log:
            subprocess.run(command, check=True, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=30)
        for name in ('trace', 'repeat'):
            with (output / (name + '.log')).open('w') as log:
                subprocess.run([str(binary), str(copy), str(args.state.resolve()),
                                str(output / (name + '.csv'))],
                               check=True, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=30)
        assert hashlib.sha1(copy.read_bytes()).hexdigest() == ROM_SHA1
        binary_hash = hashlib.sha256(binary.read_bytes()).hexdigest()
    trace = (output / 'trace.csv').read_bytes()
    assert trace == (output / 'repeat.csv').read_bytes()
    assert trace == (repo / 'docs/regression-npc-first-dock-rom/trace.csv').read_bytes()
    check(trace)
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest() == ROM_SHA1
    assert hashlib.sha256(args.state.read_bytes()).hexdigest() == STATE_SHA256
    report = dict(rom_sha1=ROM_SHA1, state_sha256=STATE_SHA256, cases=96, rows=15456,
                  repeated_identically=True, trace_sha256=hashlib.sha256(trace).hexdigest(),
                  source_sha256=hashlib.sha256(source.read_bytes()).hexdigest(),
                  binary_sha256=binary_hash, wrappers=WRAPPERS, scope=__doc__.strip())
    (output / 'verification.json').write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps(report))


if __name__ == '__main__':
    main()
