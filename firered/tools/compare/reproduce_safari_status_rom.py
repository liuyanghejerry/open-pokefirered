#!/usr/bin/env python3
"""Reproduce the seven prepared Safari status cases in the complete ROM command."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path


def fixture(rom):
    source = Path(__file__).with_name('verify_capture_command_rom.py')
    spec = importlib.util.spec_from_file_location('capture_rom', source)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    oracle = module.Oracle(rom)
    rows = []
    for name, status in [('none', 0), ('sleep', 4), ('freeze', 32), ('poison', 8),
                         ('burn', 16), ('paralysis', 64), ('toxic', 128)]:
        row = oracle.run(item=5, safari_factor=3, status=status,
                         hp=10, max_hp=30, seed=0x12345678)
        row['label'] = 'safari_status.' + name
        rows.append(row)
    return {
        'scope': 'Seven prepared Safari command-boundary status inputs. Complete original ROM command; same explicit query/BIOS leaves as1061 oracle. Nonzero statuses are diagnostics, not a natural Safari encounter claim.',
        'rom_sha256': hashlib.sha256(Path(rom).read_bytes()).hexdigest(),
        'tool_sha256': hashlib.sha256(source.read_bytes()).hexdigest(),
        'cases': rows,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('rom', type=Path)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--output', type=Path)
    mode.add_argument('--check', type=Path)
    args = parser.parse_args()
    value = fixture(args.rom)
    if args.check:
        if json.loads(args.check.read_text()) != value:
            raise SystemExit('Safari status ROM fixture differs')
    else:
        args.output.write_text(json.dumps(value, indent=2) + '\n')
    print(json.dumps({'status': 'passed', 'cases': len(value['cases']),
                      'rom_sha256': value['rom_sha256'], 'checked': bool(args.check)}))


if __name__ == '__main__':
    main()
