#!/usr/bin/env python3
"""Extract the native ObjectEventGraphicsInfo.inanimate defaults (all 152 IDs)."""
import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('decomp', type=Path)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    ids = json.loads((ROOT / 'assets/object_graphics.json').read_text())
    info = (args.decomp / 'src/data/object_events/object_event_graphics_info.h').read_text()
    blocks = dict(re.findall(r'const struct ObjectEventGraphicsInfo (\w+) = \{(.*?)\};', info, re.S))
    pointers = (args.decomp / 'src/data/object_events/object_event_graphics_info_pointers.h').read_text()
    values = [None] * 152
    for token, pointer in re.findall(r'\[(OBJ_EVENT_GFX_\w+)\]\s*=\s*&(\w+)', pointers):
        match = re.search(r'\.inanimate\s*=\s*(TRUE|FALSE)\b', blocks[pointer])
        assert match is not None, pointer
        assert values[ids[token]] is None, token
        values[ids[token]] = match.group(1) == 'TRUE'
    assert all(isinstance(value, bool) for value in values)
    text = json.dumps(values) + '\n'
    out = ROOT / 'assets/object_inanimate.json'
    if args.check:
        assert out.read_text() == text, 'native object inanimate asset differs'
    else:
        out.write_text(text)
    print(f'{len(values)} native inanimate defaults verified; {sum(values)} true')

if __name__ == '__main__':
    main()
