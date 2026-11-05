#!/usr/bin/env python3
"""Import original trainer common bytecode text and per-row encounter music."""
import argparse
import hashlib
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / 'assets/trainer_common_native'

def extract(reference):
    paths = ['src/data/trainers.h', 'src/battle_setup.c', 'data/scripts/trainer_battle.inc']
    source = {name: (reference / name).read_bytes() for name in paths}
    setup = source['src/battle_setup.c'].decode()
    start = setup.index('void PlayTrainerEncounterMusic(')
    end = setup.index('\n}', start) + 2
    groups, pending, default, fallback = {}, [], False, None
    for line in setup[start:end].splitlines():
        case = re.search(r'case TRAINER_ENCOUNTER_MUSIC_(\w+):', line)
        if case:
            pending.append(case[1])
        if 'default:' in line:
            default = True
        song = re.search(r'music = (MUS_\w+);', line)
        if song:
            for key in pending:
                groups[key] = song[1]
            if default:
                fallback = song[1]
            pending, default = [], False
    assert fallback and groups
    table = source['src/data/trainers.h'].decode()
    parts = re.split(r'^    \[TRAINER_(\w+)\] = \{', table, flags=re.M)
    rows = {}
    for name, body in zip(parts[1::2], parts[2::2]):
        value = re.search(r'\.encounterMusic_gender\s*=\s*([^,\n]+)', body)
        if not value:
            assert name == 'NONE'
            continue
        tags = re.findall(r'TRAINER_ENCOUNTER_MUSIC_(\w+)', value[1])
        assert len(tags) == 1, (name, value[1])
        assert name not in rows
        rows[name] = groups.get(tags[0], fallback)
    provenance = {
        'reference_commit': '037335f4c725d7c9aecdac87066f2002b4bd7e14',
        'trainer_rows': len(rows),
        'sources': {name: hashlib.sha256(value).hexdigest() for name, value in source.items()},
        'scope': 'Complete common trainer script text; encounter-music selection from each original row and PlayTrainerEncounterMusic switch. No whole-battle parity claim.',
    }
    return {
        'trainer_battle.inc': source['data/scripts/trainer_battle.inc'],
        'encounter-music.json': (json.dumps(rows, sort_keys=True, separators=(',', ':')) + '\n').encode(),
        'provenance.json': (json.dumps(provenance, indent=2) + '\n').encode(),
    }

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('reference', type=Path)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    pin = subprocess.check_output(['git', '-C', str(args.reference), 'rev-parse', 'HEAD'], text=True).strip()
    assert pin == '037335f4c725d7c9aecdac87066f2002b4bd7e14', pin
    subprocess.run(['git', '-C', str(args.reference), 'diff', '--quiet', 'HEAD', '--',
                    'src/data/trainers.h', 'src/battle_setup.c', 'data/scripts/trainer_battle.inc'], check=True)
    assets = extract(args.reference)
    if args.check:
        for name, value in assets.items():
            assert (DEST / name).read_bytes() == value, name
        print('Original trainer common script and 742 per-row music selections match')
    else:
        DEST.mkdir(exist_ok=True)
        for name, value in assets.items():
            (DEST / name).write_bytes(value)

if __name__ == '__main__':
    main()
