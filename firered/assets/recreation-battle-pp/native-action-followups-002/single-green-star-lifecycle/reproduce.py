#!/usr/bin/env python3
"""Compile literal original animation callbacks; compare the 78 frozen rows."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent


def digest(data):
    return hashlib.sha256(data).hexdigest()


def reproduce(output):
    output = output.resolve()
    if output == HERE or HERE in output.parents:
        raise ValueError('output must be outside this fixture')
    provenance = json.loads((HERE / 'provenance.json').read_text())
    source = HERE / 'green-star-lifecycle.original.c'
    if digest(source.read_bytes()) != provenance['sha256']:
        raise ValueError('literal C source hash differs')
    output.mkdir(parents=True, exist_ok=False)
    binary = output / 'green-star-lifecycle'
    command = ['cc', '-std=gnu11', '-O2', '-Wall', '-Wextra', str(source), '-o', str(binary)]
    compiled = subprocess.run(command, check=True, capture_output=True, text=True)
    (output / 'compiler.log').write_text(compiled.stdout + compiled.stderr)
    actual = subprocess.run([str(binary)], check=True, capture_output=True).stdout
    (output / 'trace.jsonl').write_bytes(actual)
    if actual != (HERE / 'trace.jsonl').read_bytes():
        raise ValueError('original animation callback output differs')
    receipt = {'verified': True, 'rows': len(actual.splitlines()), 'sha256': digest(actual),
               'source_sha256': digest(source.read_bytes()), 'compiler': command,
               'boundaries': provenance['host_leaves']}
    (output / 'receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')
    print(json.dumps(receipt, indent=2))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    reproduce(parser.parse_args().output)
