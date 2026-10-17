#!/usr/bin/env python3
"""Extract native overworld OAM palette slots, indexed by graphics ID.

Usage: python3 scripts/extract_object_palette_slots.py DECOMP [--check]
"""
import json
import re
import sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent
source = Path(sys.argv[1])
ids = json.loads((root / 'assets/object_graphics.json').read_text())
header = (source / 'include/event_object_movement.h').read_text()
enum = header.split('enum {', 1)[1].split('};', 1)[0]
slots = {name: i for i, name in enumerate(re.findall(r'\bPALSLOT_\w+', enum))}
info = (source / 'src/data/object_events/object_event_graphics_info.h').read_text()
blocks = dict(re.findall(r'const struct ObjectEventGraphicsInfo (\w+) = \{(.*?)\};', info, re.S))
pointers = (source / 'src/data/object_events/object_event_graphics_info_pointers.h').read_text()
values = [None] * 152
for token, pointer in re.findall(r'\[(OBJ_EVENT_GFX_\w+)\]\s*=\s*&(\w+)', pointers):
    slot = re.search(r'\.paletteSlot\s*=\s*(\w+)', blocks[pointer]).group(1)
    values[ids[token]] = slots[slot]
assert all(value is not None for value in values)
out = root / 'assets/object_palette_slots.json'
text = json.dumps(values) + '\n'
if '--check' in sys.argv:
    assert out.read_text() == text, 'native object palette slot asset differs'
else:
    out.write_text(text)
print(f'{len(values)} native object palette slots verified')
