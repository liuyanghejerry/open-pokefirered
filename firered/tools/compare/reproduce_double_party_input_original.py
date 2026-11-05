"""Original double-party button handler and slot navigation, without link/multi.

Each row hashes all 714 declared key/LR profiles from one presence/slot/memory
state. Sound and both AnimatePartySlot calls are observed, not reimplemented.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest

FIXTURE = Path(__file__).resolve().parents[2] / 'crates/firered-app/tests/fixtures/double_party_input'
NAMES = ['PartyMenuButtonHandler', 'UpdateCurrentPartySelection',
         'UpdatePartySelectionDoubleLayout', 'GetNewSlotDoubleLayout']


def function(source, name):
    match = re.search(r'^static (?:void|u16|s8) ' + name + r'\([^;]*?\)\n\{', source, re.M)
    assert match, name
    depth = 0
    for end in range(source.index('{', match.start()), len(source)):
        depth += (source[end] == '{') - (source[end] == '}')
        if depth == 0:
            return source[match.start():end + 1]
    raise AssertionError(name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path)
    parser.add_argument('--write', action='store_true')
    args = parser.parse_args()
    manifest = FIXTURE / 'provenance.json'
    if args.write:
        assert args.reference
        assert subprocess.check_output(['git','-C',str(args.reference),'rev-parse','HEAD'],text=True).strip()==PIN
        source = (args.reference / 'src/party_menu.c').read_text()
        bodies = {name:function(source,name) for name in NAMES}
        (FIXTURE / 'input.inc').write_text('\n\n'.join(bodies.values())+'\n')
        data = {'reference':PIN,'scope':__doc__,'functions':{n:digest(b.encode()) for n,b in bodies.items()}}
    else:
        data = json.loads(manifest.read_text())
        assert data['reference']==PIN
        for name,sha in data['files'].items():
            assert digest((FIXTURE/name).read_bytes())==sha,name
    for name,sha in data['functions'].items():
        assert digest(function((FIXTURE/'input.inc').read_text(),name).encode())==sha
    with tempfile.TemporaryDirectory(prefix='firered-double-party-input-') as temporary:
        binary=Path(temporary)/'input'
        subprocess.run(['cc','-std=c11','-O2','-Wall','-Wextra','-Werror',str(FIXTURE/'runner.c'),'-o',str(binary)],check=True)
        output=subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE/'expected.csv').write_bytes(output)
        data['files']={p.name:digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p.name!=manifest.name}
        manifest.write_text(json.dumps(data,indent=2)+'\n')
    else:
        assert output==(FIXTURE/'expected.csv').read_bytes()
    print(f'PASS: {len(output.splitlines())} original double-party states x 714 input profiles; executable removed')


if __name__=='__main__':
    main()
