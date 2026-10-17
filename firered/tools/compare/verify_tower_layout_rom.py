#!/usr/bin/env python3
"""Read-only BPRE rev0 check: native selector, layout-pointer table and grids.

Locates the complete sFloorLayouts byte sequence and independently locates
MapLayout headers by their full grids. Intersecting their pointer-table bases
proves each selected layout ID points to the imported grid and border.
"""
import argparse
import hashlib
import json
import struct
from pathlib import Path

SHA1 = '41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc'
BASE = 0x08000000


def occurrences(raw, pattern):
    offset = raw.find(pattern)
    while offset >= 0:
        yield offset
        offset = raw.find(pattern, offset + 1)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rom', type=Path, required=True)
    parser.add_argument('--decomp', type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    raw = args.rom.read_bytes()
    assert hashlib.sha1(raw).hexdigest() == SHA1, 'BPRE rev0 required'
    table = json.loads((root / 'assets/trainer_tower_layouts.json').read_text())
    native = json.loads((args.decomp / 'data/layouts/layouts.json').read_text())['layouts']
    ids = {l['id']: i + 1 for i, l in enumerate(native) if 'id' in l}
    selector = [ids[key] for row in table['floors'] for key in row]
    offsets = list(occurrences(raw, struct.pack('<24H', *selector)))
    assert len(offsets) == 1, 'native 8x3 layout selector must be unique'
    bases = None
    headers = {}
    for key, layout in table['layouts'].items():
        grid = struct.pack('<' + 'H' * len(layout['blocks']), *layout['blocks'])
        border = struct.pack('<' + 'H' * len(layout['border']), *layout['border'])
        matches = set()
        for block_offset in occurrences(raw, grid):
            for pointer_offset in occurrences(raw, struct.pack('<I', BASE + block_offset)):
                header = pointer_offset - 12
                if header < 0 or header + 28 > len(raw) or header % 4:
                    continue
                width, height, border_ptr, map_ptr, primary, secondary = struct.unpack_from('<6I', raw, header)
                if (width, height) != (layout['width'], layout['height']):
                    continue
                if raw[header + 24:header + 26] != bytes([layout['border_width'], layout['border_height']]):
                    continue
                if not all(BASE <= p < BASE + len(raw) for p in [border_ptr, primary, secondary]):
                    continue
                if raw[border_ptr - BASE:border_ptr - BASE + len(border)] != border:
                    continue
                matches.add(header)
        assert matches, f'{key}: complete native MapLayout header/grid not found'
        headers[key] = matches
        candidates = {offset - 4 * (ids[key] - 1)
                      for header in matches
                      for offset in occurrences(raw, struct.pack('<I', BASE + header))
                      if offset % 4 == 0 and offset >= 4 * (ids[key] - 1)}
        bases = candidates if bases is None else bases & candidates
    assert len(bases) == 1, f'gMapLayouts must have one consistent base, got {bases}'
    layout_table = next(iter(bases))
    tilesets = set()
    for key in table['layouts']:
        header = struct.unpack_from('<I', raw, layout_table + 4 * (ids[key] - 1))[0] - BASE
        assert header in headers[key], f'{key}: selected header differs'
        tilesets.add(struct.unpack_from('<2I', raw, header + 16))
    assert len(tilesets) == 1, 'all tower floors share their native tileset pair'
    print(json.dumps(dict(rom_sha1=SHA1, selector_address=hex(BASE + offsets[0]),
        layout_table_address=hex(BASE + layout_table), layouts_verified=len(headers),
        block_words_verified=sum(len(l['blocks']) for l in table['layouts'].values()),
        border_words_verified=sum(len(l['border']) for l in table['layouts'].values()),
        tileset_pointers=[hex(p) for p in next(iter(tilesets))]), indent=2))


if __name__ == '__main__':
    main()
