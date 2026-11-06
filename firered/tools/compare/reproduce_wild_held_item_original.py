"""Reproduce original SetWildMonHeldItem decisions and Random call counts.

The C service supplies a chosen Random word; this checks the original function
and its non-link caller gate, not a ROM CPU or the battle's frame scheduling.
"""
import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile
from reproduce_forced_switch_original import PIN, digest, function

FIXTURE = Path(__file__).resolve().parents[2] / 'crates/firered-data/tests/fixtures/wild_held_item'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path)
    parser.add_argument('--write', action='store_true')
    args = parser.parse_args()
    manifest = FIXTURE / 'provenance.json'
    if args.write:
        assert args.reference
        assert subprocess.check_output(['git', '-C', str(args.reference), 'rev-parse', 'HEAD'], text=True).strip() == PIN
        body = function((args.reference / 'src/pokemon.c').read_text(), 'SetWildMonHeldItem')
        (FIXTURE / 'original.inc').write_text(body + '\n')
        constants = []
        for path, names in {
            'include/constants/battle.h': ['BATTLE_TYPE_TRAINER', 'BATTLE_TYPE_LEGENDARY',
                'BATTLE_TYPE_POKEDUDE', 'BATTLE_TYPE_LINK', 'BATTLE_TYPE_OLD_MAN_TUTORIAL',
                'BATTLE_TYPE_SAFARI', 'BATTLE_TYPE_ROAMER', 'BATTLE_TYPE_GHOST',
                'BATTLE_TYPE_GHOST_UNVEILED', 'BATTLE_TYPE_LEGENDARY_FRLG'],
            'include/constants/pokemon.h': ['MON_DATA_SPECIES', 'MON_DATA_HELD_ITEM'],
        }.items():
            header = (args.reference / path).read_text()
            constants.extend(re.search(r'^#define ' + name + r'\s+.*$', header, re.M)[0] for name in names)
        (FIXTURE / 'constants.h').write_text('\n'.join(constants) + '\n')
        data = {'reference': PIN, 'scope': __doc__, 'function_sha256': digest(body.encode())}
    else:
        data = json.loads(manifest.read_text())
        assert data['reference'] == PIN
        for name, sha in data['files'].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    assert digest(function((FIXTURE / 'original.inc').read_text(), 'SetWildMonHeldItem').encode()) == data['function_sha256']
    with tempfile.TemporaryDirectory(prefix='firered-wild-item-original-') as directory:
        binary = Path(directory) / 'check'
        subprocess.run(['cc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror',
                        str(FIXTURE / 'runner.c'), '-o', str(binary)], check=True)
        output = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / 'expected.csv').write_bytes(output)
        data['files'] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p.name != manifest.name}
        manifest.write_text(json.dumps(data, indent=2) + '\n')
    else:
        assert output == (FIXTURE / 'expected.csv').read_bytes()
    print(f'PASS: {len(output.splitlines()) - 1} original held-item decisions; temporary executable removed')


if __name__ == '__main__':
    main()
