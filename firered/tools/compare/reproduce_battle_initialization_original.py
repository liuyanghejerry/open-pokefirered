"""Replay unchanged non-link startup, sprite loading and initial data directors.

Services supply DMA readiness, sprite allocation and controller responses; the
original callbacks decide when each service runs. This is not a ROM CPU model.
"""
import argparse
import json
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest, function

FIXTURE = Path(__file__).resolve().parents[2] / 'crates/firered-app/tests/fixtures/battle_initialization'
GROUPS = {
    'startup': ('src/battle_main.c', ['CB2_HandleStartBattle']),
    'graphics': ('src/battle_gfx_sfx_util.c', ['BattleLoadAllHealthBoxesGfx', 'BattleInitAllSprites']),
    'data': ('src/battle_main.c', ['BeginBattleIntro', 'BattleIntroGetMonsData', 'BattleMainCB1']),
}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path)
    parser.add_argument('--write', action='store_true')
    args = parser.parse_args()
    manifest = FIXTURE / 'provenance.json'
    if args.write:
        assert args.reference
        assert subprocess.check_output(['git', '-C', str(args.reference), 'rev-parse', 'HEAD'], text=True).strip() == PIN
        groups = {}
        for group, (path, names) in GROUPS.items():
            source = (args.reference / path).read_text()
            bodies = {name: function(source, name) for name in names}
            (FIXTURE / (group + '.inc')).write_text('\n\n'.join(bodies.values()) + '\n')
            groups[group] = {name: digest(body.encode()) for name, body in bodies.items()}
        source = (args.reference / 'src/battle_gfx_sfx_util.c').read_text()
        tables = source[source.index('static const struct CompressedSpriteSheet sSpriteSheet_SinglesPlayerHealthbox'):source.index('void AllocateBattleSpritesData')]
        (FIXTURE / 'tables.inc').write_text(tables)
        data = {'reference': PIN, 'scope': __doc__, 'functions': groups, 'tables_sha256': digest(tables.encode())}
    else:
        data = json.loads(manifest.read_text())
        assert data['reference'] == PIN
        for name, sha in data['files'].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    for group, hashes in data['functions'].items():
        for name, sha in hashes.items():
            assert digest(function((FIXTURE / (group + '.inc')).read_text(), name).encode()) == sha
    assert digest((FIXTURE / 'tables.inc').read_bytes()) == data['tables_sha256']
    with tempfile.TemporaryDirectory(prefix='firered-initialization-original-') as directory:
        binary = Path(directory) / 'startup'
        subprocess.run(['cc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror',
                        '-Wno-implicit-fallthrough', str(FIXTURE / 'runner.c'), '-o', str(binary)], check=True)
        output = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / 'expected.csv').write_bytes(output)
        data['files'] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p.name != manifest.name}
        manifest.write_text(json.dumps(data, indent=2) + '\n')
    else:
        assert output == (FIXTURE / 'expected.csv').read_bytes()
    print(f'PASS: {len(output.splitlines())} original startup/data frames; temporary executable removed')

if __name__ == '__main__':
    main()
