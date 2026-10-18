#!/usr/bin/env python3
"""Reproduce each independent original-C evidence module into a fresh directory."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
MODULES = ['original-commands', 'single-animation-rng', 'single-green-star-lifecycle', 'replay-handoff', 'baton-pass-history', 'nature-power-prefix']


def verify_inventory():
    expected = {}
    for line in (HERE / 'SHA256SUMS').read_text().splitlines():
        checksum, name = line.split('  ', 1)
        rel = Path(name)
        if rel.is_absolute() or '..' in rel.parts or name in expected:
            raise ValueError('invalid inventory path: ' + name)
        path = HERE / rel
        if path.is_symlink() or hashlib.sha256(path.read_bytes()).hexdigest() != checksum:
            raise ValueError('fixture mismatch: ' + name)
        expected[name] = checksum
    actual = {p.relative_to(HERE).as_posix() for p in HERE.rglob('*') if p.is_file() and p != HERE / 'SHA256SUMS'}
    if actual != set(expected):
        raise ValueError('fixture inventory differs')


def main(output):
    verify_inventory()
    output = output.resolve()
    if output == HERE or HERE in output.parents:
        raise ValueError('output must be outside this fixture')
    output.mkdir(parents=True, exist_ok=False)
    results = []
    for name in MODULES:
        command = [sys.executable, str(HERE / name / 'reproduce.py'), '--output', str(output / name)]
        run = subprocess.run(command, capture_output=True, text=True)
        (output / (name + '.stdout.log')).write_text(run.stdout)
        (output / (name + '.stderr.log')).write_text(run.stderr)
        run.check_returncode()
        results.append({'module': name, 'receipt': json.loads((output / name / 'receipt.json').read_text())})
    receipt = {'verified': True, 'modules': results}
    (output / 'receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')
    print(json.dumps(receipt, indent=2))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='fresh external output directory')
    main(parser.parse_args().output)
