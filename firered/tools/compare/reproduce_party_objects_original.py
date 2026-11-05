"""Original party object creation, visibility, templates and image commands.

CreateSprite/MonIcon supply a deterministic empty allocator; native party
functions choose every template, position, priority, visibility and animation.
The shared sprite pool and icon callbacks have separate original-C fixtures.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_party_icons_original import function
from reproduce_forced_switch_original import PIN, digest

FIXTURE = Path(__file__).resolve().parents[2] / 'crates/firered-app/tests/fixtures/party_objects'
GROUPS = {
    'party': ('src/party_menu.c', [
        'CreatePartyMonSprites', 'CreatePartyMonIconSprite', 'CreatePartyMonIconSpriteParameterized',
        'CreatePartyMonHeldItemSprite', 'CreatePartyMonHeldItemSpriteParameterized', 'UpdatePartyMonHeldItemSprite', 'ShowOrHideHeldItemSprite',
        'CreatePartyMonPokeballSprite', 'CreatePartyMonPokeballSpriteParameterized', 'CreatePokeballButtonSprite', 'CreateSmallPokeballButtonSprite', 'PartyMenuStartSpriteAnim',
        'CreatePartyMonStatusSprite', 'CreatePartyMonStatusSpriteParameterized', 'SetPartyMonAilmentGfx', 'UpdatePartyMonAilmentGfx',
        'GetMonAilment', 'GetAilmentFromStatus', 'CreateCancelConfirmPokeballSprites', 'AnimatePartySlot',
    ]),
    'sprite': ('src/sprite.c', ['StartSpriteAnim', 'BeginAnim']),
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
        data = {'reference': PIN, 'scope': __doc__, 'functions': {}}
        for group, (file, names) in GROUPS.items():
            source = (args.reference / file).read_text()
            bodies = [function(source, name) for name in names]
            (FIXTURE / f'{group}.inc').write_text('\n\n'.join(bodies) + '\n')
            for name, body in zip(names, bodies): data['functions'][name] = digest(body.encode())
        source = (args.reference / 'src/data/party_menu.h').read_text()
        start = source.index('static const struct OamData sOamData_HeldItem')
        end = source.index('static const bool8 sMultiBattlePartnersPartyMask')
        tables = source[start:end]
        (FIXTURE / 'tables.inc').write_text(tables)
        coords = source[source.index('static const u8 sPartyMenuSpriteCoords'):]
        # Extract the complete four-layout table unchanged; the host tests the
        # two ordinary layouts and explicitly excludes link/multi branches.
        (FIXTURE / 'coords.inc').write_text(coords[:coords.index('\n};') + 3] + '\n')
    else:
        data = json.loads(manifest.read_text())
        assert data['reference'] == PIN
        for name, sha in data['files'].items(): assert digest((FIXTURE / name).read_bytes()) == sha, name
    for group, (_, names) in GROUPS.items():
        source = (FIXTURE / f'{group}.inc').read_text()
        for name in names: assert digest(function(source, name).encode()) == data['functions'][name], name
    with tempfile.TemporaryDirectory(prefix='firered-party-objects-') as temporary:
        binary = Path(temporary) / 'objects'
        subprocess.run(['cc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', '-Wno-unused-const-variable', str(FIXTURE / 'runner.c'), '-o', str(binary)], check=True)
        output = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / 'expected.csv').write_bytes(output)
        data['files'] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p != manifest}
        manifest.write_text(json.dumps(data, indent=2) + '\n')
    else:
        assert output == (FIXTURE / 'expected.csv').read_bytes()
    print(f'PASS: {len(output.splitlines())} layout/presence/cursor states x 8 held-item/ailment variants; executable removed')


if __name__ == '__main__': main()
