#!/usr/bin/env python3
"""Verify original held walk/slide grass spawning and birth animation order."""
import argparse
import csv
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('rom', 'state', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    parser.add_argument('--mgba', type=Path, default=Path('/tmp/mgba-headless'))
    parser.add_argument('--record-fixtures', action='store_true')
    parser.add_argument('--camera', action='store_true', help='controlled invisible local-127 owner')
    args = parser.parse_args()
    assert hashlib.sha1(args.rom.read_bytes()).hexdigest() == '41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'
    assert hashlib.sha256(args.state.read_bytes()).hexdigest() == 'c48c1bc8d55776c4d79281a762913c7160c36f1739be794287800e46485d82d1'
    repo = Path(__file__).resolve().parents[2]
    for action, code in [('walk', 0x12), ('slide', 0x3B), ('jump', 0x50), ('far', 0x16)] + ([('run', 0x3F)] if args.camera else []):
        landing = {'jump': 16, 'far': 32}.get(action)
        frames = 70 if landing else 20
        for mode in ('late', 'early'):
            out = args.output.resolve() / (action + '-' + mode)
            out.mkdir(parents=True, exist_ok=True)
            with tempfile.TemporaryDirectory(prefix='grass-birth-', dir=out) as temp:
                rom = Path(temp) / 'rom.gba'
                shutil.copyfile(args.rom, rom)
                with (out / 'run.log').open('w') as log:
                    result = subprocess.run([str(args.mgba), str(rom), str(repo / 'tools/mgba/field_grass_birth_probe.lua')],
                        env=dict(os.environ, GRASS_ORDER=mode, GRASS_ACTION=str(code),
                                 GRASS_STATE=str(args.state.resolve()), GRASS_OUT=str(out),
                                 GRASS_TARGET=str(24 if action == 'far' else 25), GRASS_FRAMES=str(frames),
                                 GRASS_CAMERA=str(int(args.camera))),
                        stdout=log, stderr=subprocess.STDOUT, timeout=30)
                assert result.returncode == 0
            assert 'GRASS_BIRTH mode=' + mode in (out / 'run.log').read_text()
            raw = (out / (mode + '.csv')).read_bytes()
            rows = [{k: int(v) for k, v in row.items()} for row in csv.DictReader(raw.decode().splitlines())]
            assert len(rows) == frames + 1 and [r['frame'] for r in rows] == list(range(frames + 1))
            for frame, row in enumerate(rows):
                if args.camera:
                    assert row == dict(frame=frame, sprite=64, command=0, delay=0, beginning=0, ended=0, left_flag=0)
                elif landing:
                    present = frame >= landing
                    advances = frame - landing + 1 - int(mode == 'early')
                    assert row['sprite'] == (59 if present else 64)
                    assert row['command'] == (4 if present else 0)
                    assert row['delay'] == (max(0, 10 - advances) if present else 0)
                    assert row['beginning'] == row['left_flag'] == 0
                    assert row['ended'] == int(present and advances >= 11)
                else:
                    advances = frame - int(mode == 'early')
                    beginning = frame == 1 and mode == 'early'
                    assert row['sprite'] == (64 if frame == 0 else 59)
                    assert row['command'] == (0 if advances <= 0 else (advances - 1) // 10)
                    assert row['delay'] == (0 if advances <= 0 else 9 - (advances - 1) % 10)
                    assert row['beginning'] == int(beginning)
                    assert row['ended'] == row['left_flag'] == 0
            fixture = repo / 'docs/regression-field-effect-animation-rom' / (('camera-' if args.camera else '') + mode + '-' + action + '-grass-birth.csv')
            if args.record_fixtures and not fixture.exists():
                fixture.write_bytes(raw)
            else:
                assert fixture.read_bytes() == raw, 'refuse to overwrite native evidence'
            print(action, mode, hashlib.sha256(raw).hexdigest())
            if args.camera:
                coords = (out / (mode + '-coords.csv')).read_bytes()
                coords_rows = [{k: int(v) for k, v in row.items()} for row in csv.DictReader(coords.decode().splitlines())]
                assert len(coords_rows) == frames + 1
                duration = {'walk': 16, 'slide': 2, 'run': 8, 'jump': 16, 'far': 32}[action]
                for frame, row in enumerate(coords_rows):
                    assert row['frame'] == frame
                    assert row['current_y'] == row['previous_y'] == 23
                    assert row['current_x'] == 26 - int(frame > 0) - int(action == 'far' and frame >= 16)
                    assert row['previous_x'] == 26 - (int(frame >= 16) + int(frame >= 32) if action == 'far' else int(frame >= duration))
                    if action in ('walk', 'slide', 'run'):
                        assert row['pixel_dx'] == -16 * min(frame, duration) // duration
                        assert row['pixel_dy'] == 0
                fixture = repo / 'docs/regression-field-effect-animation-rom' / ('camera-' + mode + '-' + action + '-coords.csv')
                if args.record_fixtures and not fixture.exists(): fixture.write_bytes(coords)
                else: assert fixture.read_bytes() == coords, 'refuse to overwrite native evidence'
                print(action, mode, 'coords', hashlib.sha256(coords).hexdigest())
            if landing and not args.camera:
                impact = (out / (mode + '-impact.csv')).read_bytes()
                impact_rows = [{k: int(v) for k, v in row.items()} for row in csv.DictReader(impact.decode().splitlines())]
                assert len(impact_rows) == frames + 1
                for frame, row in enumerate(impact_rows):
                    advances = frame - landing + 1 - int(mode == 'early')
                    alive = landing <= frame < landing + 33 + int(mode == 'early')
                    assert row['frame'] == frame
                    assert row['sprite'] == (60 if alive else 64)
                    assert row['command'] == (min(3, max(0, (advances - 1) // 8)) if alive else 0)
                    assert row['delay'] == (7 - (advances - 1) % 8 if alive and 0 < advances <= 32 else 0)
                    assert row['beginning'] == int(alive and advances == 0)
                    assert row['ended'] == int(alive and advances >= 33)
                fixture = repo / 'docs/regression-field-effect-animation-rom' / (('camera-' if args.camera else '') + mode + '-' + action + '-impact.csv')
                if args.record_fixtures and not fixture.exists(): fixture.write_bytes(impact)
                else: assert fixture.read_bytes() == impact, 'refuse to overwrite native evidence'
                native = (out / 'jump-grass-native.bin').read_bytes()
                assert len(native) == 256
                packed = bytearray()
                for picture in range(4):
                    for y in range(8):
                        for x in range(0, 16, 2):
                            v = native[picture * 64 + (x // 8) * 32 + y * 4 + (x % 8) // 2]
                            packed.append(((v & 15) << 4) | (v >> 4))
                assert packed == (repo / 'assets/field_effects/jump_tall_grass.bin').read_bytes()
                print(action, mode, 'impact', hashlib.sha256(impact).hexdigest())
    print('verified native grass birth before/after sprite array cursor')


if __name__ == '__main__':
    main()
