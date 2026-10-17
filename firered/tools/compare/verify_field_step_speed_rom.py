#!/usr/bin/env python3
"""Validate the native per-frame held-step pixels and completion boundaries."""
import argparse
import csv
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

CASES = [('slowest', 0x9D, 160), ('slower', 0x0A, 31), ('slow', 0x0E, 23),
         ('normal', 0x12, 16), ('fast', 0x1F, 8), ('fast2', 0x33, 6),
         ('faster', 0x37, 4), ('fastest', 0x3B, 2)]


def distance(case, frame):
    if case == 'slowest': return min(16, frame // 10)
    if case == 'slower': return min(16, (frame + 1) // 2)
    if case == 'slow': return min(16, frame - frame // 3)
    if case == 'fast2': return [0, 2, 5, 8, 10, 13, 16][min(frame, 6)]
    return min(16, frame * {'normal': 1, 'fast': 2, 'faster': 4, 'fastest': 8}[case])


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for name in ('rom', 'state', 'output'): p.add_argument('--'+name, type=Path, required=True)
    p.add_argument('--mgba', type=Path, default=Path('/tmp/mgba-headless'))
    p.add_argument('--record-fixtures', action='store_true')
    a = p.parse_args()
    assert hashlib.sha1(a.rom.read_bytes()).hexdigest() == '41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'
    assert hashlib.sha256(a.state.read_bytes()).hexdigest() == 'c48c1bc8d55776c4d79281a762913c7160c36f1739be794287800e46485d82d1'
    repo = Path(__file__).resolve().parents[2]
    out = a.output.resolve(); out.mkdir(parents=True, exist_ok=True)
    fixture_dir = repo / 'docs/regression-field-step-speed-rom'; fixture_dir.mkdir(exist_ok=True)
    for case, code, end in CASES:
        path = out / (case + '.csv')
        with tempfile.TemporaryDirectory(prefix='step-speed-', dir=out) as tmp:
            rom = Path(tmp)/'rom.gba'; shutil.copyfile(a.rom, rom)
            with (out/(case+'.log')).open('w') as log:
                result = subprocess.run([str(a.mgba), str(rom), str(repo/'tools/mgba/field_step_speed_probe.lua')],
                    env=dict(os.environ, STEP_STATE=str(a.state.resolve()), STEP_ACTION=str(code),
                             STEP_CSV=str(path), STEP_FRAMES=str(end+3)), stdout=log, stderr=subprocess.STDOUT, timeout=30)
            assert result.returncode == 0
        assert 'STEP_SPEED done' in (out/(case+'.log')).read_text()
        raw = path.read_bytes()
        rows = [{k:int(v) for k,v in row.items()} for row in csv.DictReader(raw.decode().splitlines())]
        assert len(rows) == end+4
        for frame, row in enumerate(rows):
            assert row == dict(frame=frame, pixel_dx=-distance(case,frame), pixel_dy=0,
                               current_x=26-int(frame>0), previous_x=26-int(frame>=end), finished=int(frame>=end)), (case,row)
        fixture = fixture_dir/(case+'.csv')
        if a.record_fixtures and not fixture.exists(): fixture.write_bytes(raw)
        else: assert fixture.read_bytes() == raw, 'refuse to overwrite native evidence'
        print(case, end, hashlib.sha256(raw).hexdigest())


if __name__ == '__main__': main()
